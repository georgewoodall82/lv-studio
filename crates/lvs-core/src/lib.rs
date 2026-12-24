//! LV Studio core: document model, LVGL knowledge base, code generation and editing operations.

pub mod assets;
pub mod board_project;
pub mod boards;
pub mod hw;
pub mod codegen;
pub mod compat;
pub mod emit;
pub mod float;
pub mod esphome;
pub mod fontfallback;
pub mod fontsub;
pub mod glyphs;
pub mod ir;
pub mod model;
pub mod mpy;
pub mod ops;
pub mod palette;
pub mod registry;
pub mod session;
pub mod template_printer;
pub mod templates;
pub mod transfer;
pub mod validate;
pub mod version;
pub mod vfs;

pub use model::*;
pub use session::Session;
pub use version::is_newer_version;
