//! Drawing the glyphs of the project's font assets in the editor's own UI (icon previews).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use eframe::egui::epaint::text::{FontInsert, FontPriority, InsertFontFamily};
use eframe::egui::{self, Color32, FontData, FontFamily, FontId, Id, Sense, Ui, Vec2};

/// A named glyph the text editor can offer.
#[derive(Clone)]
pub struct GlyphChoice {
    pub name: String,
    pub ch: char,
    /// The font asset's file.
    pub font: PathBuf,
}

/// A font asset file that egui has been asked to load.
#[derive(Clone)]
pub struct GlyphFont {
    data: Arc<Vec<u8>>,
    family: FontFamily,
}

impl GlyphFont {
    /// `None` when the file cannot be read as a font (egui would panic on it).
    pub fn load(ctx: &egui::Context, path: &Path) -> Option<GlyphFont> {
        let id = Id::new(("glyph-font", path));
        if let Some(cached) = ctx.data(|d| d.get_temp::<Option<GlyphFont>>(id)) {
            // fonts installed again (`set_fonts`) drop the ones added later
            if let Some(f) = &cached {
                f.register(ctx, path);
            }
            return cached;
        }
        let font = lvs_core::vfs::read(path).ok().filter(|b| lvs_core::fontsub::has_cmap(b)).map(|b| GlyphFont {
            data: Arc::new(b),
            family: FontFamily::Name(format!("asset-font:{}", path.display()).into()),
        });
        if let Some(f) = &font {
            f.register(ctx, path);
        }
        ctx.data_mut(|d| d.insert_temp(id, font.clone()));
        font
    }

    fn ready(&self, ctx: &egui::Context) -> bool {
        ctx.fonts(|f| f.definitions().families.contains_key(&self.family))
    }

    fn register(&self, ctx: &egui::Context, path: &Path) {
        if !self.ready(ctx) {
            let families = vec![InsertFontFamily { family: self.family.clone(), priority: FontPriority::Highest }];
            ctx.add_font(FontInsert::new(&path.display().to_string(), FontData::from_owned(self.data.to_vec()), families));
            ctx.request_repaint();
        }
    }

    pub fn has(&self, c: char) -> bool {
        lvs_core::fontsub::chars_in_font(&self.data, &BTreeSet::from([c])).is_ok_and(|s| s.contains(&c))
    }

    /// Paint `c` in a square of `size`; an empty square while the font loads or when it lacks the glyph.
    pub fn show(&self, ui: &mut Ui, c: char, size: f32, color: Color32) -> egui::Response {
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        if self.ready(ui.ctx()) && self.has(c) {
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, c, FontId::new(size * 0.8, self.family.clone()), color);
        }
        resp
    }
}
