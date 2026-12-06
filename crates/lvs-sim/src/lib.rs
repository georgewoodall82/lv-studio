//! LVGL runtime for LV Studio: renders projects with the real LVGL library.

pub mod client;
pub mod engine;
pub mod proto;
pub mod worker;

pub use client::Sim;
pub use engine::Engine;
pub use proto::*;
