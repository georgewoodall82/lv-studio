//! The out-of-process LVGL worker (`lv-studio --sim-worker`).
//!
//! LVGL is C code with global state; running it in a child process means a crash in the
//! runtime can never take the editor down. Commands arrive as JSON lines on stdin, frames
//! leave on stdout as a JSON header line followed by raw RGBA bytes.

use std::io::{BufRead, BufReader, Write};
use std::sync::mpsc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::engine::Engine;
use crate::proto::*;

#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Command {
    Render { id: u64, spec: Box<SceneSpec> },
    LiveStart { id: u64, spec: Box<SceneSpec> },
    LiveStop,
    Pointer { x: i32, y: i32, down: bool },
    Wheel { delta: i32 },
    Key { key: u32 },
    Quit,
}

fn write_frame(out: &mut impl Write, id: u64, kind: &str, f: &Frame) -> std::io::Result<()> {
    let header = json!({"kind": kind, "id": id, "info": f.info, "len": f.rgba.len()});
    out.write_all(header.to_string().as_bytes())?;
    out.write_all(b"\n")?;
    out.write_all(&f.rgba)?;
    out.flush()
}

fn write_error(out: &mut impl Write, id: u64, msg: &str) -> std::io::Result<()> {
    out.write_all(json!({"kind": "error", "id": id, "message": msg}).to_string().as_bytes())?;
    out.write_all(b"\n")?;
    out.flush()
}

/// Runs until stdin closes or a `quit` command arrives.
pub fn run() {
    let (tx, rx) = mpsc::channel::<Command>();
    std::thread::spawn(move || {
        let stdin = std::io::stdin();
        for line in BufReader::new(stdin.lock()).lines() {
            let Ok(line) = line else { break };
            match serde_json::from_str::<Command>(&line) {
                Ok(c) => {
                    if tx.send(c).is_err() {
                        break;
                    }
                }
                Err(e) => eprintln!("lvs-sim worker: bad command: {e}"),
            }
        }
        let _ = tx.send(Command::Quit);
    });

    let mut engine = Engine::new();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    let mut live = false;
    loop {
        let cmd = if live {
            match rx.recv_timeout(Duration::from_millis(8)) {
                Ok(c) => Some(c),
                Err(mpsc::RecvTimeoutError::Timeout) => None,
                Err(_) => break,
            }
        } else {
            match rx.recv() {
                Ok(c) => Some(c),
                Err(_) => break,
            }
        };
        match cmd {
            Some(Command::Quit) => break,
            Some(Command::Render { id, spec }) => {
                let r = engine.render(&spec);
                let res = match r {
                    Ok(f) => write_frame(&mut out, id, "frame", &f),
                    Err(e) => write_error(&mut out, id, &e),
                };
                if res.is_err() {
                    break;
                }
                live = false;
            }
            Some(Command::LiveStart { id, spec }) => {
                let res = match engine.live_start(&spec) {
                    Ok(f) => {
                        live = true;
                        write_frame(&mut out, id, "frame", &f)
                    }
                    Err(e) => write_error(&mut out, id, &e),
                };
                if res.is_err() {
                    break;
                }
            }
            Some(Command::LiveStop) => {
                engine.live_stop();
                live = false;
            }
            Some(Command::Pointer { x, y, down }) => engine.live_pointer(x, y, down),
            Some(Command::Wheel { delta }) => engine.live_wheel(delta),
            Some(Command::Key { key }) => engine.live_key(key),
            None => {}
        }
        if live {
            if let Some(f) = engine.live_step() {
                if write_frame(&mut out, 0, "live", &f).is_err() {
                    break;
                }
            }
        }
    }
}
