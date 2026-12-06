//! LV Studio — a visual UI designer for LVGL.
#![allow(deprecated)]

mod app;
mod bottom;
mod canvas;
mod cli;
mod codeview;
mod dialogs;
mod edit;
mod fields;
mod gui;
mod icons;
mod inspector;
mod library;
mod outline;
mod preview;
mod settings;
mod state;
mod theme;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--sim-worker") {
        lvs_sim::worker::run();
        return;
    }
    std::process::exit(cli::run(args));
}
