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
///
/// It only uses LVGL's built-in fonts and widgets every export language has, so it builds anywhere.
pub fn thermostat() -> Project {
    const BG: &str = "#0A0C11";
    const CARD: &str = "#141821";
    const LINE: &str = "#232A38";
    const TRACK: &str = "#1D2330";
    const TEXT: &str = "#F5F7FB";
    const MUTED: &str = "#7A8497";
    const ACCENT: &str = "#FF8A3D";
    const HOT: &str = "#FF5A5F";
    const COOL: &str = "#4FC3F7";

    let mut p = Project::new("Thermostat", 480, 320);
    p.display.device = "Generic 480 × 320".into();
    p.theme.dark = true;
    p.theme.primary = ACCENT.into();
    p.theme.secondary = COOL.into();

    ops::add_variable(&mut p, "target_temp", "int", json!(21)).unwrap();
    ops::add_variable(&mut p, "status", "string", json!("Heating")).unwrap();

    style(&mut p, "card", json!({
        "bg_color": CARD, "bg_opa": 255, "radius": 18, "border_width": 1, "border_color": LINE,
        "pad_top": 0, "pad_bottom": 0, "pad_left": 0, "pad_right": 0
    }));
    style(&mut p, "key", json!({
        "bg_color": CARD, "radius": 32767, "border_width": 1, "border_color": LINE, "shadow_width": 0
    }));
    style(&mut p, "caption", json!({"text_color": MUTED, "text_font": "montserrat_12", "text_letter_space": 1}));
    style(&mut p, "badge", json!({
        "bg_color": ACCENT, "bg_opa": 38, "radius": 10, "text_color": ACCENT, "text_align": "center", "pad_top": 8
    }));

    let home = ops::add_screen(&mut p, Some("home")).unwrap();
    ops::patch_widget(&mut p, home, &json!({"style": {"bg_color": BG}})).unwrap();
    let settings = ops::add_screen(&mut p, Some("settings")).unwrap();
    ops::patch_widget(&mut p, settings, &json!({"style": {"bg_color": BG}})).unwrap();

    // ---------------- home -----------------
    let bar = add(&mut p, home, "container", json!({
        "name": "top_bar", "w": "100%", "h": 52,
        "layout": {"kind": "flex", "flow": "row", "main": "start", "cross": "center"},
        "flags": {"scrollable": false},
        "style": {"bg_opa": 0, "border_width": 0, "pad_left": 20, "pad_right": 16, "pad_top": 0, "pad_bottom": 0, "pad_column": 16}
    }));
    add(&mut p, bar, "label", json!({"name": "room_label", "text": "Living room", "cell": {"grow": 1}, "style": {"text_font": "montserrat_20", "text_color": TEXT}}));
    add(&mut p, bar, "label", json!({"name": "status_icons", "text": sym("{wifi}   14:32"), "style": {"text_color": MUTED}}));
    let gear = add(&mut p, bar, "button", json!({"name": "btn_settings", "w": 36, "h": 36}));
    use_style(&mut p, gear, "key");
    add(&mut p, gear, "label", json!({"name": "btn_settings_label", "text": sym("{settings}"), "align": "center", "style": {"text_color": TEXT}}));
    ops::add_event(&mut p, gear, "clicked", "change_screen", json!({"screen": "settings", "anim": "move_left", "time": 300})).unwrap();

    // the dial: a soft glow, the arc on top of it, and the reading in the middle
    add(&mut p, home, "container", json!({
        "name": "dial_glow", "w": 160, "h": 160, "x": 56, "y": 96,
        "flags": {"scrollable": false, "clickable": false},
        "style": {"bg_color": "#161519", "radius": 32767, "border_width": 0, "shadow_width": 56, "shadow_spread": 4, "shadow_color": "#7A3B1C", "shadow_opa": 255}
    }));
    let arc = add(&mut p, home, "arc", json!({
        "name": "temp_arc", "w": 236, "h": 236, "x": 18, "y": 58,
        "props": {"value": 21, "min": 10, "max": 30, "bg_start": 135, "bg_end": 45},
        "style": {
            "main": {"arc_width": 14, "arc_color": TRACK, "arc_rounded": true},
            "indicator": {"arc_width": 14, "arc_color": ACCENT, "arc_rounded": true},
            "knob": {"bg_color": "#FFFFFF", "border_width": 3, "border_color": ACCENT, "pad_top": 3, "pad_bottom": 3, "pad_left": 3, "pad_right": 3,
                     "shadow_width": 16, "shadow_color": ACCENT, "shadow_opa": 150}
        }
    }));
    p.find_mut(arc).unwrap().bindings.push(Binding { prop: "value".into(), variable: "target_temp".into(), format: String::new(), value: 0 });

    // the dial's centre is 104 px left of and 16 px below the screen's
    let caption = add(&mut p, home, "label", json!({"name": "target_caption", "text": "SET TO", "align": "center", "x": -104, "y": -24}));
    use_style(&mut p, caption, "caption");
    let big = add(&mut p, home, "label", json!({
        "name": "temp_label", "text": "21", "align": "center", "x": -104, "y": 12,
        "style": {"text_font": "montserrat_48", "text_color": TEXT}
    }));
    p.find_mut(big).unwrap().bindings.push(Binding { prop: "text".into(), variable: "target_temp".into(), format: "%d°".into(), value: 0 });
    let st = add(&mut p, home, "label", json!({
        "name": "status_label", "text": "Heating", "align": "center", "x": -104, "y": 50,
        "style": {"text_color": ACCENT, "text_font": "montserrat_14"}
    }));
    p.find_mut(st).unwrap().bindings.push(Binding { prop: "text".into(), variable: "status".into(), format: String::new(), value: 0 });

    let minus = add(&mut p, home, "button", json!({"name": "btn_minus", "w": 46, "h": 46, "x": 83, "y": 260}));
    use_style(&mut p, minus, "key");
    add(&mut p, minus, "label", json!({"name": "minus_label", "text": sym("{minus}"), "align": "center", "style": {"text_color": TEXT}}));
    ops::add_event(&mut p, minus, "clicked", "increment_variable", json!({"variable": "target_temp", "delta": -1})).unwrap();
    let plus = add(&mut p, home, "button", json!({
        "name": "btn_plus", "w": 46, "h": 46, "x": 143, "y": 260,
        "style": {"radius": 32767, "bg_color": ACCENT, "bg_grad_color": HOT, "bg_grad_dir": "ver",
                  "shadow_width": 18, "shadow_color": ACCENT, "shadow_opa": 100, "shadow_offset_y": 4}
    }));
    add(&mut p, plus, "label", json!({"name": "plus_label", "text": sym("{plus}"), "align": "center", "style": {"text_color": "#FFFFFF"}}));
    ops::add_event(&mut p, plus, "clicked", "increment_variable", json!({"variable": "target_temp", "delta": 1})).unwrap();

    // readings
    let climate = add(&mut p, home, "container", json!({"name": "climate_card", "w": 196, "h": 92, "x": 268, "y": 60, "flags": {"scrollable": false}}));
    use_style(&mut p, climate, "card");
    for (name, text, x, caption) in [("indoor", "19.5°", 16, "INSIDE"), ("humidity", "46%", 106, "HUMIDITY")] {
        let c = add(&mut p, climate, "label", json!({"name": format!("{name}_caption"), "text": caption, "x": x, "y": 14}));
        use_style(&mut p, c, "caption");
        add(&mut p, climate, "label", json!({"name": format!("{name}_value"), "text": text, "x": x, "y": 34, "style": {"text_font": "montserrat_26", "text_color": TEXT}}));
    }
    add(&mut p, climate, "bar", json!({
        "name": "humidity_bar", "w": 162, "h": 4, "x": 16, "y": 72, "props": {"value": 46},
        "style": {"main": {"bg_color": TRACK, "bg_opa": 255}, "indicator": {"bg_color": COOL}}
    }));
    let outside = add(&mut p, home, "container", json!({"name": "outside_card", "w": 196, "h": 66, "x": 268, "y": 160, "flags": {"scrollable": false}}));
    use_style(&mut p, outside, "card");
    let c = add(&mut p, outside, "label", json!({"name": "outside_caption", "text": "OUTSIDE", "x": 16, "y": 12}));
    use_style(&mut p, c, "caption");
    add(&mut p, outside, "label", json!({"name": "outside_value", "text": "8°", "x": 16, "y": 31, "style": {"text_font": "montserrat_22", "text_color": TEXT}}));
    add(&mut p, outside, "label", json!({"name": "outside_sky", "text": "Light rain", "align": "bottom_right", "x": -16, "y": -12, "style": {"text_color": COOL}}));

    // one tap presets
    let foot = add(&mut p, home, "container", json!({
        "name": "footer", "w": 196, "h": 72, "x": 268, "y": 234,
        "layout": {"kind": "flex", "flow": "row", "main": "space_between", "cross": "center"},
        "flags": {"scrollable": false},
        "style": {"bg_opa": 0, "border_width": 0, "radius": 0, "pad_top": 0, "pad_bottom": 0, "pad_left": 0, "pad_right": 0}
    }));
    for (name, temp, text) in [("btn_comfort", 22, "Home"), ("btn_eco", 18, "Eco"), ("btn_away", 15, "Away")] {
        let b = add(&mut p, foot, "button", json!({"name": name, "w": 60, "h": 72, "style": {"main:pressed": {"bg_color": ACCENT}}}));
        use_style(&mut p, b, "key");
        p.find_mut(b).unwrap().styles.entry("main".into()).or_default().insert("radius".into(), json!(18));
        add(&mut p, b, "label", json!({"name": format!("{name}_value"), "text": format!("{temp}°"), "align": "center", "y": -10, "style": {"text_font": "montserrat_20", "text_color": TEXT}}));
        add(&mut p, b, "label", json!({"name": format!("{name}_label"), "text": text, "align": "center", "y": 17, "style": {"text_font": "montserrat_12", "text_color": MUTED}}));
        ops::add_event(&mut p, b, "clicked", "set_variable", json!({"variable": "target_temp", "value": temp.to_string()})).unwrap();
    }

    // ---------------- settings -----------------
    let back = add(&mut p, settings, "button", json!({"name": "btn_back", "w": 36, "h": 36, "x": 16, "y": 8}));
    use_style(&mut p, back, "key");
    add(&mut p, back, "label", json!({"name": "back_label", "text": sym("{left}"), "align": "center", "style": {"text_color": TEXT}}));
    ops::add_event(&mut p, back, "clicked", "change_screen", json!({"screen": "home", "anim": "move_right", "time": 300})).unwrap();
    add(&mut p, settings, "label", json!({"name": "settings_title", "text": "Settings", "x": 66, "y": 15, "style": {"text_font": "montserrat_20", "text_color": TEXT}}));

    let list = add(&mut p, settings, "container", json!({
        "name": "settings_list", "x": 16, "y": 56, "w": 448, "h": 252,
        "layout": {"kind": "flex", "flow": "column", "main": "start", "cross": "start"},
        "flags": {"scrollable": false},
        "style": {"bg_opa": 0, "border_width": 0, "radius": 0, "pad_row": 8, "pad_left": 0, "pad_right": 0, "pad_top": 0, "pad_bottom": 0}
    }));
    // each row: an icon badge, what it sets, and the control
    let row = |p: &mut Project, name: &str, icon: &str, text: &str| {
        let row = add(p, list, "container", json!({
            "name": format!("row_{name}"), "w": "100%", "h": 57,
            "layout": {"kind": "flex", "flow": "row", "main": "start", "cross": "center"},
            "flags": {"scrollable": false},
            "style": {"pad_left": 14, "pad_right": 18, "pad_column": 14}
        }));
        use_style(p, row, "card");
        let badge = add(p, row, "label", json!({"name": format!("{name}_icon"), "text": sym(icon), "w": 32, "h": 32}));
        use_style(p, badge, "badge");
        add(p, row, "label", json!({"name": format!("{name}_label"), "text": text, "cell": {"grow": 1}, "style": {"text_color": TEXT, "text_font": "montserrat_16"}}));
        row
    };
    let eco = row(&mut p, "eco", "{charge}", "Eco mode");
    add(&mut p, eco, "switch", json!({"name": "eco_switch", "w": 52, "h": 28, "states": ["checked"], "style": {"main": {"bg_color": TRACK}}}));
    let fan = row(&mut p, "fan", "{loop}", "Fan speed");
    add(&mut p, fan, "dropdown", json!({
        "name": "fan_dropdown", "w": 130, "props": {"options": "Auto\nLow\nMedium\nHigh", "selected": 0},
        "style": {"main": {"bg_color": TRACK, "border_color": LINE, "radius": 12, "text_color": TEXT, "pad_top": 8, "pad_bottom": 8}}
    }));
    let light = row(&mut p, "brightness", "{eye_open}", "Brightness");
    add(&mut p, light, "slider", json!({
        "name": "brightness_slider", "w": 180, "h": 6, "props": {"value": 70},
        "style": {"main": {"bg_color": TRACK, "bg_opa": 255}, "knob": {"bg_color": "#FFFFFF"}}
    }));
    let alerts = row(&mut p, "alerts", "{bell}", "Open window alerts");
    add(&mut p, alerts, "switch", json!({"name": "alerts_switch", "w": 52, "h": 28, "style": {"main": {"bg_color": TRACK}}}));

    // the status breathes while the heating is on
    let anim = ops::add_animation(&mut p, "pulse_status").unwrap();
    let a = p.animations.iter_mut().find(|a| a.id == anim).unwrap();
    a.steps.push(AnimStep { target: "status_label".into(), prop: "opacity".into(), from: 255, to: 110, duration: 900, delay: 0, easing: "ease_in_out".into(), repeat: -1, playback: 900 });
    a.on_screen_load = "home".into();

    p.repair_ids();
    p
}

fn use_style(p: &mut Project, id: Id, name: &str) {
    p.find_mut(id).unwrap().style_refs.push(StyleRef { style: name.into(), selector: "main".into() });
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
