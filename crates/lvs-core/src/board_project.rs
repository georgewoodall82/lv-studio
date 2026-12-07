//! Starter projects: a ready-to-build ESP-IDF or Arduino project for a catalog board, with the display and touch
//! working and the exported UI wired in.
//!
//! The projects are real folders in `crates/lvs-core/board_templates/<board id>/<espidf|arduino>/`, so they can be
//! opened, built and flashed with the normal tools while developing them. They are embedded into the executable. The
//! only thing missing from a folder is the UI export, which LV Studio writes into `ui_dir`.
//!
//! A folder holds a `template.json` ([`Manifest`]) and the project files. In text files and in file names
//! `{{NAME}}`, `{{SLUG}}`, `{{LVGL_VERSION}}` and `{{BOARD}}` are replaced (see [`generate`]).
//!
//! Adding a board: copy a board's folders, change the board support code, add the board to `boards::BOARDS` with its
//! `frameworks`. `board_templates_are_complete` then checks that the folders exist and make sense.

use include_dir::{include_dir, Dir};
use serde::Deserialize;

use crate::boards::{self, Board, Framework};
use crate::codegen::GeneratedFile;
use crate::model::Project;

static TEMPLATES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/board_templates");

/// `template.json` at the root of a template folder.
#[derive(Deserialize, Debug, Clone)]
pub struct Manifest {
    /// Where the exported UI goes, relative to the project root (`components/ui`, `src/ui`).
    pub ui_dir: String,
    /// `export.build_system` for that folder: `esp_idf` or `none`.
    pub build_system: String,
    /// `export.lvgl_component` (ESP-IDF) – ignored otherwise.
    #[serde(default)]
    pub lvgl_component: String,
    /// The LVGL release the template builds against: the UI is exported for it.
    pub lvgl_version: String,
    /// Name of the file to open first, shown to the user (`README.md`).
    #[serde(default)]
    pub open_first: String,
}

pub struct StarterOutput {
    /// Template files with placeholders filled in, relative to the project root. Never contains the UI export.
    pub files: Vec<GeneratedFile>,
    /// Where the project file goes, relative to the root.
    pub project_file: String,
    pub manifest: Manifest,
}

fn dir_name(fw: Framework) -> &'static str {
    match fw {
        Framework::EspIdf => "espidf",
        Framework::Arduino => "arduino",
    }
}

fn folder(board: &Board, fw: Framework) -> Option<&'static Dir<'static>> {
    TEMPLATES.get_dir(format!("{}/{}", board.id, dir_name(fw)))
}

pub fn manifest(board: &Board, fw: Framework) -> Result<Manifest, String> {
    let d = folder(board, fw).ok_or_else(|| format!("no {} template for {}", fw.label(), board.name))?;
    let f = d.get_file(format!("{}/{}/template.json", board.id, dir_name(fw))).ok_or("template.json is missing")?;
    serde_json::from_slice(f.contents()).map_err(|e| format!("template.json of {} / {}: {e}", board.id, fw.label()))
}

/// A project name as a safe folder / sketch / file name: lower-case letters, digits and `_`, not starting with a digit.
pub fn slug(name: &str) -> String {
    let mut s: String = name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect();
    while s.contains("__") {
        s = s.replace("__", "_");
    }
    let s = s.trim_matches('_').to_string();
    if s.is_empty() {
        "my_ui".into()
    } else if s.starts_with(|c: char| c.is_ascii_digit()) {
        format!("ui_{s}")
    } else {
        s
    }
}

/// Point the project's export settings at the template: the folder the UI goes into, build system, LVGL version.
pub fn configure(p: &mut Project, board: &Board, fw: Framework) -> Result<(), String> {
    let m = manifest(board, fw)?;
    p.display.board = board.id.to_string();
    p.export.out_dir = m.ui_dir;
    p.export.build_system = m.build_system;
    p.export.lvgl_version = m.lvgl_version;
    if !m.lvgl_component.is_empty() {
        p.export.lvgl_component = m.lvgl_component;
    }
    Ok(())
}

fn fill(s: &str, vars: &[(&str, &str)]) -> String {
    let mut out = s.to_string();
    for (k, v) in vars {
        out = out.replace(&format!("{{{{{k}}}}}"), v);
    }
    out
}

fn collect(d: &Dir<'static>, root: &str, vars: &[(&str, &str)], out: &mut Vec<GeneratedFile>) {
    for f in d.files() {
        let rel = f.path().to_string_lossy().replace('\\', "/");
        let rel = rel.strip_prefix(root).unwrap_or(&rel).trim_start_matches('/').to_string();
        if rel == "template.json" {
            continue;
        }
        let path = fill(&rel, vars);
        let content = match std::str::from_utf8(f.contents()) {
            Ok(t) => fill(t, vars).into_bytes(),
            Err(_) => f.contents().to_vec(),
        };
        out.push(GeneratedFile { path, content, overwrite: true });
    }
    for sub in d.dirs() {
        collect(sub, root, vars, out);
    }
}

/// The project files for `board` + `fw`, named after the project. `{{NAME}}` is the project name, `{{SLUG}}` its
/// folder-safe form, `{{LVGL_VERSION}}` the LVGL release of the template and `{{BOARD}}` the board's name.
pub fn generate(board: &Board, fw: Framework, p: &Project) -> Result<StarterOutput, String> {
    let manifest = manifest(board, fw)?;
    let d = folder(board, fw).ok_or("template folder missing")?;
    let slug = slug(&p.name);
    let vars = [("NAME", p.name.as_str()), ("SLUG", slug.as_str()), ("LVGL_VERSION", manifest.lvgl_version.as_str()), ("BOARD", board.name)];
    let mut files = vec![];
    collect(d, &format!("{}/{}", board.id, dir_name(fw)), &vars, &mut files);
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(StarterOutput { files, project_file: format!("{slug}.lvstudio"), manifest })
}

/// Frameworks that have a template for this board.
pub fn available(board: &Board) -> Vec<Framework> {
    board.frameworks.iter().copied().filter(|&f| folder(board, f).is_some()).collect()
}

/// Used by tests: every board listing a framework must have a valid template folder.
pub fn check_all() -> Result<(), String> {
    for b in boards::BOARDS {
        for &fw in b.frameworks {
            let m = manifest(b, fw)?;
            let d = folder(b, fw).unwrap();
            let mut files = vec![];
            collect(d, &format!("{}/{}", b.id, dir_name(fw)), &[("SLUG", "x"), ("NAME", "x"), ("LVGL_VERSION", &m.lvgl_version), ("BOARD", b.name)], &mut files);
            if files.is_empty() {
                return Err(format!("{} / {}: empty template", b.id, fw.label()));
            }
            if !files.iter().any(|f| f.path.to_ascii_lowercase() == "readme.md") {
                return Err(format!("{} / {}: README.md is missing", b.id, fw.label()));
            }
            if crate::compat::Target::parse(&m.lvgl_version).is_none() {
                return Err(format!("{} / {}: unsupported lvgl_version {}", b.id, fw.label(), m.lvgl_version));
            }
        }
    }
    Ok(())
}

/// What [`create_on_disk`] made.
pub struct Created {
    /// The new project folder (`<parent>/<slug>`).
    pub dir: std::path::PathBuf,
    /// The project file inside it.
    pub project_path: std::path::PathBuf,
    /// Where the UI was exported.
    pub ui_dir: std::path::PathBuf,
    pub template_files: usize,
    pub ui_files: usize,
    pub warnings: Vec<String>,
}

/// Create the starter project in a new folder `<parent>/<slug of the project name>`: board support files, the project
/// file (the session now points at it) and the exported UI. Refuses to touch an existing, non-empty folder.
pub fn create_on_disk(session: &mut crate::session::Session, board: &Board, fw: Framework, parent: &std::path::Path) -> Result<Created, String> {
    let dir = parent.join(slug(&session.project.name));
    if dir.exists() && std::fs::read_dir(&dir).map(|mut d| d.next().is_some()).unwrap_or(false) {
        return Err(format!("{} already exists and is not empty. Rename the project or choose another location.", dir.display()));
    }
    configure(&mut session.project, board, fw)?;
    let out = generate(board, fw, &session.project)?;
    let template_files = crate::codegen::write_files(&out.files, &dir)?.len();
    let project_path = dir.join(&out.project_file);
    let old_dir = session.project_dir();
    let failed = crate::assets::relocate(&mut session.project, old_dir.as_deref(), &dir);
    session.save_as(&project_path)?;
    let ui_dir = session.project.export.resolved_dir(Some(&dir)).unwrap_or_else(|| dir.join(&out.manifest.ui_dir));
    let (files, mut warnings) = crate::codegen::generate(&session.project, Some(&dir))?;
    let ui_files = crate::codegen::write_files(&files, &ui_dir)?.len();
    for n in failed {
        warnings.push(format!("could not copy asset `{n}` into the new project"));
    }
    Ok(Created { dir, project_path, ui_dir, template_files, ui_files, warnings })
}
