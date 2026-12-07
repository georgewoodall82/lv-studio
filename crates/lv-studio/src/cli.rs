//! Command line interface (everything except the GUI itself).

use std::path::PathBuf;
use std::sync::Arc;

use lvs_core::{codegen, templates, validate, Session};
use lvs_mcp::McpServer;
use lvs_sim::{SceneSpec, Sim};

const HELP: &str = "\
LV Studio — visual UI designer for LVGL

USAGE:
    lv-studio [PROJECT.lvstudio]            open the editor
    lv-studio mcp [PROJECT] [--http PORT]   run the MCP server for AI agents (stdio)
    lv-studio export PROJECT [-o DIR]       generate LVGL C code
    lv-studio render PROJECT [--screen NAME] [--scale N] [-o FILE.png]
    lv-studio validate PROJECT              check a project for problems
    lv-studio new NAME [--size WxH] [--template blank|hello|thermostat|printer] [--board ID] [-o FILE]
    lv-studio starter PROJECT --framework espidf|arduino [--board ID] [-o PARENT_DIR]
                                            create an ESP-IDF / Arduino project for a board, with the UI exported into it
    lv-studio boards                        list the display boards

OPTIONS:
    -h, --help       show this help
    -V, --version    show the version
";

fn take_opt(args: &mut Vec<String>, names: &[&str]) -> Option<String> {
    let pos = args.iter().position(|a| names.contains(&a.as_str()))?;
    args.remove(pos);
    if pos < args.len() {
        Some(args.remove(pos))
    } else {
        None
    }
}

fn take_flag(args: &mut Vec<String>, name: &str) -> bool {
    if let Some(p) = args.iter().position(|a| a == name) {
        args.remove(p);
        true
    } else {
        false
    }
}

fn load(path: &str) -> Result<Session, String> {
    Session::open(&PathBuf::from(path))
}

pub fn run(mut args: Vec<String>) -> i32 {
    if take_flag(&mut args, "--help") || take_flag(&mut args, "-h") {
        print!("{HELP}");
        return 0;
    }
    if take_flag(&mut args, "--version") || take_flag(&mut args, "-V") {
        println!("lv-studio {}", env!("CARGO_PKG_VERSION"));
        return 0;
    }
    let cmd = args.first().cloned().unwrap_or_default();
    let result = match cmd.as_str() {
        "mcp" => {
            args.remove(0);
            cmd_mcp(args)
        }
        "export" => {
            args.remove(0);
            cmd_export(args)
        }
        "render" => {
            args.remove(0);
            cmd_render(args)
        }
        "validate" => {
            args.remove(0);
            cmd_validate(args)
        }
        "new" => {
            args.remove(0);
            cmd_new(args)
        }
        "starter" => {
            args.remove(0);
            cmd_starter(args)
        }
        "boards" => cmd_boards(),
        _ => {
            let path = args.first().map(PathBuf::from);
            return gui(path);
        }
    };
    match result {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e}");
            1
        }
    }
}

fn gui(path: Option<PathBuf>) -> i32 {
    crate::gui::run(path)
}

fn cmd_mcp(mut args: Vec<String>) -> Result<i32, String> {
    let http = take_opt(&mut args, &["--http"]).map(|p| p.parse::<u16>().map_err(|_| "bad port".to_string())).transpose()?;
    let no_autosave = take_flag(&mut args, "--no-autosave");
    let path = args.first().map(PathBuf::from);
    let session = lvs_mcp::session_for(path.as_deref())?;
    let mut server = McpServer::new(session, Sim::current_exe(), || {});
    server.autosave = !no_autosave && path.is_some();
    let server = Arc::new(server);
    if let Some(port) = http {
        let h = lvs_mcp::serve_http(server.clone(), port)?;
        eprintln!("LV Studio MCP server listening on http://127.0.0.1:{}/mcp", h.port);
    }
    eprintln!("LV Studio MCP server ready (stdio){}", path.as_ref().map(|p| format!(", project {}", p.display())).unwrap_or_default());
    lvs_mcp::serve_stdio(&server);
    Ok(0)
}

fn cmd_export(mut args: Vec<String>) -> Result<i32, String> {
    let out = take_opt(&mut args, &["-o", "--out"]);
    let path = args.first().ok_or("usage: lv-studio export PROJECT [-o DIR]")?;
    let s = load(path)?;
    let base = s.project_dir();
    let out_dir = match out {
        Some(o) => PathBuf::from(o),
        None => s.project.export.resolved_dir(Some(&base.clone().unwrap_or_default())).unwrap_or_default(),
    };
    let (files, warnings) = codegen::generate(&s.project, base.as_deref())?;
    let written = codegen::write_files(&files, &out_dir)?;
    for w in warnings {
        eprintln!("warning: {w}");
    }
    println!("wrote {} files to {}", written.len(), out_dir.display());
    Ok(0)
}

fn cmd_render(mut args: Vec<String>) -> Result<i32, String> {
    let out = take_opt(&mut args, &["-o", "--out"]);
    let screen = take_opt(&mut args, &["--screen"]);
    let scale: u32 = take_opt(&mut args, &["--scale"]).and_then(|s| s.parse().ok()).unwrap_or(1);
    let path = args.first().ok_or("usage: lv-studio render PROJECT [--screen NAME] [-o FILE]")?;
    let s = load(path)?;
    let p = &s.project;
    let screens: Vec<_> = match &screen {
        Some(n) => vec![p.screen_by_name(n).ok_or_else(|| format!("no screen named `{n}`"))?],
        None => p.screens.iter().collect(),
    };
    let sim = Sim::current_exe();
    for sc in screens {
        let spec = SceneSpec::from_project(p, s.project_dir().as_deref(), Some(sc.id), false);
        let frame = sim.render(spec)?;
        let name = match (&out, screen.is_some()) {
            (Some(o), true) => PathBuf::from(o),
            (Some(o), false) => PathBuf::from(o).join(format!("{}.png", sc.name)),
            (None, _) => PathBuf::from(format!("{}.png", sc.name)),
        };
        if let (Some(o), false) = (&out, screen.is_some()) {
            std::fs::create_dir_all(o).map_err(|e| e.to_string())?;
        }
        let mut f = frame;
        if scale > 1 {
            if let Some(img) = image::RgbaImage::from_raw(f.info.width, f.info.height, f.rgba.clone()) {
                let big = image::imageops::resize(&img, f.info.width * scale, f.info.height * scale, image::imageops::FilterType::Nearest);
                f.info.width *= scale;
                f.info.height *= scale;
                f.rgba = big.into_raw();
            }
        }
        std::fs::write(&name, f.to_png()).map_err(|e| format!("{}: {e}", name.display()))?;
        println!("rendered {} -> {}", sc.name, name.display());
    }
    Ok(0)
}

fn cmd_validate(args: Vec<String>) -> Result<i32, String> {
    let path = args.first().ok_or("usage: lv-studio validate PROJECT")?;
    let s = load(path)?;
    let issues = validate::validate(&s.project);
    for i in &issues {
        println!("{:?}: {}", i.level, i.message);
    }
    let errors = issues.iter().filter(|i| i.level == validate::Level::Error).count();
    println!("{} issue(s), {} error(s)", issues.len(), errors);
    Ok(if errors > 0 { 2 } else { 0 })
}

fn cmd_new(mut args: Vec<String>) -> Result<i32, String> {
    let out = take_opt(&mut args, &["-o", "--out"]);
    let size = take_opt(&mut args, &["--size"]);
    let template = take_opt(&mut args, &["--template"]).unwrap_or_else(|| "blank".into());
    let name = args.first().ok_or("usage: lv-studio new NAME")?.clone();
    let (w, h) = size
        .as_deref()
        .and_then(|s| s.split_once('x'))
        .and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)))
        .unwrap_or((480, 320));
    let board = take_opt(&mut args, &["--board"]);
    let mut p = match template.as_str() {
        "thermostat" => {
            let mut p = templates::thermostat();
            p.name = name.clone();
            p
        }
        "printer" => {
            let mut p = templates::printer();
            p.name = name.clone();
            p
        }
        "hello" => templates::hello(&name, w, h),
        _ => templates::blank(&name, w, h),
    };
    if let Some(id) = board {
        let b = lvs_core::boards::board(&id).ok_or_else(|| format!("unknown board `{id}` (see `lv-studio boards`)"))?;
        lvs_core::boards::apply_board(&mut p, b, &lvs_core::boards::Choices::for_board(b));
    }
    let path = PathBuf::from(out.unwrap_or_else(|| format!("{}.lvstudio", name.to_lowercase().replace(' ', "_"))));
    std::fs::write(&path, p.to_json()).map_err(|e| e.to_string())?;
    println!("created {}", path.display());
    Ok(0)
}

fn cmd_boards() -> Result<i32, String> {
    for v in lvs_core::boards::VENDORS {
        for b in lvs_core::boards::boards_of(v.id) {
            let fws: Vec<&str> = lvs_core::board_project::available(b).iter().map(|f| f.label()).collect();
            let size = if b.custom_size { "any size".to_string() } else { format!("{}x{}", b.width, b.height) };
            println!("{:<30} {:<10} {:<10} {}  [{}]", b.id, v.name, size, b.name, if fws.is_empty() { "no starter project".to_string() } else { fws.join(", ") });
        }
    }
    Ok(0)
}

fn cmd_starter(mut args: Vec<String>) -> Result<i32, String> {
    use lvs_core::boards::Framework;
    let fw = match take_opt(&mut args, &["--framework", "-f"]).as_deref() {
        Some("espidf") | Some("esp-idf") => Framework::EspIdf,
        Some("arduino") => Framework::Arduino,
        _ => return Err("usage: lv-studio starter PROJECT --framework espidf|arduino [--board ID] [-o PARENT_DIR]".into()),
    };
    let parent = PathBuf::from(take_opt(&mut args, &["-o", "--out"]).unwrap_or_else(|| ".".into()));
    let board_id = take_opt(&mut args, &["--board"]);
    let path = args.first().ok_or("usage: lv-studio starter PROJECT --framework espidf|arduino")?;
    let mut s = load(path)?;
    let id = board_id.filter(|b| !b.is_empty()).unwrap_or_else(|| s.project.display.board.clone());
    let b = if id.is_empty() { lvs_core::boards::with_templates().next() } else { lvs_core::boards::board(&id) }.ok_or_else(|| format!("unknown board `{id}` (see `lv-studio boards`)"))?;
    if !lvs_core::board_project::available(b).contains(&fw) {
        return Err(format!("{} has no {} starter project", b.name, fw.label()));
    }
    let c = lvs_core::board_project::create_on_disk(&mut s, b, fw, &parent)?;
    println!("created {} project in {} ({} files + {} UI files in {})", fw.label(), c.dir.display(), c.template_files, c.ui_files, c.ui_dir.display());
    for w in &c.warnings {
        eprintln!("warning: {w}");
    }
    Ok(0)
}
