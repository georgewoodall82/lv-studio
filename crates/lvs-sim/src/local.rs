//! The in-process runtime used by the browser build.
//!
//! A browser has no child processes, so the engine runs inside the page's own WebAssembly module. It has the same
//! interface as the process-based [`crate::client::Sim`]; calls simply render on the spot (a few milliseconds).
//! LVGL keeps global state, which is fine here: the page is single threaded and there is one engine.

use std::cell::RefCell;
use std::rc::Rc;

use crate::engine::Engine;
use crate::proto::*;

#[derive(Clone)]
pub struct Sim {
    engine: Rc<RefCell<Engine>>,
}

impl Sim {
    pub fn current_exe() -> Sim {
        Sim { engine: Rc::new(RefCell::new(Engine::new())) }
    }
    pub fn restarts(&self) -> u32 {
        0
    }
    pub fn render(&self, spec: SceneSpec) -> Result<Frame, String> {
        self.engine.borrow_mut().render(&spec)
    }
    pub fn live_start(&self, spec: SceneSpec) -> Result<Frame, String> {
        self.engine.borrow_mut().live_start(&spec)
    }
    pub fn live_stop(&self) {
        self.engine.borrow_mut().live_stop();
    }
    pub fn is_live(&self) -> bool {
        self.engine.borrow().is_live()
    }
    pub fn pointer(&self, x: i32, y: i32, down: bool) {
        self.engine.borrow_mut().live_pointer(x, y, down);
    }
    pub fn wheel(&self, delta: i32) {
        self.engine.borrow_mut().live_wheel(delta);
    }
    pub fn key(&self, key: u32) {
        self.engine.borrow_mut().live_key(key);
    }
    /// Advance the simulation and return a frame when something was redrawn.
    pub fn take_live_frame(&self) -> Option<Frame> {
        self.engine.borrow_mut().live_step()
    }
}
