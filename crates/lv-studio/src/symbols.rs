//! Pictures of LVGL's built-in symbols (`{plus}`, `{wifi}`, …) for the editor's lists.
//!
//! `assets/symbols.png` is drawn by LVGL itself: one square per entry of [`SYMBOLS`], in that order, side by side, grey
//! level = coverage. After changing the list, redraw it with `LVS_WRITE_SYMBOLS=1 cargo test -p lv-studio symbol_sheet`.

use eframe::egui::{self, Color32, Id, Sense, Ui, Vec2};
use lvs_core::palette::SYMBOLS;

#[cfg(test)]
const CELL: usize = 24;
const SHEET: &[u8] = include_bytes!("../assets/symbols.png");

fn texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let id = Id::new("lvgl-symbol-sheet");
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(t);
    }
    let grey = image::load_from_memory(SHEET).ok()?.to_luma8();
    let pixels = grey.as_raw().iter().map(|&a| Color32::from_white_alpha(a)).collect();
    let image = egui::ColorImage::new([grey.width() as usize, grey.height() as usize], pixels);
    let t = ctx.load_texture("lvgl-symbols", image, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    Some(t)
}

/// Paint symbol number `index` of [`SYMBOLS`] in a square of `size`.
pub fn show(ui: &mut Ui, index: usize, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    if let Some(t) = texture(ui.ctx()) {
        let u = |i: usize| i as f32 / SYMBOLS.len() as f32;
        let uv = egui::Rect::from_min_max(egui::pos2(u(index), 0.0), egui::pos2(u(index + 1), 1.0));
        ui.painter().image(t.id(), rect, uv, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lvs_core::{ops, templates};
    use serde_json::json;

    fn draw() -> image::GrayImage {
        let mut p = templates::blank("symbols", (SYMBOLS.len() * CELL) as u32, CELL as u32);
        p.display.color_format = "ARGB8888".into();
        let screen = p.screens[0].id;
        ops::patch_widget(&mut p, screen, &json!({"style": {"bg_color": "#000000", "bg_opa": 255}})).unwrap();
        for (i, (_, code)) in SYMBOLS.iter().enumerate() {
            let label = ops::add_widget(&mut p, screen, "label", None).unwrap();
            let style = json!({"text_font": "montserrat_20", "text_color": "#FFFFFF", "text_align": "center"});
            let patch = json!({"props": {"text": char::from_u32(*code).unwrap().to_string()}, "style": style, "x": i * CELL, "y": 1, "w": CELL});
            ops::patch_widget(&mut p, label, &patch).unwrap();
        }
        let frame = lvs_sim::Engine::new().render(&lvs_sim::SceneSpec::from_project(&p, None, None, false)).unwrap();
        image::GrayImage::from_raw(frame.info.width, frame.info.height, frame.rgba.chunks(4).map(|px| px[0]).collect()).unwrap()
    }

    #[test]
    fn symbol_sheet_matches_lvgl() {
        let drawn = draw();
        if std::env::var_os("LVS_WRITE_SYMBOLS").is_some() {
            drawn.save(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/symbols.png")).unwrap();
            return;
        }
        let stored = image::load_from_memory(SHEET).unwrap().to_luma8();
        assert_eq!(stored.dimensions(), drawn.dimensions(), "redraw the sheet (see the module docs)");
        assert!(stored == drawn, "redraw the sheet (see the module docs)");
    }
}
