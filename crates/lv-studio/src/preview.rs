//! Rendering through LVGL: on a background thread talking to the worker process on the desktop, directly in the page
//! in the browser (no threads there; a render takes a few milliseconds).

use std::sync::{Arc, Mutex};
use web_time::Instant;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::mpsc::{self, Receiver, Sender};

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

fn run_job(sim: &Sim, shared: &Mutex<Shared>, job: Job) {
    let t = Instant::now();
    match job {
        Job::Render(key, spec) => {
            let r = sim.render(*spec).map(Arc::new);
            let mut s = shared.lock().unwrap();
            s.last_ms = t.elapsed().as_secs_f32() * 1000.0;
            s.done = Some((key, r, false));
        }
        Job::LiveStart(key, spec) => {
            let r = sim.live_start(*spec).map(Arc::new);
            let mut s = shared.lock().unwrap();
            s.done = Some((key, r, true));
        }
        Job::LiveStop => sim.live_stop(),
    }
}

pub struct Preview {
    pub sim: Sim,
    #[cfg(not(target_arch = "wasm32"))]
    tx: Sender<Job>,
    #[cfg(target_arch = "wasm32")]
    ctx: egui::Context,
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
    /// Pictures of components for the library.
    pub thumbs: crate::thumbs::Thumbs,
}

impl Preview {
    #[cfg(not(target_arch = "wasm32"))]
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
                run_job(&sim2, &s2, job);
                ctx2.request_repaint();
            }
        });
        Preview { sim, tx, shared, frame: None, error: None, texture: None, tex_linear: false, requested: None, displayed: None, last_ms: 0.0, live: false, pending: false, new_logs: vec![], last_render_logs: vec![], thumbs: Default::default() }
    }

    #[cfg(target_arch = "wasm32")]
    pub fn new(ctx: &egui::Context) -> Preview {
        let sim = Sim::current_exe();
        let shared = Arc::new(Mutex::new(Shared::default()));
        Preview { sim, ctx: ctx.clone(), shared, frame: None, error: None, texture: None, tex_linear: false, requested: None, displayed: None, last_ms: 0.0, live: false, pending: false, new_logs: vec![], last_render_logs: vec![], thumbs: Default::default() }
    }

    /// Hand a job to the renderer: a thread on the desktop, done on the spot in the browser.
    fn submit(&mut self, job: Job) {
        #[cfg(not(target_arch = "wasm32"))]
        let _ = self.tx.send(job);
        #[cfg(target_arch = "wasm32")]
        {
            run_job(&self.sim, &self.shared, job);
            self.ctx.request_repaint();
        }
    }

    /// Ask for a (re-)render when `key` changed. `spec` is only built when needed.
    pub fn want(&mut self, key: Key, spec: impl FnOnce() -> SceneSpec) {
        if self.requested != Some(key) {
            self.requested = Some(key);
            self.pending = true;
            self.submit(Job::Render(key, Box::new(spec())));
        }
    }

    pub fn start_live(&mut self, key: Key, spec: SceneSpec) {
        self.requested = Some(key);
        self.pending = true;
        self.submit(Job::LiveStart(key, Box::new(spec)));
    }

    pub fn stop_live(&mut self) {
        self.live = false;
        self.requested = None;
        self.submit(Job::LiveStop);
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
