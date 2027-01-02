//! Types exchanged between the editor and the LVGL runtime.

use std::path::Path;

use serde::{Deserialize, Serialize};

use lvs_core::emit::build_program;
use lvs_core::ir::Program;
use lvs_core::model::{Id, Project};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AssetSpec {
    pub name: String,
    pub kind: String,
    /// Absolute path of the file.
    pub path: String,
    pub format: String,
    /// For images: scale to this width and height.
    #[serde(default)]
    pub size: Option<[u32; 2]>,
}

/// Everything the runtime needs to build a scene.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SceneSpec {
    pub program: Program,
    pub assets: Vec<AssetSpec>,
    pub display_cf: String,
    /// Screen to show (by widget id); `None` = the first screen.
    pub screen: Option<Id>,
    /// Register event handlers / run animations (interactive simulation).
    pub live: bool,
}

impl SceneSpec {
    pub fn from_project(p: &Project, base: Option<&Path>, screen: Option<Id>, live: bool) -> SceneSpec {
        let program = build_program(p);
        let assets = p
            .assets
            .iter()
            .map(|a| AssetSpec {
                name: a.name.clone(),
                kind: a.kind.clone(),
                path: lvs_core::assets::resolve_path(base, &a.path).to_string_lossy().to_string(),
                format: a.format.clone(),
                size: a.size,
            })
            .collect();
        SceneSpec { program, assets, display_cf: p.display.color_format.clone(), screen, live }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct WidgetRect {
    pub id: Id,
    pub rect: Rect,
    /// The part of `rect` that is actually visible: LVGL clips every widget to its ancestors
    /// (e.g. the pages of a tab view that are scrolled out of view).
    #[serde(default)]
    pub clip: Rect,
    /// Hidden (own flag or an ancestor's) or entirely clipped away by an ancestor.
    pub hidden: bool,
    /// Where a child at position 0,0 goes: inside the padding and border, moved by the scroll position.
    #[serde(default)]
    pub origin: (i32, i32),
    /// Entirely outside one of its parents (or the screen), so none of it is drawn although nothing hid it.
    pub out_of_view: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct FrameInfo {
    pub width: u32,
    pub height: u32,
    pub rects: Vec<WidgetRect>,
    pub logs: Vec<String>,
    /// Screen currently shown by the runtime.
    pub active_screen: Option<Id>,
    pub seq: u64,
}

#[derive(Clone, Debug, Default)]
pub struct Frame {
    pub info: FrameInfo,
    /// RGBA8, `width * height * 4`.
    pub rgba: Vec<u8>,
}

impl Frame {
    pub fn rect_of(&self, id: Id) -> Option<&WidgetRect> {
        self.info.rects.iter().find(|r| r.id == id)
    }

    /// Topmost visible widget at a point (later entries are drawn on top).
    pub fn hit_test(&self, x: i32, y: i32) -> Option<Id> {
        self.info.rects.iter().rev().find(|r| !r.hidden && r.clip.contains(x, y)).map(|r| r.id)
    }

    pub fn to_png(&self) -> Vec<u8> {
        let mut out = Vec::new();
        if let Some(img) = image::RgbaImage::from_raw(self.info.width, self.info.height, self.rgba.clone()) {
            let _ = img.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png);
        }
        out
    }
}
