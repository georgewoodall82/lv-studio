use std::path::{Path, PathBuf};
use std::process::Command;

use lvs_core::*;
use serde_json::json;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
}

/// The newest target must build without deprecation warnings (only the list widget is exempt: LVGL
/// 9.6 deprecated the widget itself).
#[test]
fn generated_c_compiles_against_lvgl() {
    check_version("9.6");
}

/// Every supported target compiles against the vendored (9.6) headers. LVGL's API maps keep the
/// old names alive there, so this proves that the old spellings in `compat.rs` are real names.
/// Names that only exist in the older headers cannot be tested without them.
#[test]
fn every_target_version_compiles() {
    for v in lvs_core::compat::SUPPORTED {
        check_version(v);
    }
}

fn check_version(version: &str) {
    let root = repo();
    let tmp = std::env::temp_dir().join(format!("lvs_codegen_test_{}_{}", std::process::id(), version));
    std::fs::create_dir_all(&tmp).unwrap();

    // assets
    let png = tmp.join("logo.png");
    image::RgbaImage::from_fn(24, 16, |x, y| image::Rgba([(x * 10) as u8, (y * 15) as u8, 128, if x > 12 { 255 } else { 120 }])).save(&png).unwrap();

    let mut p = templates::thermostat();
    let home = p.screens[0].id;
    let aid = p.alloc_id();
    p.assets.push(Asset::new(aid, "logo", "image", &png.to_string_lossy(), "auto"));
    let fid = p.alloc_id();
    p.assets.push(Asset::new(fid, "inter", "font", &root.join("assets/fonts/Inter.ttf").to_string_lossy(), "auto"));
    // an icon font: text fonts get it as their fallback
    let iid = p.alloc_id();
    let mut icons = Asset::new(iid, "icons", "font", &root.join("crates/lv-studio/assets/fonts/lucide.ttf").to_string_lossy(), "auto");
    icons.glyphs.push(model::FontGlyph { name: "lamp".into(), code: "U+E1C1".into() });
    p.assets.push(icons);
    for style in [json!({}), json!({"text_font": "ttf:inter:20"})] {
        let l = ops::add_widget(&mut p, home, "label", None).unwrap();
        ops::patch_widget(&mut p, l, &json!({"props": {"text": "\\N{lamp} lamp"}, "style": style})).unwrap();
    }
    let img = ops::add_widget(&mut p, home, "image", None).unwrap();
    ops::patch_widget(&mut p, img, &json!({"props": {"src": "logo"}, "x": 300, "y": 60})).unwrap();
    let rl = p.find_by_name("room_label").unwrap().id;
    ops::patch_widget(&mut p, rl, &json!({"style": {"text_font": "ttf:inter:20"}})).unwrap();
    // components, chart, table, line, buttonmatrix
    for k in ["chart", "table", "line", "buttonmatrix", "tabview", "list", "msgbox", "qrcode", "calendar", "keyboard", "dropdown", "roller", "textarea", "spinbox", "led", "scale", "spinner", "bar", "slider", "checkbox", "switch", "tileview"] {
        ops::add_widget(&mut p, home, k, None).unwrap();
    }
    let ta = p.find_by_name("textarea").unwrap().id;
    let kb = p.find_by_name("keyboard").unwrap().id;
    ops::patch_widget(&mut p, kb, &json!({"props": {"textarea": "textarea"}})).unwrap();
    let _ = ta;
    ops::add_event(&mut p, kb, "clicked", "call_function", json!({"name": "my_custom_handler"})).unwrap();
    ops::add_event(&mut p, kb, "value_changed", "toggle_visibility", json!({"target": "textarea"})).unwrap();
    let fo = p.find_by_name("footer").unwrap().id;
    let cid = ops::make_component(&mut p, fo, "footer_bar").unwrap();
    let _ = cid;
    ops::instantiate_component(&mut p, home, "footer_bar", None).unwrap();
    // a shared layer, highlighted and hidden per screen
    let layer = ops::add_shared_layer(&mut p).unwrap();
    let second = ops::add_screen(&mut p, Some("second")).unwrap();
    ops::patch_widget(&mut p, second, &json!({"hide_shared_layer": true})).unwrap();
    let first = p.screens[0].name.clone();
    let nav = ops::add_widget(&mut p, layer, "button", None).unwrap();
    ops::patch_widget(&mut p, nav, &json!({"current_on": first})).unwrap();
    ops::add_event(&mut p, nav, "clicked", "change_screen", json!({"screen": "second"})).unwrap();

    p.export.lvgl_version = version.into();
    let issues = validate::validate(&p);
    assert!(issues.iter().all(|i| i.level != validate::Level::Error), "{issues:#?}");

    let (files, warnings) = codegen::generate(&p, None).unwrap();
    // 9.0 has no observer, the generator says so
    assert!(warnings.iter().all(|w| version == "9.0" && w.contains("variables need LVGL 9.1")), "{warnings:?}");
    let out = tmp.join("ui");
    codegen::write_files(&files, &out).unwrap();

    let lvgl = root.join("third_party/lvgl");
    let conf = root.join("crates/lvgl-sys");
    let mut failed = vec![];
    let mut n = 0;
    for f in &files {
        if !f.path.ends_with(".c") { continue; }
        n += 1;
        // LVGL deprecated the list widget itself in 9.6; everything else must build warning free
        let uses_list = f.as_str().contains("lv_list_") || version != "9.6";
        let o = Command::new("cc")
            .args(["-fsyntax-only", "-std=gnu11", "-Wall", "-Wextra", "-Wno-unused-parameter", "-Wno-cpp", "-Werror=implicit-function-declaration", "-DLV_CONF_INCLUDE_SIMPLE"])
            .args(if uses_list { vec!["-Wno-deprecated-declarations"] } else { vec![] })
            .arg(format!("-I{}", lvgl.display()))
            .arg(format!("-I{}", conf.display()))
            .arg(format!("-I{}", out.display()))
            .arg(out.join(&f.path))
            .output()
            .unwrap();
        if !o.status.success() || !o.stderr.is_empty() {
            failed.push(format!("{}:\n{}", f.path, String::from_utf8_lossy(&o.stderr)));
        }
    }
    assert!(n > 5);
    assert!(failed.is_empty(), "LVGL {version}:\n{}", failed.join("\n"));
    std::fs::remove_dir_all(&tmp).ok();
}

#[test]
fn printer_example_compiles_and_renders() {
    let root = repo();
    let tmp = std::env::temp_dir().join(format!("lvs_printer_test_{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let p = templates::printer();
    let issues = validate::validate(&p);
    assert!(issues.is_empty(), "{issues:#?}");
    let (files, warnings) = codegen::generate(&p, None).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    let out = tmp.join("ui");
    codegen::write_files(&files, &out).unwrap();
    let lvgl = root.join("third_party/lvgl");
    let conf = root.join("crates/lvgl-sys");
    for f in files.iter().filter(|f| f.path.ends_with(".c")) {
        let o = Command::new("cc")
            .args(["-fsyntax-only", "-std=gnu11", "-Wall", "-Wextra", "-Wno-unused-parameter", "-Wno-cpp", "-Werror=implicit-function-declaration", "-DLV_CONF_INCLUDE_SIMPLE"])
            .arg(format!("-I{}", lvgl.display()))
            .arg(format!("-I{}", conf.display()))
            .arg(format!("-I{}", out.display()))
            .arg(out.join(&f.path))
            .output()
            .unwrap();
        assert!(o.status.success() && o.stderr.is_empty(), "{}:\n{}", f.path, String::from_utf8_lossy(&o.stderr));
    }
    std::fs::remove_dir_all(&tmp).ok();

    // every screen renders without LVGL errors and no layout runs away (content sizing regression)
    let mut eng = lvs_sim::Engine::new();
    for sc in &p.screens {
        let f = eng.render(&lvs_sim::SceneSpec::from_project(&p, None, Some(sc.id), false)).unwrap();
        assert!(f.info.logs.is_empty(), "{}: {:?}", sc.name, f.info.logs);
        for r in &f.info.rects {
            assert!(r.rect.w < 2000 && r.rect.h < 2000, "{}: widget {} has size {}x{}", sc.name, r.id, r.rect.w, r.rect.h);
        }
    }
}
