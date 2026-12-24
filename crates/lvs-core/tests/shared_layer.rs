//! The shared layer: a screen-like root drawn on every screen (navigation and status bars).

use lvs_core::*;
use serde_json::json;

/// `home` and `other`, a layer with a navigation button for each, and no shared layer on `splash`.
fn project() -> Project {
    let mut p = templates::blank("Bar", 320, 240);
    let home = p.screens[0].id;
    ops::rename_widget(&mut p, home, "home").unwrap();
    let layer = ops::add_shared_layer(&mut p).unwrap();
    ops::add_screen(&mut p, Some("other")).unwrap();
    let splash = ops::add_screen(&mut p, Some("splash")).unwrap();
    ops::patch_widget(&mut p, splash, &json!({"hide_shared_layer": true})).unwrap();
    for (n, name) in ["home", "other"].into_iter().enumerate() {
        let b = ops::add_widget(&mut p, layer, "button", None).unwrap();
        ops::patch_widget(&mut p, b, &json!({"name": format!("nav_{name}"), "x": 160 * n, "y": 190, "w": 160, "h": 50, "current_on": name})).unwrap();
        ops::add_event(&mut p, b, "clicked", "change_screen", json!({"screen": name})).unwrap();
    }
    p
}

fn exported(p: &Project, language: &str, path: &str) -> String {
    let mut p = p.clone();
    p.export.language = language.into();
    let (files, warnings) = codegen::generate(&p, None).unwrap();
    assert!(warnings.is_empty(), "{language}: {warnings:?}");
    files.iter().find(|f| f.path.ends_with(path)).unwrap_or_else(|| panic!("{language}: no {path}")).as_str()
}

#[test]
fn there_is_one_layer_and_it_stays_last() {
    let mut p = project();
    let names: Vec<&str> = p.screens.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["home", "other", "splash", "shared_layer"]);
    assert_eq!(p.pages().count(), 3);
    let layer = p.shared_layer().unwrap().id;
    assert!(ops::add_shared_layer(&mut p).is_err());
    assert!(ops::duplicate_widget(&mut p, layer).is_err());
    assert!(validate::validate(&p).is_empty(), "{:?}", validate::validate(&p));

    // renaming a screen keeps the buttons that are highlighted on it
    let home = p.screens[0].id;
    ops::rename_widget(&mut p, home, "start").unwrap();
    assert_eq!(p.find_by_name("nav_home").unwrap().current_on, "start");

    // only screens can hide the layer, and only a screen can be the current one
    let nav = p.find_by_name("nav_home").unwrap().id;
    assert!(ops::patch_widget(&mut p, nav, &json!({"hide_shared_layer": true})).is_err());
    assert!(ops::patch_widget(&mut p, nav, &json!({"current_on": "shared_layer"})).is_err());
    assert!(ops::patch_widget(&mut p, nav, &json!({"current_on": "nowhere"})).is_err());
    assert!(ops::patch_widget(&mut p, layer, &json!({"hide_shared_layer": true})).is_err());

    // a project of nothing but the layer has no screen to show
    p.screens.retain(|s| s.shared_layer);
    assert!(validate::validate(&p).iter().any(|i| i.level == validate::Level::Error));
}

#[test]
fn projects_without_a_layer_save_as_before() {
    let text = serde_json::to_string(&templates::thermostat()).unwrap();
    for key in ["shared_layer", "hide_shared_layer", "current_on"] {
        assert!(!text.contains(key), "{key}");
    }
    let p = project();
    let back: Project = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
    assert!(back.shared_layer().is_some());
    assert!(back.screens[2].hide_shared_layer);
    assert_eq!(back.find_by_name("nav_other").unwrap().current_on, "other");
}

#[test]
fn c_puts_the_layer_on_the_top_layer_and_follows_the_screen() {
    let p = project();
    let layer = exported(&p, "c", "ui_shared_layer.c");
    assert!(layer.contains("lv_display_get_layer_top(lv_display_get_default())"), "{layer}");
    assert!(layer.contains("lv_obj_set_clickable(ui_shared_layer, false);"), "{layer}");
    let other = exported(&p, "c", "ui_other.c");
    assert!(other.contains("LV_EVENT_SCREEN_LOAD_START"), "{other}");
    assert!(other.contains("lv_obj_add_state(ui_nav_other, LV_STATE_CHECKED);"), "{other}");
    assert!(other.contains("lv_obj_remove_state(ui_nav_home, LV_STATE_CHECKED);"), "{other}");
    assert!(other.contains("lv_obj_set_hidden(ui_shared_layer, false);"), "{other}");
    assert!(exported(&p, "c", "ui_splash.c").contains("lv_obj_set_hidden(ui_shared_layer, true);"));
    // the screen shown first is not loaded by an event, so the layer is built in its state
    assert!(layer.contains("lv_obj_add_state(ui_nav_home, LV_STATE_CHECKED);"), "{layer}");
}

#[test]
fn the_python_exports_use_the_top_layer() {
    for language in ["micropython", "circuitpython"] {
        let py = exported(&project(), language, "ui.py");
        assert!(py.contains("lv.display_get_default().get_layer_top()"), "{language}: {py}");
        assert!(py.contains("def ui_on_other_shared_layer(e):"), "{language}: {py}");
    }
}

#[test]
fn esphome_uses_its_top_layer_and_not_another_page() {
    let mut p = project();
    p.export.language = "esphome".into();
    let yaml = exported(&p, "esphome", "ui.yaml");
    assert!(yaml.contains("\n  top_layer:\n    widgets:\n"), "{yaml}");
    assert!(!yaml.contains("id: ui_shared_layer_page") && !yaml.contains("- id: ui_shared_layer\n"), "{yaml}");
    assert!(yaml.contains("on_load:"), "{yaml}");
    assert!(yaml.contains("lvgl.widget.hide: ui_shared_layer"), "{yaml}");
}

#[test]
fn a_screen_cannot_be_changed_to_the_layer() {
    let mut p = project();
    let nav = p.find_by_name("nav_home").unwrap().id;
    ops::add_event(&mut p, nav, "long_pressed", "change_screen", json!({"screen": "shared_layer"})).unwrap();
    let (_, warnings) = codegen::generate(&p, None).unwrap();
    assert!(warnings.iter().any(|w| w.contains("shared_layer")), "{warnings:?}");
}
