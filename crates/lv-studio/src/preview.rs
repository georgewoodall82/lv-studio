//! Background rendering through the LVGL worker process.

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use eframe::egui;
use lvs_sim::{Frame, SceneSpec, Sim};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Key {
    pub revision: u64,
    pub screen: u32,
    pub nonce: u32,
    pub view: u64,
}

enum Job {
    Render(Key, Box<SceneSpec>),
    LiveStart(Key, Box<SceneSpec>),
    LiveStop,
}

#[derive(Default)]
struct Shared {
    done: Option<(Key, Result<Arc<Frame>, String>, bool)>,
    last_ms: f32,
}

pub struct Preview {
    pub sim: Sim,
    tx: Sender<Job>,
    shared: Arc<Mutex<Shared>>,
    pub frame: Option<Arc<Frame>>,
    pub error: Option<String>,
    pub texture: Option<egui::TextureHandle>,
    tex_linear: bool,
    requested: Option<Key>,
    pub displayed: Option<Key>,
    pub last_ms: f32,
    pub live: bool,
    pub pending: bool,
    /// Messages from the simulator that the app has not shown yet (errors, user handler calls).
    pub new_logs: Vec<String>,
    last_render_logs: Vec<String>,
}

impl Preview {
    pub fn new(ctx: &egui::Context) -> Preview {
        let sim = Sim::current_exe();
        let (tx, rx): (Sender<Job>, Receiver<Job>) = mpsc::channel();
        let shared = Arc::new(Mutex::new(Shared::default()));
        let (s2, sim2, ctx2) = (shared.clone(), sim.clone(), ctx.clone());
        std::thread::spawn(move || {
            while let Ok(mut job) = rx.recv() {
                // Coalesce: only the newest request matters.
                while let Ok(next) = rx.try_recv() {
                    job = next;
                }
                let t = Instant::now();
                match job {
                    Job::Render(key, spec) => {
                        let r = sim2.render(*spec).map(Arc::new);
                        let mut s = s2.lock().unwrap();
                        s.last_ms = t.elapsed().as_secs_f32() * 1000.0;
                        s.done = Some((key, r, false));
                    }
                    Job::LiveStart(key, spec) => {
                        let r = sim2.live_start(*spec).map(Arc::new);
                        let mut s = s2.lock().unwrap();
                        s.done = Some((key, r, true));
                    }
                    Job::LiveStop => sim2.live_stop(),
                }
                ctx2.request_repaint();
            }
        });
        Preview { sim, tx, shared, frame: None, error: None, texture: None, tex_linear: false, requested: None, displayed: None, last_ms: 0.0, live: false, pending: false, new_logs: vec![], last_render_logs: vec![] }
    }

    /// Ask for a (re-)render when `key` changed. `spec` is only built when needed.
    pub fn want(&mut self, key: Key, spec: impl FnOnce() -> SceneSpec) {
        if self.requested != Some(key) {
            self.requested = Some(key);
            self.pending = true;
            let _ = self.tx.send(Job::Render(key, Box::new(spec())));
        }
    }

    pub fn start_live(&mut self, key: Key, spec: SceneSpec) {
        self.requested = Some(key);
        self.pending = true;
        let _ = self.tx.send(Job::LiveStart(key, Box::new(spec)));
    }

    pub fn stop_live(&mut self) {
        self.live = false;
        self.requested = None;
        let _ = self.tx.send(Job::LiveStop);
    }

    /// Collect finished frames and upload them as a texture. Returns true when something changed.
    pub fn poll(&mut self, ctx: &egui::Context, linear: bool) -> bool {
        let mut changed = false;
        let done = {
            let mut s = self.shared.lock().unwrap();
            self.last_ms = s.last_ms;
            s.done.take()
        };
        if let Some((key, res, live)) = done {
            match res {
                Ok(f) => {
                    if live {
                        self.new_logs.extend(f.info.logs.iter().cloned());
                    } else {
                        // a render happens after every edit: only report what is new
                        let logs: Vec<String> = f.info.logs.iter().filter(|l| l.starts_with("error")).cloned().collect();
                        self.new_logs.extend(logs.iter().filter(|l| !self.last_render_logs.contains(l)).cloned());
                        self.last_render_logs = logs;
                    }
                    self.frame = Some(f);
                    self.error = None;
                    self.displayed = Some(key);
                    self.live = live;
                    changed = true;
                }
                Err(e) => {
                    self.error = Some(e);
                    self.displayed = Some(key);
                }
            }
            if Some(key) == self.requested {
                self.pending = false;
            }
        }
        if self.live {
            if let Some(f) = self.sim.take_live_frame() {
                self.new_logs.extend(f.info.logs.iter().cloned());
                self.frame = Some(Arc::new(f));
                changed = true;
            }
        }
        if changed || (self.frame.is_some() && (self.texture.is_none() || self.tex_linear != linear)) {
            if let Some(f) = &self.frame {
                let img = egui::ColorImage::from_rgba_unmultiplied([f.info.width as usize, f.info.height as usize], &f.rgba);
                let opts = if linear { egui::TextureOptions::LINEAR } else { egui::TextureOptions::NEAREST };
                match &mut self.texture {
                    Some(t) => t.set(img, opts),
                    None => self.texture = Some(ctx.load_texture("lvgl-preview", img, opts)),
                }
                self.tex_linear = linear;
            }
        }
        changed
    }

    pub fn invalidate(&mut self) {
        self.requested = None;
    }
}
