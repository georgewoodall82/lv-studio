//! An open document: the project plus undo history, selection and file state.
//! Shared (behind a mutex) between the GUI and the MCP server.

use std::path::{Path, PathBuf};

use crate::model::*;

#[derive(Clone, Debug)]
pub struct LogEntry {
    pub source: String,
    pub message: String,
    pub time: web_time::SystemTime,
}

pub struct Session {
    pub project: Project,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    /// Bumped on every change to the project.
    pub revision: u64,
    pub selection: Vec<Id>,
    pub current_screen: Option<Id>,
    pub log: Vec<LogEntry>,
    undo: Vec<(String, Project)>,
    redo: Vec<(String, Project)>,
    baseline: Project,
    last_seen: Project,
    pending: bool,
    pending_label: String,
}

const MAX_UNDO: usize = 200;

impl Session {
    pub fn new(project: Project) -> Session {
        let current = project.screens.first().map(|s| s.id);
        Session {
            baseline: project.clone(),
            last_seen: project.clone(),
            project,
            path: None,
            dirty: false,
            revision: 1,
            selection: vec![],
            current_screen: current,
            log: vec![],
            undo: vec![],
            redo: vec![],
            pending: false,
            pending_label: "Edit".into(),
        }
    }

    pub fn open(path: &Path) -> Result<Session, String> {
        let text = crate::vfs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let project = Project::from_json(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut s = Session::new(project);
        s.path = Some(path.to_path_buf());
        Ok(s)
    }

    pub fn replace_project(&mut self, project: Project, path: Option<PathBuf>) {
        let cur = project.screens.first().map(|s| s.id);
        self.baseline = project.clone();
        self.last_seen = project.clone();
        self.project = project;
        self.path = path;
        self.dirty = false;
        self.revision += 1;
        self.selection.clear();
        self.current_screen = cur;
        self.undo.clear();
        self.redo.clear();
        self.pending = false;
    }

    pub fn project_dir(&self) -> Option<PathBuf> {
        // the browser build keeps the open project in a virtual folder, saved or not
        #[cfg(target_arch = "wasm32")]
        if self.path.is_none() {
            return Some(PathBuf::from(crate::vfs::WEB_PROJECT_DIR));
        }
        self.path.as_ref().and_then(|p| p.parent().map(|d| d.to_path_buf()))
    }

    pub fn save(&mut self) -> Result<PathBuf, String> {
        let path = self.path.clone().ok_or("the project has no file yet; use save_as")?;
        self.save_as(&path)?;
        Ok(path)
    }

    pub fn save_as(&mut self, path: &Path) -> Result<(), String> {
        self.sync(false);
        crate::vfs::write(path, self.project.to_json().as_bytes()).map_err(|e| format!("{}: {e}", path.display()))?;
        self.path = Some(path.to_path_buf());
        self.dirty = false;
        Ok(())
    }

    pub fn log(&mut self, source: &str, message: impl Into<String>) {
        self.log.push(LogEntry { source: source.into(), message: message.into(), time: web_time::SystemTime::now() });
        if self.log.len() > 500 {
            self.log.drain(0..100);
        }
    }

    // -- change tracking -------------------------------------------------------------------

    /// Detect direct edits of `self.project` (immediate mode GUI) and record them for undo.
    /// While `interacting` is true (mouse held) edits are merged into one undo step.
    pub fn sync(&mut self, interacting: bool) -> bool {
        let mut changed = false;
        if self.project != self.last_seen {
            self.last_seen = self.project.clone();
            self.revision += 1;
            self.dirty = true;
            self.pending = true;
            changed = true;
        }
        if self.pending && !interacting {
            self.push_undo(self.pending_label.clone(), self.baseline.clone());
            self.baseline = self.project.clone();
            self.redo.clear();
            self.pending = false;
            self.pending_label = "Edit".into();
        } else if !interacting {
            // a labelled edit that changed nothing must not name the next one
            self.pending_label = "Edit".into();
        }
        changed
    }

    pub fn label_next_edit(&mut self, label: &str) {
        if !self.pending {
            self.pending_label = label.to_string();
        }
    }

    fn push_undo(&mut self, label: String, p: Project) {
        self.undo.push((label, p));
        if self.undo.len() > MAX_UNDO {
            self.undo.remove(0);
        }
    }

    /// Apply a transactional edit: either every change in `f` is applied or none.
    pub fn edit<R>(&mut self, label: &str, f: impl FnOnce(&mut Project) -> Result<R, String>) -> Result<R, String> {
        self.sync(false);
        let before = self.project.clone();
        match f(&mut self.project) {
            Ok(r) => {
                if self.project != before {
                    self.push_undo(label.to_string(), before);
                    self.redo.clear();
                    self.baseline = self.project.clone();
                    self.last_seen = self.project.clone();
                    self.revision += 1;
                    self.dirty = true;
                    self.prune_selection();
                }
                Ok(r)
            }
            Err(e) => {
                self.project = before;
                Err(e)
            }
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty() || self.pending
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn undo_label(&self) -> Option<&str> {
        self.undo.last().map(|(l, _)| l.as_str())
    }
    pub fn redo_label(&self) -> Option<&str> {
        self.redo.last().map(|(l, _)| l.as_str())
    }

    pub fn undo(&mut self) -> Option<String> {
        self.sync(false);
        let (label, prev) = self.undo.pop()?;
        let cur = std::mem::replace(&mut self.project, prev);
        self.redo.push((label.clone(), cur));
        self.after_history();
        Some(label)
    }

    pub fn redo(&mut self) -> Option<String> {
        self.sync(false);
        let (label, next) = self.redo.pop()?;
        let cur = std::mem::replace(&mut self.project, next);
        self.undo.push((label.clone(), cur));
        self.after_history();
        Some(label)
    }

    fn after_history(&mut self) {
        self.baseline = self.project.clone();
        self.last_seen = self.project.clone();
        self.revision += 1;
        self.dirty = true;
        self.pending = false;
        self.prune_selection();
    }

    fn prune_selection(&mut self) {
        let p = &self.project;
        self.selection.retain(|id| p.find(*id).is_some());
        if let Some(cs) = self.current_screen {
            if p.screen(cs).is_none() {
                self.current_screen = p.screens.first().map(|s| s.id);
            }
        } else {
            self.current_screen = p.screens.first().map(|s| s.id);
        }
    }

    pub fn select(&mut self, id: Id) {
        self.selection = vec![id];
        if let Some(s) = self.project.screen_of(id) {
            self.current_screen = Some(s.id);
        }
    }
}
