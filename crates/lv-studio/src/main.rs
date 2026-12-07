//! LV Studio — a visual UI designer for LVGL.
#![allow(deprecated)]
// A GUI program on Windows: no console window when launched from Explorer or the Start menu.
// `winconsole::attach` reconnects stdout/stderr to the parent terminal for the command line modes.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod boardimg;
mod bottom;
mod canvas;
mod cli;
mod codeview;
mod dialogs;
mod edit;
mod fields;
mod gui;
mod hwedit;
mod icons;
mod inspector;
mod library;
mod newproject;
mod outline;
mod preview;
mod settings;
mod state;
mod theme;
mod winconsole;

fn main() {
    winconsole::attach();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--sim-worker") {
        lvs_sim::worker::run();
        return;
    }
    std::process::exit(cli::run(args));
}
