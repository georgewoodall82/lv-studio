//! The shared layer in real LVGL: on top of every screen, following the screen that is loaded.

use lvs_core::*;
use lvs_sim::{Engine, Frame, SceneSpec};
use serde_json::json;

static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Two screens with a button in the same place, and a bar below them with one button per screen.
fn project() -> (Project, [Id; 3], [Id; 2]) {
    let mut p = templates::blank("Bar", 320, 240);
    let home = p.screens[0].id;
    ops::rename_widget(&mut p, home, "home").unwrap();
    let layer = ops::add_shared_layer(&mut p).unwrap();
    let other = ops::add_screen(&mut p, Some("other")).unwrap();
    let mut nav = [0, 0];
    for (n, (name, x)) in [("home", 0), ("other", 160)].into_iter().enumerate() {
        let b = ops::add_widget(&mut p, layer, "button", None).unwrap();
        ops::patch_widget(&mut p, b, &json!({"name": format!("nav_{name}"), "x": x, "y": 190, "w": 160, "h": 50, "current_on": name, "style": {"bg_color": "#202020", "radius": 0}})).unwrap();
        ops::add_event(&mut p, b, "clicked", "change_screen", json!({"screen": name})).unwrap();
        nav[n] = b;
    }
    (p, [home, other, layer], nav)
}

fn pixel(f: &Frame, x: u32, y: u32) -> [u8; 3] {
    let at = ((y * f.info.width + x) * 4) as usize;
    [f.rgba[at], f.rgba[at + 1], f.rgba[at + 2]]
}

/// Which of the two bar buttons is painted in its checked colour (the theme's red).
fn lit(f: &Frame) -> (bool, bool) {
    let red = |p: [u8; 3]| p[0] > 200 && p[1] < 90 && p[2] < 90;
    (red(pixel(f, 20, 200)), red(pixel(f, 180, 200)))
}

fn click(eng: &mut Engine, x: i32, y: i32) -> Frame {
    let mut last = None;
    for down in [false, true, false] {
        eng.live_pointer(x, y, down);
        for _ in 0..60 {
            std::thread::sleep(std::time::Duration::from_millis(10));
            last = eng.live_step().or(last);
        }
    }
    last.expect("the click redraws")
}

#[test]
fn each_screen_and_the_layer_alone_render() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (p, [home, other, layer], nav) = project();
    let mut eng = Engine::new();
    for (screen, expected) in [(home, (true, false)), (other, (false, true))] {
        let f = eng.render(&SceneSpec::from_project(&p, None, Some(screen), false)).unwrap();
        assert_eq!(lit(&f), expected);
        assert!(f.info.logs.is_empty(), "{:?}", f.info.logs);
        // a page reports its own widgets only, so the editor cannot drag the layer's from there
        assert!(f.rect_of(nav[0]).is_none());
    }
    let f = eng.render(&SceneSpec::from_project(&p, None, Some(layer), false)).unwrap();
    let r = f.rect_of(nav[1]).expect("the layer's widgets can be selected on its own tab").rect;
    assert_eq!((r.x, r.y, r.w, r.h), (160, 190, 160, 50));
    // the canvas only takes clicks on a frame that says it shows the screen being edited
    assert_eq!(f.info.active_screen, Some(layer));
    assert_eq!(f.hit_test(200, 210), Some(nav[1]));
}

#[test]
fn navigation_through_the_layer_works_and_hidden_screens_hide_it() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (mut p, [home, other, _], _) = project();
    // a button on the screen itself, under the (see-through) layer
    let under = ops::add_widget(&mut p, home, "button", None).unwrap();
    ops::patch_widget(&mut p, under, &json!({"name": "under", "x": 20, "y": 20, "w": 100, "h": 50})).unwrap();
    ops::add_event(&mut p, under, "clicked", "change_screen", json!({"screen": "other"})).unwrap();
    let mut eng = Engine::new();
    eng.live_start(&SceneSpec::from_project(&p, None, Some(home), true)).unwrap();
    let f = click(&mut eng, 70, 45);
    assert_eq!(lit(&f), (false, true), "the touch went through the layer, and the bar followed");
    let f = click(&mut eng, 40, 215);
    assert_eq!(lit(&f), (true, false), "the bar's own button navigates");
    eng.live_stop();

    p.find_mut(other).unwrap().hide_shared_layer = true;
    let bar = |f: &Frame| pixel(f, 20, 200) != pixel(f, 20, 100);
    let f = eng.render(&SceneSpec::from_project(&p, None, Some(other), false)).unwrap();
    assert!(!bar(&f), "hidden on this screen");
    let f = eng.render(&SceneSpec::from_project(&p, None, Some(home), false)).unwrap();
    assert!(bar(&f));
    eng.live_start(&SceneSpec::from_project(&p, None, Some(home), true)).unwrap();
    let f = click(&mut eng, 70, 45);
    assert!(!bar(&f), "the bar goes when a screen without it is loaded");
    eng.live_stop();
}

/// The bundled 3D printer example keeps its navigation bar in the layer: every button must lead to its screen.
#[test]
fn the_printer_example_navigates_through_its_layer() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let p = templates::example(0).unwrap();
    assert!(p.shared_layer().is_some());
    let mut eng = Engine::new();
    let mut f = eng.live_start(&SceneSpec::from_project(&p, None, Some(p.screens[0].id), true)).unwrap();
    for page in ["temps", "move", "files", "settings", "home"] {
        let button = p.find_by_name(&format!("nav_{page}")).unwrap();
        let r = f.rect_of(button.id).expect("the bar is there on every screen").rect;
        f = click(&mut eng, r.x + r.w / 2, r.y + r.h / 2);
        assert_eq!(f.info.active_screen, Some(p.screen_by_name(page).unwrap().id), "{page}");
    }
    assert!(f.info.logs.iter().all(|l| !l.starts_with("error")), "{:?}", f.info.logs);
}
