//! Float variables in real LVGL: buttons step them by decimals and the bound widgets follow.

use lvs_core::model::{Binding, Project};
use lvs_core::{ops, templates};
use lvs_sim::{Engine, SceneSpec};
use serde_json::json;

static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// A label, an arc and a slider bound to `level`, a button that adds 0.2 and one that sets 40.5.
fn project(label_text: Option<&str>, level: f64) -> Project {
    let mut p = templates::blank("float", 320, 240);
    let screen = p.screens[0].id;
    ops::add_variable(&mut p, "level", "float", json!(level)).unwrap();
    let add = |p: &mut Project, kind: &str, name: &str, x: i32, y: i32| {
        let id = ops::add_widget(p, screen, kind, None).unwrap();
        ops::rename_widget(p, id, name).unwrap();
        ops::patch_widget(p, id, &json!({"x": x, "y": y, "align": "top_left"})).unwrap();
        id
    };
    let readout = add(&mut p, "label", "readout", 10, 10);
    let arc = add(&mut p, "arc", "dial", 10, 40);
    let slider = add(&mut p, "slider", "bar1", 170, 60);
    ops::patch_widget(&mut p, slider, &json!({"w": 120})).unwrap();
    let up = add(&mut p, "button", "up", 170, 120);
    let set = add(&mut p, "button", "preset", 170, 180);
    let bind = |prop: &str, format: &str| Binding { prop: prop.into(), variable: "level".into(), format: format.into(), value: 0 };
    match label_text {
        Some(text) => {
            ops::patch_widget(&mut p, readout, &json!({"props": {"text": text}})).unwrap();
        }
        None => p.find_mut(readout).unwrap().bindings.push(bind("text", "Level %.1f")),
    }
    p.find_mut(arc).unwrap().bindings.push(bind("value", ""));
    p.find_mut(slider).unwrap().bindings.push(bind("value", ""));
    ops::add_event(&mut p, up, "clicked", "increment_variable", json!({"variable": "level", "delta": 0.2})).unwrap();
    ops::add_event(&mut p, set, "clicked", "set_variable", json!({"variable": "level", "value": "40.5"})).unwrap();
    p
}

fn settle(eng: &mut Engine, last: &mut Vec<u8>) {
    for _ in 0..10 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        if let Some(f) = eng.live_step() {
            *last = f.rgba;
        }
    }
}

fn click(eng: &mut Engine, at: (i32, i32), last: &mut Vec<u8>) {
    eng.live_pointer(at.0, at.1, true);
    settle(eng, last);
    eng.live_pointer(at.0, at.1, false);
    settle(eng, last);
}

/// The pixels of the label's line, the arc and the slider.
fn shown(rgba: &[u8]) -> Vec<u8> {
    let area = |x0: usize, y0: usize, x1: usize, y1: usize| (y0..y1).flat_map(move |y| rgba[(y * 320 + x0) * 4..(y * 320 + x1) * 4].to_vec());
    area(0, 0, 320, 36).chain(area(0, 36, 160, 200)).chain(area(160, 40, 320, 90)).collect()
}

#[test]
fn buttons_step_a_float_and_bound_widgets_follow() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let p = project(None, 39.0);
    let mut eng = Engine::new();
    let f = eng.live_start(&SceneSpec::from_project(&p, None, None, true)).unwrap();
    assert!(f.info.logs.iter().all(|l| !l.starts_with("error")), "{:?}", f.info.logs);
    let centre = |name: &str| {
        let r = f.rect_of(p.find_by_name(name).unwrap().id).unwrap().rect;
        (r.x + r.w / 2, r.y + r.h / 2)
    };
    // a project with the same variable and the text typed in looks the same
    let expected = |eng: &mut Engine, text: &str, level: f64| {
        let q = project(Some(text), level);
        shown(&eng.render(&SceneSpec::from_project(&q, None, None, false)).unwrap().rgba)
    };
    let mut last = f.rgba.clone();
    for _ in 0..3 {
        click(&mut eng, centre("up"), &mut last);
    }
    let stepped = shown(&last);
    click(&mut eng, centre("preset"), &mut last);
    let preset = shown(&last);
    // the slider writes back: dragged right from its knob (40.5 of 0..100 on 120 px) it sets a whole number past 50
    let (x, y) = centre("bar1");
    for (x, down) in [(x - 12, true), (x + 40, true), (x + 40, false)] {
        eng.live_pointer(x, y, down);
        settle(&mut eng, &mut last);
    }
    let dragged = last[..36 * 320 * 4].to_vec();
    // rendering ends the simulation, so the comparisons come last
    assert_eq!(stepped, expected(&mut eng, "Level 39.6", 39.6), "three steps of 0.2");
    assert_eq!(preset, expected(&mut eng, "Level 40.5", 40.5), "set to 40.5");
    assert_ne!(stepped, preset);
    let mut label = |v: i32| {
        let q = project(Some(&format!("Level {v}.0")), f64::from(v));
        eng.render(&SceneSpec::from_project(&q, None, None, false)).unwrap().rgba[..36 * 320 * 4].to_vec()
    };
    assert!((51..=100).any(|v| label(v) == dragged), "dragging the slider");
}
