//! Photos of the catalog boards (`lvs_core::boards`), embedded in the executable.
//!
//! To add one: put the file in `assets/boards/`, add a line to [`bytes`] with the board's `image` key.

use std::collections::HashMap;

use eframe::egui;

/// Encoded image bytes for a board's `image` key.
fn bytes(key: &str) -> Option<&'static [u8]> {
    Some(match key {
        "custom" => include_bytes!("../assets/boards/custom.png"),
        "elecrow-crowpanel-advance-7" => include_bytes!("../assets/boards/elecrow-crowpanel-advance-7.png"),
        "elecrow-crowpanel-5" => include_bytes!("../assets/boards/elecrow-crowpanel-5.png"),
        "elecrow-esp-terminal-35" => include_bytes!("../assets/boards/elecrow-esp-terminal-35.png"),
        "elecrow-pico-display-24" => include_bytes!("../assets/boards/elecrow-pico-display-24.png"),
        "elecrow-pico-display-35" => include_bytes!("../assets/boards/elecrow-pico-display-35.png"),
        "makerfabs-matouch-19-breakout" => include_bytes!("../assets/boards/makerfabs-matouch-19-breakout.png"),
        "makerfabs-matouch-35-parallel" => include_bytes!("../assets/boards/makerfabs-matouch-35-parallel.png"),
        "makerfabs-matouch-4-st7701" => include_bytes!("../assets/boards/makerfabs-matouch-4-st7701.png"),
        "makerfabs-matouch-7-parallel" => include_bytes!("../assets/boards/makerfabs-matouch-7-parallel.png"),
        "makerfabs-matouch-amoled-18" => include_bytes!("../assets/boards/makerfabs-matouch-amoled-18.png"),
        "makerfabs-matouch-rotary-21" => include_bytes!("../assets/boards/makerfabs-matouch-rotary-21.png"),
        "waveshare-esp32-c6-lcd-1-3" => include_bytes!("../assets/boards/waveshare-esp32-c6-lcd-1-3.png"),
        _ => return None,
    })
}

/// The photo as a texture, decoded once and cached in `cache`.
pub fn texture(ctx: &egui::Context, cache: &mut HashMap<String, egui::TextureHandle>, key: &str) -> Option<egui::TextureHandle> {
    let ck = format!("board:{key}");
    if let Some(t) = cache.get(&ck) {
        return Some(t.clone());
    }
    let img = image::load_from_memory(bytes(key)?).ok()?.to_rgba8();
    let ci = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], &img);
    let tex = ctx.load_texture(&ck, ci, egui::TextureOptions::LINEAR);
    cache.insert(ck, tex.clone());
    Some(tex)
}

/// Paint `key`'s photo centred inside `rect`, scaled to fit.
pub fn paint(ui: &egui::Ui, cache: &mut HashMap<String, egui::TextureHandle>, key: &str, rect: egui::Rect) {
    if let Some(tex) = texture(ui.ctx(), cache, key) {
        let ts = tex.size_vec2();
        let k = (rect.width() / ts.x).min(rect.height() / ts.y);
        let r = egui::Rect::from_center_size(rect.center(), ts * k);
        ui.painter().image(tex.id(), r, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
    }
}
