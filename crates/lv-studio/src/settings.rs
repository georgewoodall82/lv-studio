//! Persisted editor preferences (`~/.config/lv-studio/settings.json`).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Settings {
    pub dark_ui: bool,
    pub recent: Vec<String>,
    pub mcp_enabled: bool,
    pub mcp_port: u16,
    pub snap: u32,
    pub show_grid: bool,
    pub show_rulers: bool,
    pub show_bounds: bool,
    pub bottom_open: bool,
    pub left_width: f32,
    pub right_width: f32,
    pub autosave_secs: u32,
    /// Parent folder of the last starter project (ESP-IDF / Arduino) that was created.
    pub last_starter_dir: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            dark_ui: true,
            recent: vec![],
            mcp_enabled: true,
            mcp_port: 7421,
            snap: 1,
            show_grid: false,
            show_rulers: true,
            show_bounds: false,
            bottom_open: false,
            left_width: 270.0,
            right_width: 330.0,
            autosave_secs: 60,
            last_starter_dir: String::new(),
        }
    }
}

fn path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("lv-studio").join("settings.json"))
}

impl Settings {
    pub fn load() -> Settings {
        path().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save(&self) {
        if let Some(p) = path() {
            if let Some(d) = p.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let _ = std::fs::write(p, serde_json::to_string_pretty(self).unwrap_or_default());
        }
    }

    pub fn add_recent(&mut self, p: &std::path::Path) {
        let s = p.to_string_lossy().to_string();
        self.recent.retain(|r| *r != s);
        self.recent.insert(0, s);
        self.recent.truncate(10);
        self.save();
    }
}

/// Where unsaved work is kept so it survives a crash.
pub fn recovery_path() -> Option<PathBuf> {
    dirs::cache_dir().map(|d| d.join("lv-studio").join("recovery.lvstudio"))
}
