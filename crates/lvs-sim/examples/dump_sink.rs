//! Generates examples/widget-gallery.lvstudio: every widget, grouped on four screens.
use lvs_core::*;
use serde_json::json;
fn main() {
    let mut p = templates::blank("Widget gallery", 800, 480);
    p.display.device = "Generic 800 × 480 (7\")".into();
    p.theme.primary = "#E9A43C".into();
    p.theme.secondary = "#4FB7A8".into();
    // screens
    let first = p.screens[0].id;
    ops::rename_widget(&mut p, first, "basic").unwrap();
    let mut screens = vec![("basic", first)];
    for n in ["input", "display", "containers"] {
        screens.push((n, ops::add_screen(&mut p, Some(n)).unwrap()));
    }
    for (_, id) in &screens {
        ops::patch_widget(&mut p, *id, &json!({"layout": {"kind": "flex", "flow": "row_wrap", "main": "start", "cross": "center", "track": "start"},
            "style": {"pad_top": 20, "pad_left": 20, "pad_right": 20, "pad_row": 22, "pad_column": 22}})).unwrap();
    }
    let target = |cat: &str| match cat { "Basic" => 0, "Input" => 1, "Display" => 2, _ => 3 };
    for def in registry::widget_defs() {
        if def.only_in.is_some() || def.kind == "screen" { continue; }
        let sid = screens[target(def.category)].1;
        let id = ops::add_widget(&mut p, sid, def.kind, None).unwrap();
        let w = p.find_mut(id).unwrap();
        match def.kind {
            "keyboard" => { w.w = Dim::Px(500); w.h = Dim::Px(190); }
            "chart" => { w.w = Dim::Px(300); w.h = Dim::Px(170); }
            "tabview" | "tileview" => { w.w = Dim::Px(320); w.h = Dim::Px(190); }
            "list" => { w.w = Dim::Px(200); w.h = Dim::Px(190); }
            "container" => { w.w = Dim::Px(120); w.h = Dim::Px(90); }
            _ => {}
        }
        if def.kind == "image" {
            // placeholder: a symbol glyph works without an asset
            w.props.insert("src".into(), json!(palette::symbol_char("image").unwrap().to_string()));
            w.styles.entry("main".into()).or_default().insert("text_font".into(), json!("montserrat_48"));
        }
        if def.kind == "textarea" { w.w = Dim::Px(240); w.h = Dim::Px(90); }
    }
    std::fs::write(std::env::args().nth(1).unwrap(), p.to_json()).unwrap();
}
