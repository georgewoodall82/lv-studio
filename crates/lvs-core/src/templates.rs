//! Device presets and starter projects.

use serde_json::{json, Value};

use crate::model::*;
use crate::ops;

pub struct DevicePreset {
    pub name: &'static str,
    pub width: u32,
    pub height: u32,
    pub round: bool,
    pub color_format: &'static str,
    pub dpi: u32,
}

pub const DEVICES: &[DevicePreset] = &[
    DevicePreset { name: "Generic 320 × 240", width: 320, height: 240, round: false, color_format: "RGB565", dpi: 130 },
    DevicePreset { name: "Generic 480 × 320", width: 480, height: 320, round: false, color_format: "RGB565", dpi: 130 },
    DevicePreset { name: "Generic 480 × 272 (4.3\")", width: 480, height: 272, round: false, color_format: "RGB565", dpi: 130 },
    DevicePreset { name: "Generic 800 × 480 (7\")", width: 800, height: 480, round: false, color_format: "RGB565", dpi: 130 },
    DevicePreset { name: "Generic 1024 × 600", width: 1024, height: 600, round: false, color_format: "RGB565", dpi: 130 },
    DevicePreset { name: "Generic 1280 × 800", width: 1280, height: 800, round: false, color_format: "ARGB8888", dpi: 150 },
    DevicePreset { name: "Full HD 1920 × 1080", width: 1920, height: 1080, round: false, color_format: "ARGB8888", dpi: 160 },
    DevicePreset { name: "Portrait 240 × 320", width: 240, height: 320, round: false, color_format: "RGB565", dpi: 130 },
    DevicePreset { name: "Portrait 320 × 480", width: 320, height: 480, round: false, color_format: "RGB565", dpi: 130 },
    DevicePreset { name: "Portrait 480 × 800", width: 480, height: 800, round: false, color_format: "RGB565", dpi: 130 },
    DevicePreset { name: "ESP32-S3-BOX / M5Stack 320 × 240", width: 320, height: 240, round: false, color_format: "RGB565", dpi: 130 },
    DevicePreset { name: "WT32-SC01 Plus 480 × 320", width: 480, height: 320, round: false, color_format: "RGB565", dpi: 130 },
    DevicePreset { name: "ESP32-S3 7\" panel 800 × 480", width: 800, height: 480, round: false, color_format: "RGB565", dpi: 130 },
    DevicePreset { name: "STM32F746 Discovery 480 × 272", width: 480, height: 272, round: false, color_format: "ARGB8888", dpi: 130 },
    DevicePreset { name: "Round 240 × 240 (1.28\")", width: 240, height: 240, round: true, color_format: "RGB565", dpi: 130 },
    DevicePreset { name: "Round 360 × 360 (1.85\")", width: 360, height: 360, round: true, color_format: "RGB565", dpi: 130 },
    DevicePreset { name: "Round 454 × 454 (AMOLED watch)", width: 454, height: 454, round: true, color_format: "RGB565", dpi: 150 },
    DevicePreset { name: "Round 480 × 480 (2.1\")", width: 480, height: 480, round: true, color_format: "RGB565", dpi: 130 },
    DevicePreset { name: "Square 240 × 240", width: 240, height: 240, round: false, color_format: "RGB565", dpi: 130 },
    DevicePreset { name: "Square 720 × 720", width: 720, height: 720, round: false, color_format: "RGB565", dpi: 130 },
    DevicePreset { name: "Monochrome 128 × 64", width: 128, height: 64, round: false, color_format: "RGB565", dpi: 130 },
];

pub fn apply_device(p: &mut Project, d: &DevicePreset) {
    p.display.width = d.width;
    p.display.height = d.height;
    p.display.round = d.round;
    p.display.color_format = d.color_format.into();
    p.display.dpi = d.dpi;
    p.display.device = d.name.into();
    p.display.board.clear();
    // a generic device preset has no hardware description; never leave the previous board's custom one attached
    p.display.hw = None;
    for s in p.screens.iter_mut() {
        s.w = Dim::Px(d.width as i32);
        s.h = Dim::Px(d.height as i32);
    }
}

/// Connect the two existing thermostat variables using ordinary bindings.
pub fn connect_thermostat(p: &mut Project, entity: &str) -> Result<(), String> {
    let target = HomeAssistant { entity: entity.into(), attribute: "temperature".into(), write: true };
    if let Some(problem) = target.problem("int") {
        return Err(problem.into());
    }
    for (name, kind) in [("target_temp", "int"), ("status", "string")] {
        if !p.variable(name).is_some_and(|v| v.kind == kind && v.home_assistant.is_none()) {
            return Err(format!("The preset needs an unlinked {kind} variable named {name}."));
        }
    }
    for v in &mut p.variables {
        match v.name.as_str() {
            "target_temp" => v.home_assistant = Some(target.clone()),
            "status" => v.home_assistant = Some(HomeAssistant { entity: entity.into(), attribute: "hvac_action".into(), write: false }),
            _ => {}
        }
    }
    Ok(())
}

pub fn blank(name: &str, width: u32, height: u32) -> Project {
    let mut p = Project::new(name, width, height);
    ops::add_screen(&mut p, Some("home")).unwrap();
    p
}

fn add(p: &mut Project, parent: Id, kind: &str, patch: Value) -> Id {
    let id = ops::add_widget(p, parent, kind, None).unwrap_or_else(|e| panic!("template: {e}"));
    ops::patch_widget(p, id, &patch).unwrap_or_else(|e| panic!("template patch for {kind}: {e}"));
    id
}

fn sym(t: &str) -> String {
    crate::palette::tokens_to_symbols(t)
}

fn style(p: &mut Project, name: &str, props: Value) {
    let id = ops::add_style(p, name).unwrap();
    let s = p.styles.iter_mut().find(|s| s.id == id).unwrap();
    for (k, v) in props.as_object().unwrap() {
        s.props.insert(k.clone(), v.clone());
    }
}

/// A multi-screen dark thermostat UI that showcases layouts, styles, bindings, events
/// and animations.  Used as the default new project and in tests.
pub fn thermostat() -> Project {
    let mut p = Project::new("Thermostat", 480, 320);
    p.display.device = "Generic 480 × 320".into();
    p.theme.dark = true;
    p.theme.primary = "#F2A33A".into();
    p.theme.secondary = "#4FC3F7".into();

    ops::add_variable(&mut p, "target_temp", "int", json!(21)).unwrap();
    ops::add_variable(&mut p, "status", "string", json!("Heating")).unwrap();

    style(&mut p, "card", json!({
        "bg_color": "#20242B", "bg_opa": 255, "radius": 14, "border_width": 1, "border_color": "#2E343E",
        "pad_top": 12, "pad_bottom": 12, "pad_left": 14, "pad_right": 14
    }));
    style(&mut p, "pill", json!({
        "bg_color": "#2A2F38", "radius": 32767, "border_width": 0, "text_color": "#D5DAE1"
    }));
    style(&mut p, "muted", json!({"text_color": "#8A93A1"}));

    let home = ops::add_screen(&mut p, Some("home")).unwrap();
    ops::patch_widget(&mut p, home, &json!({"style": {"bg_color": "#14171C"}})).unwrap();
    let settings = ops::add_screen(&mut p, Some("settings")).unwrap();
    ops::patch_widget(&mut p, settings, &json!({"style": {"bg_color": "#14171C"}})).unwrap();

    // ---------------- home -----------------
    let bar = add(&mut p, home, "container", json!({
        "name": "top_bar", "w": "100%", "h": 44,
        "layout": {"kind": "flex", "flow": "row", "main": "space_between", "cross": "center"},
        "flags": {"scrollable": false},
        "style": {"bg_opa": 0, "border_width": 0, "pad_left": 18, "pad_right": 18, "pad_top": 0, "pad_bottom": 0}
    }));
    add(&mut p, bar, "label", json!({"name": "room_label", "text": "Living room", "style": {"text_font": "montserrat_18", "text_color": "#E8EBEF"}}));
    add(&mut p, bar, "label", json!({"name": "status_icons", "text": sym("{wifi}  {bluetooth}  {battery_3}"), "style": {"text_color": "#8A93A1"}}));

    let arc = add(&mut p, home, "arc", json!({
        "name": "temp_arc", "w": 210, "h": 210, "align": "center", "y": 6,
        "props": {"value": 21, "min": 10, "max": 30, "bg_start": 135, "bg_end": 45},
        "style": {
            "main": {"arc_width": 14, "arc_color": "#262B33", "arc_rounded": true},
            "indicator": {"arc_width": 14, "arc_color": "#F2A33A", "arc_rounded": true},
            "knob": {"bg_color": "#FFFFFF", "pad_top": 2, "pad_bottom": 2, "pad_left": 2, "pad_right": 2}
        }
    }));
    p.find_mut(arc).unwrap().bindings.push(Binding { prop: "value".into(), variable: "target_temp".into(), format: String::new(), value: 0 });

    let big = add(&mut p, home, "label", json!({
        "name": "temp_label", "text": "21", "align": "center", "y": -6,
        "style": {"text_font": "montserrat_48", "text_color": "#FFFFFF"}
    }));
    p.find_mut(big).unwrap().bindings.push(Binding { prop: "text".into(), variable: "target_temp".into(), format: "%d°".into(), value: 0 });
    let st = add(&mut p, home, "label", json!({
        "name": "status_label", "text": "Heating", "align": "center", "y": 40,
        "style": {"text_color": "#F2A33A", "text_font": "montserrat_14"}
    }));
    p.find_mut(st).unwrap().bindings.push(Binding { prop: "text".into(), variable: "status".into(), format: String::new(), value: 0 });

    let minus = add(&mut p, home, "button", json!({
        "name": "btn_minus", "w": 56, "h": 56, "align": "left_mid", "x": 40, "y": 8,
        "style": {"radius": 32767, "bg_color": "#2A2F38", "shadow_width": 0}
    }));
    add(&mut p, minus, "label", json!({"name": "minus_label", "text": sym("{minus}"), "align": "center"}));
    ops::add_event(&mut p, minus, "clicked", "increment_variable", json!({"variable": "target_temp", "delta": -1})).unwrap();
    let plus = add(&mut p, home, "button", json!({
        "name": "btn_plus", "w": 56, "h": 56, "align": "right_mid", "x": -40, "y": 8,
        "style": {"radius": 32767, "bg_color": "#2A2F38", "shadow_width": 0}
    }));
    add(&mut p, plus, "label", json!({"name": "plus_label", "text": sym("{plus}"), "align": "center"}));
    ops::add_event(&mut p, plus, "clicked", "increment_variable", json!({"variable": "target_temp", "delta": 1})).unwrap();

    let foot = add(&mut p, home, "container", json!({
        "name": "footer", "w": "100%", "h": 56, "align": "bottom_mid",
        "layout": {"kind": "flex", "flow": "row", "main": "space_evenly", "cross": "center"},
        "flags": {"scrollable": false},
        "style": {"bg_opa": 0, "border_width": 0}
    }));
    ops::patch_widget(&mut p, foot, &json!({"style": {"pad_top": 0, "pad_bottom": 6}})).ok();
    for (name, text, act) in [("btn_mode", "Mode", false), ("btn_schedule", "Schedule", false), ("btn_settings", "Settings", true)] {
        let b = add(&mut p, foot, "button", json!({"name": name, "w": 120, "h": 38, "style": {"main": {"radius": 19, "bg_color": "#2A2F38", "shadow_width": 0}, "main:pressed": {"bg_color": "#F2A33A"}}}));
        add(&mut p, b, "label", json!({"name": format!("{name}_label"), "text": text, "align": "center", "style": {"text_color": "#D5DAE1"}}));
        if act {
            ops::add_event(&mut p, b, "clicked", "change_screen", json!({"screen": "settings", "anim": "move_left", "time": 300})).unwrap();
        }
    }

    // ---------------- settings -----------------
    let title = add(&mut p, settings, "label", json!({"name": "settings_title", "text": "Settings", "x": 20, "y": 14, "style": {"text_font": "montserrat_24", "text_color": "#FFFFFF"}}));
    let _ = title;
    let list = add(&mut p, settings, "container", json!({
        "name": "settings_list", "x": 20, "y": 56, "w": 440, "h": 190,
        "layout": {"kind": "flex", "flow": "column", "main": "start", "cross": "start"},
        "style": {"bg_opa": 0, "border_width": 0, "pad_row": 8, "pad_left": 0, "pad_right": 0, "pad_top": 0}
    }));
    let row1 = add(&mut p, list, "container", json!({
        "name": "row_eco", "w": "100%", "h": 48,
        "layout": {"kind": "flex", "flow": "row", "main": "space_between", "cross": "center"},
        "flags": {"scrollable": false}
    }));
    p.find_mut(row1).unwrap().style_refs.push(StyleRef { style: "card".into(), selector: "main".into() });
    add(&mut p, row1, "label", json!({"name": "eco_label", "text": "Eco mode"}));
    add(&mut p, row1, "switch", json!({"name": "eco_switch", "w": 48, "h": 26, "states": ["checked"]}));
    let row2 = add(&mut p, list, "container", json!({
        "name": "row_fan", "w": "100%", "h": 48,
        "layout": {"kind": "flex", "flow": "row", "main": "space_between", "cross": "center"},
        "flags": {"scrollable": false}
    }));
    p.find_mut(row2).unwrap().style_refs.push(StyleRef { style: "card".into(), selector: "main".into() });
    add(&mut p, row2, "label", json!({"name": "fan_label", "text": "Fan speed"}));
    add(&mut p, row2, "dropdown", json!({"name": "fan_dropdown", "w": 130, "props": {"options": "Auto\nLow\nMedium\nHigh", "selected": 0}}));
    let row3 = add(&mut p, list, "container", json!({
        "name": "row_brightness", "w": "100%", "h": 48,
        "layout": {"kind": "flex", "flow": "row", "main": "space_between", "cross": "center"},
        "flags": {"scrollable": false}
    }));
    p.find_mut(row3).unwrap().style_refs.push(StyleRef { style: "card".into(), selector: "main".into() });
    add(&mut p, row3, "label", json!({"name": "brightness_label", "text": "Brightness"}));
    add(&mut p, row3, "slider", json!({"name": "brightness_slider", "w": 200, "h": 8, "props": {"value": 70}}));

    let back = add(&mut p, settings, "button", json!({"name": "btn_back", "w": 110, "h": 40, "align": "bottom_left", "x": 20, "y": -18, "style": {"radius": 20, "bg_color": "#2A2F38", "shadow_width": 0}}));
    add(&mut p, back, "label", json!({"name": "back_label", "text": sym("{left}  Back"), "align": "center", "style": {"text_color": "#D5DAE1"}}));
    ops::add_event(&mut p, back, "clicked", "change_screen", json!({"screen": "home", "anim": "move_right", "time": 300})).unwrap();

    // pulse animation on the status label
    let anim = ops::add_animation(&mut p, "pulse_status").unwrap();
    let a = p.animations.iter_mut().find(|a| a.id == anim).unwrap();
    a.steps.push(AnimStep { target: "status_label".into(), prop: "opacity".into(), from: 255, to: 90, duration: 900, delay: 0, easing: "ease_in_out".into(), repeat: -1, playback: 900 });
    a.on_screen_load = "home".into();

    p.repair_ids();
    p
}

/// A five screen 3D printer touch UI (800 × 480), the "wow" example.
pub fn printer() -> Project {
    crate::template_printer::printer()
}

/// A tiny starter used when the user wants to begin from scratch with a hello world.
pub fn hello(name: &str, width: u32, height: u32) -> Project {
    let mut p = blank(name, width, height);
    let home = p.screens[0].id;
    add(&mut p, home, "label", json!({"name": "title", "text": "Hello, LV Studio", "align": "center", "style": {"text_font": "montserrat_24"}}));
    p
}

/// Example projects shipped inside the binary: (title, description, project JSON).
pub const EXAMPLES: &[(&str, &str, &str)] = &[
    ("Forge X1 · 3D printer", "800×480, 5 screens: dashboard, files, temperatures, motion, settings", include_str!("../../../examples/printer.lvstudio")),
    ("Thermostat", "480×320, multi-screen dark UI with bindings and events", include_str!("../../../examples/thermostat.lvstudio")),
    ("Widget gallery", "One of every widget, handy for exploring properties", include_str!("../../../examples/widget-gallery.lvstudio")),
];

/// Parse one of the bundled [`EXAMPLES`].
pub fn example(index: usize) -> Result<Project, String> {
    let (title, _, json) = EXAMPLES.get(index).ok_or("no such example")?;
    Project::from_json(json).map_err(|e| format!("example {title}: {e}"))
}
