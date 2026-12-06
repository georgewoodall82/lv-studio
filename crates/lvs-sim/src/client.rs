//! Client side of the worker protocol: spawns the worker process and talks to it.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command as Proc, Stdio};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::proto::*;
use crate::worker::Command;

type Pending = Arc<Mutex<HashMap<u64, Sender<Result<Frame, String>>>>>;

struct Link {
    child: Child,
    stdin: ChildStdin,
    pending: Pending,
    alive: Arc<Mutex<bool>>,
}

impl Drop for Link {
    fn drop(&mut self) {
        let _ = writeln!(self.stdin, "{}", serde_json::to_string(&Command::Quit).unwrap());
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Handle to the LVGL runtime. Cheap to share between threads.
#[derive(Clone)]
pub struct Sim {
    inner: Arc<Mutex<SimInner>>,
    live_frame: Arc<Mutex<Option<Frame>>>,
}

struct SimInner {
    exe: PathBuf,
    args: Vec<String>,
    link: Option<Link>,
    next_id: u64,
    restarts: u32,
    live: bool,
}

impl Sim {
    /// `exe` is started with `args` and must call [`crate::worker::run`].
    pub fn new(exe: PathBuf, args: Vec<String>) -> Sim {
        Sim {
            inner: Arc::new(Mutex::new(SimInner { exe, args, link: None, next_id: 1, restarts: 0, live: false })),
            live_frame: Arc::new(Mutex::new(None)),
        }
    }

    /// Spawn the current executable in worker mode (`--sim-worker`).
    pub fn current_exe() -> Sim {
        Sim::new(std::env::current_exe().unwrap_or_else(|_| PathBuf::from("lv-studio")), vec!["--sim-worker".into()])
    }

    pub fn restarts(&self) -> u32 {
        self.inner.lock().unwrap().restarts
    }

    fn ensure(&self, inner: &mut SimInner) -> Result<(), String> {
        let dead = match &inner.link {
            Some(l) => !*l.alive.lock().unwrap(),
            None => true,
        };
        if !dead {
            return Ok(());
        }
        if inner.link.is_some() {
            inner.restarts += 1;
            inner.live = false;
        }
        inner.link = None;
        let mut cmd = Proc::new(&inner.exe);
        cmd.args(&inner.args).stdin(Stdio::piped()).stdout(Stdio::piped());
        // the GUI build has no console to inherit on Windows, and the worker must not open a window
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.stderr(Stdio::null()).creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        #[cfg(not(windows))]
        cmd.stderr(Stdio::inherit());
        let mut child = cmd
            .spawn()
            .map_err(|e| format!("could not start the LVGL runtime ({}): {e}", inner.exe.display()))?;
        let stdin = child.stdin.take().unwrap();
        let stdout = child.stdout.take().unwrap();
        let pending: Pending = Arc::new(Mutex::new(HashMap::new()));
        let alive = Arc::new(Mutex::new(true));
        let (p2, a2, live_slot) = (pending.clone(), alive.clone(), self.live_frame.clone());
        std::thread::spawn(move || {
            let mut r = BufReader::with_capacity(1 << 16, stdout);
            loop {
                let mut line = String::new();
                match r.read_line(&mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {}
                }
                let Ok(v) = serde_json::from_str::<serde_json::Value>(&line) else { continue };
                let id = v["id"].as_u64().unwrap_or(0);
                match v["kind"].as_str().unwrap_or("") {
                    "frame" | "live" => {
                        let len = v["len"].as_u64().unwrap_or(0) as usize;
                        let mut buf = vec![0u8; len];
                        if r.read_exact(&mut buf).is_err() {
                            break;
                        }
                        let info: FrameInfo = serde_json::from_value(v["info"].clone()).unwrap_or_default();
                        let frame = Frame { info, rgba: buf };
                        if v["kind"] == "live" {
                            // The UI only ever wants the newest picture, but messages (errors, handler
                            // calls) of frames it never got to see must not be lost with them.
                            let mut frame = frame;
                            let mut slot = live_slot.lock().unwrap();
                            if let Some(old) = slot.take() {
                                let mut logs = old.info.logs;
                                logs.append(&mut frame.info.logs);
                                frame.info.logs = logs;
                            }
                            *slot = Some(frame);
                        } else if let Some(tx) = p2.lock().unwrap().remove(&id) {
                            let _ = tx.send(Ok(frame));
                        }
                    }
                    "error" => {
                        if let Some(tx) = p2.lock().unwrap().remove(&id) {
                            let _ = tx.send(Err(v["message"].as_str().unwrap_or("error").to_string()));
                        }
                    }
                    _ => {}
                }
            }
            *a2.lock().unwrap() = false;
            for (_, tx) in p2.lock().unwrap().drain() {
                let _ = tx.send(Err("the LVGL preview process exited unexpectedly (it was restarted)".into()));
            }
        });
        inner.link = Some(Link { child, stdin, pending, alive });
        Ok(())
    }

    fn send(&self, inner: &mut SimInner, cmd: &Command) -> Result<(), String> {
        self.ensure(inner)?;
        let link = inner.link.as_mut().unwrap();
        let line = serde_json::to_string(cmd).map_err(|e| e.to_string())?;
        if writeln!(link.stdin, "{line}").and_then(|_| link.stdin.flush()).is_err() {
            *link.alive.lock().unwrap() = false;
            return Err("the LVGL preview process is not responding (it will be restarted)".into());
        }
        Ok(())
    }

    fn request(&self, make: impl FnOnce(u64) -> Command, timeout: Duration) -> Result<Frame, String> {
        let (rx, _id) = {
            let mut inner = self.inner.lock().unwrap();
            self.ensure(&mut inner)?;
            let id = inner.next_id;
            inner.next_id += 1;
            let (tx, rx) = mpsc::channel();
            inner.link.as_ref().unwrap().pending.lock().unwrap().insert(id, tx);
            let cmd = make(id);
            self.send(&mut inner, &cmd)?;
            (rx, id)
        };
        rx.recv_timeout(timeout).map_err(|_| "timed out waiting for the LVGL preview".to_string())?
    }

    /// Render one frame (design mode, no interaction).
    pub fn render(&self, spec: SceneSpec) -> Result<Frame, String> {
        let mut spec = spec;
        spec.live = false;
        {
            let mut i = self.inner.lock().unwrap();
            i.live = false;
        }
        self.request(|id| Command::Render { id, spec: Box::new(spec) }, Duration::from_secs(20))
    }

    pub fn live_start(&self, spec: SceneSpec) -> Result<Frame, String> {
        let mut spec = spec;
        spec.live = true;
        *self.live_frame.lock().unwrap() = None;
        let f = self.request(|id| Command::LiveStart { id, spec: Box::new(spec) }, Duration::from_secs(20))?;
        self.inner.lock().unwrap().live = true;
        Ok(f)
    }

    pub fn live_stop(&self) {
        let mut inner = self.inner.lock().unwrap();
        if inner.live {
            let _ = self.send(&mut inner, &Command::LiveStop);
            inner.live = false;
        }
    }

    pub fn is_live(&self) -> bool {
        self.inner.lock().unwrap().live
    }

    pub fn pointer(&self, x: i32, y: i32, down: bool) {
        let mut inner = self.inner.lock().unwrap();
        let _ = self.send(&mut inner, &Command::Pointer { x, y, down });
    }

    pub fn wheel(&self, delta: i32) {
        let mut inner = self.inner.lock().unwrap();
        let _ = self.send(&mut inner, &Command::Wheel { delta });
    }

    pub fn key(&self, key: u32) {
        let mut inner = self.inner.lock().unwrap();
        let _ = self.send(&mut inner, &Command::Key { key });
    }

    /// The most recent frame pushed by the interactive simulation, if any.
    pub fn take_live_frame(&self) -> Option<Frame> {
        self.live_frame.lock().unwrap().take()
    }
}
