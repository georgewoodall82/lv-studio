use lvs_core::*;
use lvs_sim::*;
use serde_json::json;
static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// A project containing every widget type with non-default settings.
pub fn kitchen_sink() -> Project {
    let mut p = templates::blank("sink", 800, 480);
    let s = p.screens[0].id;
    let mut x = 10;
    let mut y = 10;
    for def in registry::widget_defs() {
        if def.only_in.is_some() || def.kind == "screen" {
            continue;
        }
        let id = ops::add_widget(&mut p, s, def.kind, None).unwrap();
        let w = p.find_mut(id).unwrap();
        w.x = x;
        w.y = y;
        x += 150;
        if x > 650 {
            x = 10;
            y += 140;
        }
        if def.kind == "keyboard" {
            w.w = Dim::Px(300);
            w.h = Dim::Px(120);
        }
        if def.kind == "chart" || def.kind == "calendar" || def.kind == "tabview" || def.kind == "tileview" {
            w.w = Dim::Px(140);
            w.h = Dim::Px(130);
        }
    }
    p
}

#[test]
fn all_widgets_render_without_errors() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let p = kitchen_sink();
    // `LVS_DUMP_SINK=<file>` saves the project, handy for compiling its export against other LVGL versions
    if let Ok(path) = std::env::var("LVS_DUMP_SINK") {
        std::fs::write(path, serde_json::to_string(&p).unwrap()).unwrap();
    }
    let mut eng = Engine::new();
    let spec = SceneSpec::from_project(&p, None, None, false);
    assert!(spec.program.warnings.is_empty(), "{:?}", spec.program.warnings);
    let f = eng.render(&spec).unwrap();
    assert!(f.info.logs.iter().all(|l| !l.starts_with("error")), "{:#?}", f.info.logs);
    std::fs::write("/tmp/lvs_sink.png", f.to_png()).unwrap();
}

#[test]
fn every_emitted_function_exists() {
    let p = kitchen_sink();
    let prog = emit::build_program(&p);
    let mut missing = std::collections::BTreeSet::new();
    let mut check = |c: &ir::Call| {
        if c.func.starts_with("ui_") { return; }
        if lvgl_sys::fn_ptr(&c.func).is_none() { missing.insert(c.func.clone()); }
    };
    for s in &prog.screens {
        for st in &s.stmts { if let ir::Stmt::Call(c) = st { check(c) } }
        for h in &s.handlers {
            for st in &h.body { if let ir::Stmt::Call(c) = st { check(c) } }
        }
    }
    assert!(missing.is_empty(), "missing LVGL functions: {missing:?}");
}

#[test]
fn thermostat_renders_and_actions_work() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let p = templates::thermostat();
    let mut eng = Engine::new();
    let spec = SceneSpec::from_project(&p, None, None, true);
    let f = eng.live_start(&spec).unwrap();
    assert!(f.info.logs.iter().all(|l| !l.starts_with("error")), "{:?}", f.info.logs);
    // click the "plus" button: target_temp 21 -> 22
    let plus = p.find_by_name("btn_plus").unwrap().id;
    let r = f.rect_of(plus).unwrap().rect;
    let (cx, cy) = (r.x + r.w / 2, r.y + r.h / 2);
    eng.live_pointer(cx, cy, true);
    for _ in 0..5 { std::thread::sleep(std::time::Duration::from_millis(20)); eng.live_step(); }
    eng.live_pointer(cx, cy, false);
    for _ in 0..5 { std::thread::sleep(std::time::Duration::from_millis(20)); eng.live_step(); }
    // navigate to settings
    let b = p.find_by_name("btn_settings").unwrap().id;
    let r = f.rect_of(b).unwrap().rect;
    let (cx, cy) = (r.x + r.w / 2, r.y + r.h / 2);
    eng.live_pointer(cx, cy, true);
    for _ in 0..5 { std::thread::sleep(std::time::Duration::from_millis(20)); eng.live_step(); }
    eng.live_pointer(cx, cy, false);
    let mut last = None;
    for _ in 0..40 { std::thread::sleep(std::time::Duration::from_millis(20)); if let Some(fr) = eng.live_step() { last = Some(fr); } }
    let last = last.expect("frames after navigation");
    let settings = p.screen_by_name("settings").unwrap().id;
    assert_eq!(last.info.active_screen, Some(settings), "logs: {:?}", last.info.logs);
    std::fs::write("/tmp/lvs_live.png", last.to_png()).unwrap();
}

#[test]
fn every_style_property_applies_locally_and_shared() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut p = templates::blank("styles", 400, 300);
    let s = p.screens[0].id;
    let id = ops::add_widget(&mut p, s, "container", None).unwrap();
    let lbl = ops::add_widget(&mut p, id, "label", None).unwrap();
    let sid = ops::add_style(&mut p, "everything").unwrap();
    let mut shared = Props::new();
    for sp in registry::style_props() {
        // font defaults to a builtin; image props are skipped (no assets here)
        if matches!(sp.kind, registry::PropKind::Image) { continue; }
        let v = sp.default_value();
        p.find_mut(id).unwrap().styles.entry("main".into()).or_default().insert(sp.key.to_string(), v.clone());
        p.find_mut(id).unwrap().styles.entry("main:pressed".into()).or_default().insert(sp.key.to_string(), v.clone());
        shared.insert(sp.key.to_string(), v);
    }
    p.styles.iter_mut().find(|x| x.id == sid).unwrap().props = shared;
    p.find_mut(lbl).unwrap().style_refs.push(StyleRef { style: "everything".into(), selector: "main".into() });
    let spec = SceneSpec::from_project(&p, None, None, false);
    assert!(spec.program.warnings.is_empty(), "{:?}", spec.program.warnings);
    let mut eng = Engine::new();
    let f = eng.render(&spec).unwrap();
    let errs: Vec<_> = f.info.logs.iter().filter(|l| l.starts_with("error")).collect();
    assert!(errs.is_empty(), "{errs:#?}");
}

#[test]
fn flags_states_layouts_events_all_work() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut p = templates::blank("misc", 400, 300);
    let s = p.screens[0].id;
    let grid = ops::add_widget(&mut p, s, "container", None).unwrap();
    ops::patch_widget(&mut p, grid, &json!({"w": 380, "h": 200, "layout": {"kind": "grid", "cols": ["1fr", "100", "content"], "rows": ["content", "2fr"]}})).unwrap();
    for (i, k) in ["label", "button", "switch", "slider"].iter().enumerate() {
        let w = ops::add_widget(&mut p, grid, k, None).unwrap();
        ops::patch_widget(&mut p, w, &json!({"cell": {"col": i % 3, "row": i / 3, "x_align": "stretch"}})).unwrap();
    }
    let flex = ops::add_widget(&mut p, s, "container", None).unwrap();
    ops::patch_widget(&mut p, flex, &json!({"layout": {"kind": "flex", "flow": "row_wrap", "main": "space_around", "cross": "center", "track": "center"}, "w": 300, "h": 80, "y": 210})).unwrap();
    for _ in 0..3 {
        let b = ops::add_widget(&mut p, flex, "button", None).unwrap();
        ops::patch_widget(&mut p, b, &json!({"cell": {"grow": 1}, "flags": {"hidden": false, "clickable": true, "scrollable": false, "floating": false, "event_bubble": true}, "states": ["checked", "disabled"]})).unwrap();
        ops::add_event(&mut p, b, "clicked", "toggle_state", json!({"target": "button", "state": "checked"})).ok();
    }
    let st = &mut p.screens[0];
    st.events.push(EventHandler { trigger: "screen_loaded".into(), action: "show".into(), args: [("target".to_string(), json!("button"))].into_iter().collect() });
    let spec = SceneSpec::from_project(&p, None, None, true);
    let mut eng = Engine::new();
    let f = eng.live_start(&spec).unwrap();
    let errs: Vec<_> = f.info.logs.iter().filter(|l| l.starts_with("error")).collect();
    assert!(errs.is_empty(), "{errs:#?}");
    eng.live_stop();
}

#[test]
fn dropdown_list_part_is_styled() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut p = templates::blank("dd", 300, 200);
    let s = p.screens[0].id;
    let dd = ops::add_widget(&mut p, s, "dropdown", None).unwrap();
    ops::patch_widget(&mut p, dd, &json!({"x": 20, "y": 20, "style": {"list": {"bg_color": "#112233", "radius": 12}, "list_selected": {"bg_color": "#FF8800"}}})).unwrap();
    let spec = SceneSpec::from_project(&p, None, None, false);
    assert!(spec.program.warnings.is_empty(), "{:?}", spec.program.warnings);
    assert!(spec.program.screens[0].globals.iter().any(|(n, _)| n == "ui_dropdown_list"));
    let mut eng = Engine::new();
    let f = eng.render(&spec).unwrap();
    assert!(f.info.logs.iter().all(|l| !l.starts_with("error")), "{:?}", f.info.logs);
    let (files, w) = lvs_core::codegen::generate(&p, None).unwrap();
    assert!(w.is_empty());
    let c = files.iter().find(|f| f.path == "screens/ui_home.c").unwrap().as_str();
    assert!(c.contains("ui_dropdown_list = lv_dropdown_get_list(ui_dropdown)"));
    assert!(c.contains("lv_obj_set_style_bg_color(ui_dropdown_list, lv_color_hex(0x112233), LV_PART_MAIN | LV_STATE_DEFAULT)"));
    assert!(c.contains("LV_PART_SELECTED"));
}

#[test]
fn printer_pause_resume_and_navigation_work() {
    use std::time::Duration;
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let p = templates::printer();
    let mut eng = Engine::new();
    let first = p.screens[0].id;
    let f0 = eng.live_start(&SceneSpec::from_project(&p, None, Some(first), true)).unwrap();
    assert!(f0.info.logs.iter().all(|l| !l.starts_with("error")), "{:?}", f0.info.logs);
    let rect = |f: &Frame, n: &str| f.rect_of(p.find_by_name(n).unwrap().id).unwrap().clone();
    let chip = rect(&f0, "home_state");
    let before = f0.rgba.clone();
    let pause = rect(&f0, "btn_pause").rect;
    let (cx, cy) = (pause.x + pause.w / 2, pause.y + pause.h / 2);
    let mut last = None;
    let run = |eng: &mut Engine, steps: usize, last: &mut Option<Frame>| {
        for _ in 0..steps {
            std::thread::sleep(Duration::from_millis(20));
            if let Some(f) = eng.live_step() { *last = Some(f); }
        }
    };
    eng.live_pointer(cx, cy, false);
    run(&mut eng, 4, &mut last);
    eng.live_pointer(cx, cy, true);
    run(&mut eng, 6, &mut last);
    eng.live_pointer(cx, cy, false);
    run(&mut eng, 25, &mut last);
    let f = last.unwrap();
    assert!(f.info.logs.iter().all(|l| !l.starts_with("error")), "{:?}", f.info.logs);
    assert!(rect(&f, "btn_pause").hidden && !rect(&f, "btn_resume").hidden, "pause should swap to resume");
    // the bound state chip now says "Paused": its pixels changed
    let r = chip.rect;
    let mut diff = 0;
    for y in r.y..r.y + r.h {
        for x in r.x..r.x + r.w {
            let i = (y as usize * f.info.width as usize + x as usize) * 4;
            if f.rgba[i..i + 3] != before[i..i + 3] { diff += 1; }
        }
    }
    assert!(diff > 50, "state label did not change ({diff} px)");
}

#[test]
fn missing_lvgl_functions_are_reported_but_user_handlers_are_not() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut p = templates::blank("t", 200, 100);
    let s = p.screens[0].id;
    let b = ops::add_widget(&mut p, s, "button", None).unwrap();
    ops::add_event(&mut p, b, "clicked", "call_function", json!({"name": "lv_does_not_exist"})).unwrap();
    ops::add_event(&mut p, b, "clicked", "call_function", json!({"name": "my_handler"})).unwrap();
    let mut eng = Engine::new();
    let f0 = eng.live_start(&SceneSpec::from_project(&p, None, Some(s), true)).unwrap();
    let r = f0.rect_of(b).unwrap().rect;
    let (cx, cy) = (r.x + r.w / 2, r.y + r.h / 2);
    let mut logs: Vec<String> = vec![];
    eng.live_pointer(cx, cy, false);
    for (down, steps) in [(false, 3), (true, 5), (false, 20)] {
        eng.live_pointer(cx, cy, down);
        for _ in 0..steps {
            std::thread::sleep(std::time::Duration::from_millis(20));
            if let Some(f) = eng.live_step() { logs.extend(f.info.logs); }
        }
    }
    assert!(logs.iter().any(|l| l.starts_with("error:") && l.contains("lv_does_not_exist")), "{logs:?}");
    assert!(logs.iter().any(|l| l == "call my_handler()"), "{logs:?}");
    assert!(!logs.iter().any(|l| l.starts_with("error:") && l.contains("my_handler")), "{logs:?}");
}

#[test]
fn tab_pages_outside_the_view_are_clipped_and_start_tab_works() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut p = templates::blank("t", 480, 320);
    let s = p.screens[0].id;
    let tv = ops::add_widget(&mut p, s, "tabview", None).unwrap();
    let tabs: Vec<Id> = p.find(tv).unwrap().children.iter().map(|c| c.id).collect();
    let mut eng = Engine::new();
    let frame = |p: &Project, eng: &mut Engine| eng.render(&SceneSpec::from_project(p, None, None, false)).unwrap();

    let f = frame(&p, &mut eng);
    assert!(!f.rect_of(tabs[0]).unwrap().hidden);
    for t in &tabs[1..] {
        let r = f.rect_of(*t).unwrap();
        assert!(r.hidden, "page outside the tab view must count as clipped");
        assert_ne!(f.hit_test(r.rect.x + 5, r.rect.y + 5), Some(*t));
    }

    p.find_mut(tv).unwrap().props.insert("active_tab".into(), serde_json::json!(2));
    let f = frame(&p, &mut eng);
    assert!(f.info.logs.iter().all(|l| !l.starts_with("error")), "{:?}", f.info.logs);
    assert!(f.rect_of(tabs[0]).unwrap().hidden);
    assert!(!f.rect_of(tabs[2]).unwrap().hidden);
    let r = f.rect_of(tabs[2]).unwrap().rect;
    assert_eq!(f.hit_test(r.x + r.w / 2, r.y + r.h / 2), Some(tabs[2]));
}

#[test]
fn tileview_start_tile_works() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut p = templates::blank("t", 480, 320);
    let s = p.screens[0].id;
    let tv = ops::add_widget(&mut p, s, "tileview", None).unwrap();
    let tiles: Vec<Id> = p.find(tv).unwrap().children.iter().map(|c| c.id).collect();
    let mut eng = Engine::new();
    let f = eng.render(&SceneSpec::from_project(&p, None, None, false)).unwrap();
    assert!(f.rect_of(tiles[1]).unwrap().hidden);
    p.find_mut(tv).unwrap().props.insert("active_tile".into(), serde_json::json!(1));
    let f = eng.render(&SceneSpec::from_project(&p, None, None, false)).unwrap();
    assert!(f.info.logs.iter().all(|l| !l.starts_with("error")), "{:?}", f.info.logs);
    assert!(!f.rect_of(tiles[1]).unwrap().hidden && f.rect_of(tiles[0]).unwrap().hidden);
}

#[test]
fn flex_cross_center_and_baseline() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut p = templates::blank("t", 480, 320);
    let s = p.screens[0].id;
    let row = ops::add_widget(&mut p, s, "container", None).unwrap();
    {
        let w = p.find_mut(row).unwrap();
        w.w = Dim::Px(400);
        w.h = Dim::Px(120);
        w.layout = model::Layout { kind: "flex".into(), flow: "row".into(), cross: "center".into(), ..Default::default() };
    }
    let big = ops::add_widget(&mut p, row, "label", None).unwrap();
    let small = ops::add_widget(&mut p, row, "label", None).unwrap();
    p.find_mut(big).unwrap().styles.insert("main".into(), serde_json::from_value(serde_json::json!({"text_font": "montserrat_48"})).unwrap());
    p.find_mut(small).unwrap().styles.insert("main".into(), serde_json::from_value(serde_json::json!({"text_font": "montserrat_14"})).unwrap());
    let mut eng = Engine::new();
    let mut render = |p: &Project| eng.render(&SceneSpec::from_project(p, None, None, false)).unwrap();
    // `cross: center` alone centres a single line in a fixed height row (track follows cross)
    let f = render(&p);
    let (r, b) = (f.rect_of(row).unwrap().rect, f.rect_of(big).unwrap().rect);
    assert!((b.y + b.h / 2 - (r.y + r.h / 2)).abs() <= 2, "big label should be centred: {b:?} in {r:?}");
    // baseline alignment: the small label is lifted above the bottom edge of the big one
    p.find_mut(row).unwrap().layout.cross = "baseline".into();
    let f = render(&p);
    assert!(f.info.logs.iter().all(|l| !l.starts_with("error")), "{:?}", f.info.logs);
    let (b, sm) = (f.rect_of(big).unwrap().rect, f.rect_of(small).unwrap().rect);
    assert!(sm.y + sm.h < b.y + b.h, "small label must sit higher than the big one's bottom: {sm:?} vs {b:?}");
}

#[test]
fn preview_renders_in_the_display_colour_format() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut p = templates::blank("t", 200, 200);
    let s = p.screens[0].id;
    let bg = ops::add_widget(&mut p, s, "container", None).unwrap();
    {
        let w = p.find_mut(bg).unwrap();
        w.w = Dim::Px(200);
        w.h = Dim::Px(200);
        w.styles.insert("main".into(), serde_json::from_value(json!({"bg_color": "#102030", "bg_grad_dir": "ver", "bg_grad_color": "#304858", "bg_opa": 255, "border_width": 0, "radius": 0})).unwrap());
    }
    let mut eng = Engine::new();
    let mut distinct = |cf: &str| {
        p.display.color_format = cf.into();
        let f = eng.render(&SceneSpec::from_project(&p, None, None, false)).unwrap();
        assert!(f.info.logs.iter().all(|l| !l.starts_with("error")), "{:?}", f.info.logs);
        let col: Vec<[u8; 3]> = (0..200).map(|y| { let i = (y * 200 + 100) * 4; [f.rgba[i], f.rgba[i + 1], f.rgba[i + 2]] }).collect();
        let mut d = col.clone();
        d.dedup();
        (d.len(), col)
    };
    let (n32, _) = distinct("ARGB8888");
    let (n16, col) = distinct("RGB565");
    // a 16-bit panel shows fewer, coarser steps and only colours that fit in 5/6/5 bits
    assert!(n16 < n32, "565 should band: {n16} vs {n32}");
    let ok5 = |v: u8| (0..32u32).any(|x| ((x * 527 + 23) >> 6) as u8 == v);
    let ok6 = |v: u8| (0..64u32).any(|x| ((x * 259 + 33) >> 6) as u8 == v);
    assert!(col.iter().all(|c| ok5(c[0]) && ok6(c[1]) && ok5(c[2])), "pixels must be RGB565 values");
}

/// A subset font (what the export embeds) must draw exactly like the whole font, kerning included.
#[test]
fn subset_font_renders_like_the_full_font() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let full = root.join("assets/fonts/Inter.ttf");
    let tmp = std::env::temp_dir().join(format!("lvs_subset_font_{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let render = |path: &std::path::Path| {
        let mut p = templates::blank("t", 320, 160);
        let s = p.screens[0].id;
        let id = p.alloc_id();
        p.assets.push(Asset::new(id, "f", "font", &path.to_string_lossy(), "auto"));
        let l = ops::add_widget(&mut p, s, "label", None).unwrap();
        ops::patch_widget(&mut p, l, &json!({"props": {"text": "AVATAR To 22.5° Ünïcode Жук €"}, "style": {"text_font": "ttf:f:24"}, "x": 5, "y": 20})).unwrap();
        let spec = SceneSpec::from_project(&p, None, None, false);
        let f = Engine::new().render(&spec).unwrap();
        assert!(f.info.logs.iter().all(|l| !l.starts_with("error")), "{:?}", f.info.logs);
        (f.rgba, spec.program.used_chars())
    };
    let (whole, used) = render(&full);
    let mut chars = fontsub::base_chars();
    chars.extend(used);
    let data = std::fs::read(&full).unwrap();
    let sub = fontsub::subset_ttf(&data, &chars).unwrap();
    assert!(sub.bytes.len() * 4 < data.len(), "subset is {} of {} bytes", sub.bytes.len(), data.len());
    let small = tmp.join("subset.ttf");
    std::fs::write(&small, &sub.bytes).unwrap();
    let (cut, _) = render(&small);
    assert!(whole == cut, "the subset font draws differently from the whole font");
    // and the glyphs that were left out really are gone (the text is not just rendered from a fallback)
    let mut without = chars.clone();
    without.remove(&'Ж');
    without.remove(&'€');
    std::fs::write(&small, fontsub::subset_ttf(&data, &without).unwrap().bytes).unwrap();
    let (gone, _) = render(&small);
    assert!(whole != gone, "removing glyphs from the subset changed nothing");
    std::fs::remove_dir_all(&tmp).ok();
}

#[test]
fn icons_in_text_come_from_the_icon_font() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let lucide = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../lv-studio/assets/fonts/lucide.ttf");
    let render = |theme: &str, text: &str, font: &str, names: &[&str], icons: bool| {
        let mut p = templates::blank("t", 200, 80);
        p.theme.kind = theme.into();
        if icons {
            let id = p.alloc_id();
            let mut a = Asset::new(id, "icons", "font", &lucide.to_string_lossy(), "auto");
            a.glyphs = names.iter().map(|n| model::FontGlyph { name: n.to_string(), code: "U+E1C1".into() }).collect();
            p.assets.push(a);
        }
        let s = p.screens[0].id;
        // without a theme the screen has no background of its own
        ops::patch_widget(&mut p, s, &json!({"style": {"bg_color": "#FFFFFF", "bg_opa": 255}})).unwrap();
        let l = ops::add_widget(&mut p, s, "label", None).unwrap();
        ops::patch_widget(&mut p, l, &json!({"props": {"text": text}, "style": {"text_font": font}, "x": 5, "y": 20})).unwrap();
        let f = Engine::new().render(&SceneSpec::from_project(&p, None, None, false)).unwrap();
        assert!(f.info.logs.iter().all(|l| !l.starts_with("error")), "{:?}", f.info.logs);
        f.rgba
    };
    for theme in ["default", "simple", "none"] {
        for font in ["montserrat_14", "montserrat_28"] {
            let missing = render(theme, "\\N{lamp} Lamps", font, &[], false);
            let named = render(theme, "\\N{lamp} Lamps", font, &["lamp"], true);
            let by_code = render(theme, "\\U0000E1C1 Lamps", font, &[], true);
            let literal = render(theme, "\u{e1c1} Lamps", font, &["lamp"], true);
            assert!(named != missing, "{theme} {font}: the icon is not drawn");
            let diff = |a: &[u8], b: &[u8]| a.chunks(4).zip(b.chunks(4)).enumerate().filter(|(_, (x, y))| x != y).map(|(i, _)| (i % 200, i / 200)).collect::<Vec<_>>();
            assert!(named == by_code && named == literal, "{theme} {font}: by code {:?} literal {:?}", diff(&named, &by_code), diff(&named, &literal));
        }
    }
}

/// Removing the theme also strips the display's opaque backdrop, which left a screen without a background of its
/// own showing whatever was in the frame buffer.
#[test]
fn screen_without_a_theme_has_a_backdrop() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    for (format, expected) in [("RGB565", [255, 255, 255, 255]), ("ARGB8888", [0, 0, 0, 255])] {
        let mut p = templates::blank("t", 200, 80);
        p.theme.kind = "none".into();
        p.display.color_format = format.into();
        for _ in 0..4 {
            let f = Engine::new().render(&SceneSpec::from_project(&p, None, None, false)).unwrap();
            assert!(f.rgba.chunks(4).all(|px| px == expected), "{format}: first pixel {:?}", &f.rgba[..4]);
        }
    }
}

/// The editor turns a pointer position into x/y with the parent's child origin: LVGL counts from inside the
/// padding and border, not from the parent's outer edge.
#[test]
fn child_origin_is_inside_padding_and_border() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut p = templates::blank("t", 480, 320);
    let s = p.screens[0].id;
    let panel = ops::add_widget(&mut p, s, "container", None).unwrap();
    let style = [("pad_left", 17), ("pad_top", 9), ("border_width", 4)];
    p.find_mut(panel).unwrap().styles.insert("main".into(), style.iter().map(|(k, v)| (k.to_string(), json!(v))).collect());
    let child = ops::add_widget(&mut p, panel, "label", None).unwrap();
    p.find_mut(child).unwrap().align = "top_left".into();
    let mut eng = Engine::new();
    let f = eng.render(&SceneSpec::from_project(&p, None, Some(s), false)).unwrap();
    let (parent, label) = (f.rect_of(panel).unwrap(), f.rect_of(child).unwrap().rect);
    assert_eq!((label.x, label.y), parent.origin);
    assert_eq!(parent.origin, (parent.rect.x + 17 + 4, parent.rect.y + 9 + 4));
}
