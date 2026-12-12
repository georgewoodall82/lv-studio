//! LVGL runtime for LV Studio: renders projects with the real LVGL library.

// the child-process transport does not exist in the browser build; `local` runs the engine in the page instead
#[cfg(not(target_arch = "wasm32"))]
pub mod client;
pub mod engine;
pub mod proto;
#[cfg(not(target_arch = "wasm32"))]
pub mod worker;

#[cfg(target_arch = "wasm32")]
mod local;

#[cfg(not(target_arch = "wasm32"))]
pub use client::Sim;
#[cfg(target_arch = "wasm32")]
pub use local::Sim;
pub use engine::Engine;
pub use proto::*;
