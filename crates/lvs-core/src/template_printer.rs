//! "Forge X1": a five screen 3D printer touch UI (800 × 480). Used as the showcase example.

use serde_json::{json, Value};

use crate::model::*;
use crate::ops;

// palette ---------------------------------------------------------------------------------------
const BG: &str = "#0C0F14";
const BAR: &str = "#11151B";
const CARD: &str = "#171B22";
const RAISED: &str = "#1F242D";
const BORDER: &str = "#262C37";
const TEXT: &str = "#E8EBF0";
const MUTED: &str = "#8791A1";
const HOT: &str = "#FF7A2F";
const BED: &str = "#3FB8FF";
const OK: &str = "#35D49A";
const DANGER: &str = "#FF5A5F";

fn add(p: &mut Project, parent: Id, kind: &str, patch: Value) -> Id {
    let id = ops::add_widget(p, parent, kind, None).unwrap_or_else(|e| panic!("printer template: {e}"));
    ops::patch_widget(p, id, &patch).unwrap_or_else(|e| panic!("printer template patch for {kind}: {e}"));
    id
}

fn sym(t: &str) -> String {
    crate::palette::tokens_to_symbols(t)
}

fn shared_style(p: &mut Project, name: &str, props: Value) {
    let id = ops::add_style(p, name).unwrap();
    let s = p.styles.iter_mut().find(|s| s.id == id).unwrap();
    for (k, v) in props.as_object().unwrap() {
        s.props.insert(k.clone(), v.clone());
    }
}

fn use_style(p: &mut Project, id: Id, style: &str) {
    p.find_mut(id).unwrap().style_refs.push(StyleRef { style: style.into(), selector: "main".into() });
}

/// A transparent, non-scrolling container used purely for layout.
fn frame(p: &mut Project, parent: Id, name: &str, patch: Value) -> Id {
    let id = add(p, parent, "container", json!({"name": name}));
    ops::make_transparent(p, id).unwrap();
    ops::patch_widget(p, id, &patch).unwrap_or_else(|e| panic!("printer frame {name}: {e}"));
    // a single flex line is placed by the *track* alignment, so centre it as well
    let w = p.find_mut(id).unwrap();
    if w.layout.kind == "flex" && w.layout.cross == "center" {
        w.layout.track = "center".into();
    }
    id
}

fn card(p: &mut Project, parent: Id, name: &str, x: i32, y: i32, w: i32, h: i32) -> Id {
    let id = add(p, parent, "container", json!({"name": name, "x": x, "y": y, "w": w, "h": h, "flags": {"scrollable": false}}));
    use_style(p, id, "card");
    id
}

fn label(p: &mut Project, parent: Id, name: &str, text: &str, patch: Value) -> Id {
    let id = add(p, parent, "label", json!({"name": name, "text": text}));
    ops::patch_widget(p, id, &patch).unwrap_or_else(|e| panic!("printer label {name}: {e}"));
    id
}

fn caption(p: &mut Project, parent: Id, name: &str, text: &str, x: i32, y: i32) -> Id {
    let id = label(p, parent, name, text, json!({"x": x, "y": y}));
    use_style(p, id, "caption");
    id
}

fn bind_text(p: &mut Project, id: Id, var: &str, format: &str) {
    p.find_mut(id).unwrap().bindings.push(Binding { prop: "text".into(), variable: var.into(), format: format.into(), value: 0 });
}

fn bind_value(p: &mut Project, id: Id, var: &str) {
    p.find_mut(id).unwrap().bindings.push(Binding { prop: "value".into(), variable: var.into(), format: String::new(), value: 0 });
}

fn go(p: &mut Project, id: Id, screen: &str) {
    ops::add_event(p, id, "clicked", "change_screen", json!({"screen": screen, "anim": "fade_in", "time": 200})).unwrap();
}

/// A button with a centred label. `style` picks one of the shared button styles.
fn button(p: &mut Project, parent: Id, name: &str, text: &str, style: &str, patch: Value) -> Id {
    let b = add(p, parent, "button", json!({"name": name}));
    ops::patch_widget(p, b, &patch).unwrap_or_else(|e| panic!("printer button {name}: {e}"));
    use_style(p, b, style);
    label(p, b, &format!("{name}_label"), text, json!({"align": "center"}));
    b
}

/// A slider that is only a progress / level bar bound to a variable (not touchable).
fn meter(p: &mut Project, parent: Id, name: &str, var: &str, min: i32, max: i32, color: &str, patch: Value) -> Id {
    let id = add(
        p,
        parent,
        "slider",
        json!({
            "name": name, "props": {"min": min, "max": max, "value": min}, "flags": {"clickable": false},
            "style": {
                "main": {"bg_color": BORDER, "bg_opa": 255, "radius": 32767},
                "indicator": {"bg_color": color, "radius": 32767},
                "knob": {"bg_opa": 0, "pad_top": 0, "pad_bottom": 0, "pad_left": 0, "pad_right": 0}
            }
        }),
    );
    ops::patch_widget(p, id, &patch).unwrap();
    bind_value(p, id, var);
    id
}

fn top_bar(p: &mut Project, screen: Id, prefix: &str, title: &str, show_state: bool) {
    let bar = frame(
        p,
        screen,
        &format!("{prefix}_top"),
        json!({
            "w": "100%", "h": 56,
            "layout": {"kind": "flex", "flow": "row", "main": "space_between", "cross": "center"},
            "style": {"bg_color": BAR, "bg_opa": 255, "border_width": 1, "border_side": ["bottom"], "border_color": BORDER, "pad_left": 24, "pad_right": 24}
        }),
    );
    let left = frame(p, bar, &format!("{prefix}_top_left"), json!({"w": "content", "h": "content", "layout": {"kind": "flex", "flow": "row", "main": "start", "cross": "center"}, "style": {"pad_column": 12}}));
    if show_state {
        // the pulsing "printing" dot gets an animation at the end of printer()
        add(p, left, "led", json!({"name": format!("{prefix}_led"), "w": 12, "h": 12, "props": {"led_color": OK, "brightness": 255}}));
    }
    label(p, left, &format!("{prefix}_title"), title, json!({"style": {"text_font": "montserrat_20", "text_color": TEXT}}));

    let right = frame(p, bar, &format!("{prefix}_top_right"), json!({"w": "content", "h": "content", "layout": {"kind": "flex", "flow": "row", "main": "end", "cross": "center"}, "style": {"pad_column": 16}}));
    if show_state {
        let chip = add(p, right, "container", json!({"name": format!("{prefix}_chip"), "w": "content", "h": 28, "flags": {"scrollable": false}, "layout": {"kind": "flex", "flow": "row", "main": "center", "cross": "center", "track": "center"}}));
        use_style(p, chip, "chip");
        let st = label(p, chip, &format!("{prefix}_state"), "Printing", json!({"style": {"text_color": OK, "text_font": "montserrat_12"}}));
        bind_text(p, st, "print_state", "%s");
    }
    label(p, right, &format!("{prefix}_wifi"), &sym("{wifi}"), json!({"style": {"text_color": MUTED}}));
    label(p, right, &format!("{prefix}_clock"), "14:32", json!({"style": {"text_color": MUTED, "text_font": "montserrat_14"}}));
}

/// The bottom navigation bar, built once in the shared layer so that every screen shows it.
fn nav_bar(p: &mut Project) {
    let layer = ops::add_shared_layer(p).unwrap();
    let nav = frame(
        p,
        layer,
        "nav",
        json!({
            "w": "100%", "h": 64, "align": "bottom_mid",
            "layout": {"kind": "flex", "flow": "row", "main": "space_evenly", "cross": "center"},
            "style": {"bg_color": BAR, "bg_opa": 255, "border_width": 1, "border_side": ["top"], "border_color": BORDER}
        }),
    );
    for (screen, icon, text) in [("home", "{home}", "Print"), ("temps", "{tint}", "Heat"), ("move", "{gps}", "Move"), ("files", "{directory}", "Files"), ("settings", "{settings}", "Setup")] {
        // the button is checked on its own screen, which is when it takes the highlighted style
        let b = button(p, nav, &format!("nav_{screen}"), &sym(&format!("{icon}  {text}")), "nav_off", json!({"w": 136, "h": 44, "current_on": screen}));
        p.find_mut(b).unwrap().style_refs.push(StyleRef { style: "nav_on".into(), selector: "main:checked".into() });
        go(p, b, screen);
    }
}

/// A "label ......... control" row used on the settings screen.
fn setting_row(p: &mut Project, parent: Id, name: &str, text: &str, sub: &str) -> Id {
    let row = frame(
        p,
        parent,
        &format!("{name}_row"),
        json!({"w": "100%", "h": 52, "layout": {"kind": "flex", "flow": "row", "main": "space_between", "cross": "center"}}),
    );
    let col = frame(p, row, &format!("{name}_text"), json!({"w": "content", "h": "content", "layout": {"kind": "flex", "flow": "column", "main": "start", "cross": "start"}, "style": {"pad_row": 2}}));
    label(p, col, &format!("{name}_title"), text, json!({"style": {"text_color": TEXT, "text_font": "montserrat_16"}}));
    let c = label(p, col, &format!("{name}_sub"), sub, json!({}));
    use_style(p, c, "caption");
    row
}

fn divider(p: &mut Project, parent: Id, name: &str) {
    add(p, parent, "container", json!({"name": name, "w": "100%", "h": 1, "flags": {"scrollable": false}, "style": {"bg_color": BORDER, "bg_opa": 255, "border_width": 0, "radius": 0}}));
}

pub fn printer() -> Project {
    let mut p = Project::new("Forge X1", 800, 480);
    p.display.device = "ESP32-S3 7\" panel 800 × 480".into();
    p.theme.dark = true;
    p.theme.primary = HOT.into();
    p.theme.secondary = BED.into();

    for (name, kind, value) in [
        ("print_state", "string", json!("Printing")),
        ("nozzle_temp", "int", json!(214)),
        ("nozzle_target", "int", json!(215)),
        ("bed_temp", "int", json!(60)),
        ("bed_target", "int", json!(60)),
        ("progress", "int", json!(42)),
        ("fan", "int", json!(70)),
        ("feed_rate", "int", json!(100)),
        ("brightness", "int", json!(80)),
    ] {
        ops::add_variable(&mut p, name, kind, value).unwrap();
    }

    // shared styles ------------------------------------------------------------------------------
    shared_style(&mut p, "card", json!({"bg_color": CARD, "bg_opa": 255, "radius": 16, "border_width": 1, "border_color": BORDER, "pad_top": 0, "pad_bottom": 0, "pad_left": 0, "pad_right": 0, "shadow_width": 0}));
    shared_style(&mut p, "caption", json!({"text_color": MUTED, "text_font": "montserrat_12", "text_letter_space": 2}));
    shared_style(&mut p, "chip", json!({"bg_color": RAISED, "bg_opa": 255, "radius": 32767, "border_width": 0, "pad_left": 12, "pad_right": 12, "pad_top": 4, "pad_bottom": 4}));
    shared_style(&mut p, "btn", json!({"bg_color": RAISED, "bg_opa": 255, "radius": 12, "border_width": 0, "shadow_width": 0, "text_color": TEXT}));
    shared_style(&mut p, "btn_accent", json!({"bg_color": HOT, "bg_opa": 255, "radius": 12, "border_width": 0, "shadow_width": 0, "text_color": "#14100C"}));
    shared_style(&mut p, "btn_danger", json!({"bg_color": "#2A1A1D", "bg_opa": 255, "radius": 12, "border_width": 1, "border_color": "#4A2429", "shadow_width": 0, "text_color": DANGER}));
    shared_style(&mut p, "btn_round", json!({"bg_color": RAISED, "bg_opa": 255, "radius": 32767, "border_width": 0, "shadow_width": 0, "text_color": TEXT}));
    shared_style(&mut p, "nav_on", json!({"bg_color": RAISED, "bg_opa": 255, "radius": 12, "border_width": 0, "shadow_width": 0, "text_color": HOT}));
    // invisible, but the same colour as nav_on: otherwise the theme's colour shows while a button fades between the two
    shared_style(&mut p, "nav_off", json!({"bg_color": RAISED, "bg_opa": 0, "radius": 12, "border_width": 0, "shadow_width": 0, "text_color": MUTED}));

    let home = ops::add_screen(&mut p, Some("home")).unwrap();
    let temps = ops::add_screen(&mut p, Some("temps")).unwrap();
    let mv = ops::add_screen(&mut p, Some("move")).unwrap();
    let files = ops::add_screen(&mut p, Some("files")).unwrap();
    let settings = ops::add_screen(&mut p, Some("settings")).unwrap();
    for s in [home, temps, mv, files, settings] {
        ops::patch_widget(&mut p, s, &json!({"style": {"bg_color": BG}, "flags": {"scrollable": false}})).unwrap();
    }

    // =========================================================================================
    // home: the running print
    // =========================================================================================
    top_bar(&mut p, home, "home", "Forge X1", true);

    let job = card(&mut p, home, "job_card", 24, 72, 464, 328);
    label(&mut p, job, "job_title", "benchy_0.2mm_PLA.gcode", json!({"x": 20, "y": 16, "w": 424, "long_mode": "dots", "style": {"text_font": "montserrat_20", "text_color": TEXT}}));
    caption(&mut p, job, "job_meta", "LAYER 142 / 310   •   PLA   •   0.4 MM", 20, 48);

    let ring = frame(&mut p, job, "ring", json!({"x": 20, "y": 84, "w": 168, "h": 168}));
    let arc = add(
        &mut p,
        ring,
        "arc",
        json!({
            "name": "progress_arc", "w": 168, "h": 168, "align": "center",
            "props": {"value": 42, "min": 0, "max": 100, "bg_start": 0, "bg_end": 360, "rotation": 270},
            "flags": {"clickable": false},
            "style": {
                "main": {"arc_width": 12, "arc_color": BORDER, "arc_rounded": true},
                "indicator": {"arc_width": 12, "arc_color": OK, "arc_rounded": true},
                "knob": {"bg_opa": 0, "pad_top": 0, "pad_bottom": 0, "pad_left": 0, "pad_right": 0}
            }
        }),
    );
    bind_value(&mut p, arc, "progress");
    let pct = label(&mut p, ring, "progress_pct", "42%", json!({"align": "center", "y": -8, "style": {"text_font": "montserrat_36", "text_color": TEXT}}));
    bind_text(&mut p, pct, "progress", "%d%%");
    let done = label(&mut p, ring, "progress_caption", "COMPLETE", json!({"align": "center", "y": 26}));
    use_style(&mut p, done, "caption");

    let stats = frame(&mut p, job, "job_stats", json!({"x": 216, "y": 84, "w": 228, "h": 160, "layout": {"kind": "flex", "flow": "column", "main": "space_between", "cross": "start"}}));
    for (key, cap, val) in [("eta", "TIME LEFT", "1 h 24 min"), ("elapsed", "ELAPSED", "0 h 58 min"), ("filament", "FILAMENT USED", "12.4 m  •  37 g")] {
        let col = frame(&mut p, stats, &format!("stat_{key}"), json!({"w": "100%", "h": "content", "layout": {"kind": "flex", "flow": "column", "main": "start", "cross": "start"}, "style": {"pad_row": 4}}));
        let c = label(&mut p, col, &format!("stat_{key}_caption"), cap, json!({}));
        use_style(&mut p, c, "caption");
        label(&mut p, col, &format!("stat_{key}_value"), val, json!({"style": {"text_font": "montserrat_20", "text_color": TEXT}}));
    }

    let actions = frame(&mut p, job, "job_actions", json!({"x": 20, "y": 264, "w": 424, "h": 48, "layout": {"kind": "flex", "flow": "row", "main": "start", "cross": "center"}, "style": {"pad_column": 12}}));
    let pause = button(&mut p, actions, "btn_pause", &sym("{pause}  Pause"), "btn", json!({"w": 206, "h": 48}));
    let resume = button(&mut p, actions, "btn_resume", &sym("{play}  Resume"), "btn_accent", json!({"w": 206, "h": 48, "flags": {"hidden": true}}));
    let stop = button(&mut p, actions, "btn_stop", &sym("{stop}  Stop"), "btn_danger", json!({"w": 206, "h": 48}));
    ops::add_event(&mut p, pause, "clicked", "set_variable", json!({"variable": "print_state", "value": "Paused"})).unwrap();
    ops::add_event(&mut p, pause, "clicked", "hide", json!({"target": "btn_pause"})).unwrap();
    ops::add_event(&mut p, pause, "clicked", "show", json!({"target": "btn_resume"})).unwrap();
    ops::add_event(&mut p, resume, "clicked", "set_variable", json!({"variable": "print_state", "value": "Printing"})).unwrap();
    ops::add_event(&mut p, resume, "clicked", "hide", json!({"target": "btn_resume"})).unwrap();
    ops::add_event(&mut p, resume, "clicked", "show", json!({"target": "btn_pause"})).unwrap();
    ops::add_event(&mut p, stop, "clicked", "set_variable", json!({"variable": "print_state", "value": "Idle"})).unwrap();
    ops::add_event(&mut p, stop, "clicked", "change_screen", json!({"screen": "files", "anim": "fade_in", "time": 200})).unwrap();

    for (key, title, color, temp_var, target_var, max, y, to) in [
        ("noz", "NOZZLE", HOT, "nozzle_temp", "nozzle_target", 300, 72, "temps"),
        ("bed", "HEATED BED", BED, "bed_temp", "bed_target", 120, 246, "temps"),
    ] {
        let c = card(&mut p, home, &format!("{key}_card"), 504, y, 272, 154);
        go(&mut p, c, to);
        let cap = caption(&mut p, c, &format!("{key}_caption"), title, 18, 16);
        let _ = cap;
        add(&mut p, c, "led", json!({"name": format!("{key}_led"), "x": 240, "y": 18, "w": 10, "h": 10, "props": {"led_color": color, "brightness": 255}, "flags": {"clickable": false}}));
        let row = frame(&mut p, c, &format!("{key}_row"), json!({"x": 18, "y": 40, "w": 240, "h": 52, "layout": {"kind": "flex", "flow": "row", "main": "start", "cross": "end"}, "style": {"pad_column": 8}}));
        let big = label(&mut p, row, &format!("{key}_temp"), "0°", json!({"style": {"text_font": "montserrat_40", "text_color": TEXT}}));
        bind_text(&mut p, big, temp_var, "%d°");
        let tgt = label(&mut p, row, &format!("{key}_target"), "/ 0°C", json!({"style": {"text_font": "montserrat_16", "text_color": MUTED, "pad_bottom": 6}}));
        bind_text(&mut p, tgt, target_var, "/ %d°C");
        meter(&mut p, c, &format!("{key}_meter"), temp_var, 0, max, color, json!({"x": 18, "y": 112, "w": 236, "h": 6}));
    }


    // =========================================================================================
    // temps: heater dials + history
    // =========================================================================================
    top_bar(&mut p, temps, "temps", "Temperature", false);
    for (key, title, color, temp_var, target_var, max, x, presets) in [
        ("noz", "NOZZLE", HOT, "nozzle_temp", "nozzle_target", 300, 24, [("PLA", 215), ("PETG", 240), ("Off", 0)]),
        ("bed", "HEATED BED", BED, "bed_temp", "bed_target", 120, 284, [("PLA", 60), ("PETG", 80), ("Off", 0)]),
    ] {
        let c = card(&mut p, temps, &format!("dial_{key}_card"), x, 72, 244, 328);
        caption(&mut p, c, &format!("dial_{key}_caption"), title, 18, 16);
        let dial = frame(&mut p, c, &format!("dial_{key}"), json!({"x": 32, "y": 38, "w": 180, "h": 180}));
        let a = add(
            &mut p,
            dial,
            "arc",
            json!({
                "name": format!("dial_{key}_arc"), "w": 180, "h": 180, "align": "center",
                "props": {"value": 0, "min": 0, "max": max, "bg_start": 135, "bg_end": 45},
                "style": {
                    "main": {"arc_width": 14, "arc_color": BORDER, "arc_rounded": true},
                    "indicator": {"arc_width": 14, "arc_color": color, "arc_rounded": true},
                    "knob": {"bg_color": TEXT, "pad_top": 2, "pad_bottom": 2, "pad_left": 2, "pad_right": 2}
                }
            }),
        );
        bind_value(&mut p, a, target_var);
        let big = label(&mut p, dial, &format!("dial_{key}_temp"), "0°", json!({"align": "center", "y": -10, "style": {"text_font": "montserrat_36", "text_color": TEXT}}));
        bind_text(&mut p, big, temp_var, "%d°");
        let t = label(&mut p, dial, &format!("dial_{key}_target"), "target 0°C", json!({"align": "center", "y": 24}));
        use_style(&mut p, t, "caption");
        bind_text(&mut p, t, target_var, "TARGET %d°C");

        let ctrl = frame(&mut p, c, &format!("dial_{key}_ctrl"), json!({"x": 18, "y": 226, "w": 208, "h": 44, "layout": {"kind": "flex", "flow": "row", "main": "space_between", "cross": "center"}}));
        let minus = button(&mut p, ctrl, &format!("dial_{key}_minus"), &sym("{minus}"), "btn_round", json!({"w": 44, "h": 44}));
        let hint = label(&mut p, ctrl, &format!("dial_{key}_step"), "5° STEP", json!({}));
        use_style(&mut p, hint, "caption");
        let plus = button(&mut p, ctrl, &format!("dial_{key}_plus"), &sym("{plus}"), "btn_round", json!({"w": 44, "h": 44}));
        ops::add_event(&mut p, minus, "clicked", "increment_variable", json!({"variable": target_var, "delta": -5})).unwrap();
        ops::add_event(&mut p, plus, "clicked", "increment_variable", json!({"variable": target_var, "delta": 5})).unwrap();

        let chips = frame(&mut p, c, &format!("dial_{key}_presets"), json!({"x": 18, "y": 282, "w": 208, "h": 32, "layout": {"kind": "flex", "flow": "row", "main": "space_between", "cross": "center"}}));
        for (name, value) in presets {
            let b = button(&mut p, chips, &format!("dial_{key}_{}", name.to_lowercase()), name, "btn", json!({"w": 64, "h": 32}));
            ops::add_event(&mut p, b, "clicked", "set_variable", json!({"variable": target_var, "value": value.to_string()})).unwrap();
        }
    }

    let hist = card(&mut p, temps, "history_card", 544, 72, 232, 328);
    caption(&mut p, hist, "history_caption", "LAST 5 MIN", 18, 16);
    let legend = frame(&mut p, hist, "history_legend", json!({"x": 18, "y": 38, "w": 196, "h": 20, "layout": {"kind": "flex", "flow": "row", "main": "start", "cross": "center"}, "style": {"pad_column": 14}}));
    label(&mut p, legend, "legend_nozzle", "Nozzle", json!({"style": {"text_color": HOT, "text_font": "montserrat_12"}}));
    label(&mut p, legend, "legend_bed", "Bed", json!({"style": {"text_color": BED, "text_font": "montserrat_12"}}));
    let nozzle: Vec<i32> = (0..24).map(|i| if i < 10 { 24 + i * 19 } else { 214 + [0, 1, 0, -1, 1, 0, -1, 0, 1, 0, 0, -1, 1, 0][(i - 10) as usize % 14] }).collect();
    let bed: Vec<i32> = (0..24).map(|i| if i < 14 { 22 + i * 3 } else { 60 + [0, 0, 1, 0, 0, -1, 0, 0, 1, 0][(i - 14) as usize % 10] }).collect();
    add(
        &mut p,
        hist,
        "chart",
        json!({
            "name": "history_chart", "x": 8, "y": 66, "w": 216, "h": 248,
            "props": {
                "type": "line", "point_count": 24, "y_min": 0, "y_max": 260, "h_div": 4, "v_div": 0,
                "series": [
                    {"name": "Nozzle", "color": HOT, "values": nozzle},
                    {"name": "Bed", "color": BED, "values": bed}
                ]
            },
            "style": {
                "main": {"bg_opa": 0, "border_width": 0, "line_color": BORDER, "pad_left": 8, "pad_right": 8, "pad_top": 8, "pad_bottom": 8},
                // 0 × 0 points: draw the lines without a dot on every sample
                "indicator": {"width": 0, "height": 0}
            }
        }),
    );

    // =========================================================================================
    // move: jog pad, step size, extruder, fan
    // =========================================================================================
    top_bar(&mut p, mv, "move", "Control", false);
    let xy = card(&mut p, mv, "xy_card", 24, 72, 300, 328);
    caption(&mut p, xy, "xy_caption", "X / Y", 18, 16);
    for (name, icon, x, y, accent) in [
        ("jog_up", "{up}", 112, 44, false),
        ("jog_left", "{left}", 16, 140, false),
        ("jog_home", "{home}", 112, 140, true),
        ("jog_right", "{right}", 208, 140, false),
        ("jog_down", "{down}", 112, 236, false),
    ] {
        button(&mut p, xy, name, &sym(icon), if accent { "btn_accent" } else { "btn" }, json!({"x": x, "y": y, "w": 76, "h": 76}));
    }
    let z = card(&mut p, mv, "z_card", 340, 72, 140, 328);
    caption(&mut p, z, "z_caption", "Z", 18, 16);
    button(&mut p, z, "z_up", &sym("{up}"), "btn", json!({"x": 32, "y": 44, "w": 76, "h": 76}));
    button(&mut p, z, "z_home", &sym("{home}"), "btn_accent", json!({"x": 32, "y": 140, "w": 76, "h": 76}));
    button(&mut p, z, "z_down", &sym("{down}"), "btn", json!({"x": 32, "y": 236, "w": 76, "h": 76}));

    let side = card(&mut p, mv, "tool_card", 496, 72, 280, 328);
    caption(&mut p, side, "step_caption", "STEP (MM)", 18, 16);
    add(
        &mut p,
        side,
        "buttonmatrix",
        json!({
            "name": "step_matrix", "x": 16, "y": 40, "w": 248, "h": 44,
            "props": {"map": "0.1 1 10 50", "one_checked": true, "checked": 1},
            "style": {
                "main": {"bg_opa": 0, "border_width": 0, "pad_top": 0, "pad_bottom": 0, "pad_left": 0, "pad_right": 0, "pad_column": 8},
                "items": {"bg_color": RAISED, "bg_opa": 255, "radius": 10, "border_width": 0, "shadow_width": 0, "text_color": MUTED},
                "items:checked": {"bg_color": HOT, "text_color": "#14100C"}
            }
        }),
    );
    caption(&mut p, side, "extruder_caption", "EXTRUDER", 18, 104);
    let row = frame(&mut p, side, "extruder_row", json!({"x": 16, "y": 128, "w": 248, "h": 44, "layout": {"kind": "flex", "flow": "row", "main": "space_between", "cross": "center"}}));
    button(&mut p, row, "btn_retract", &sym("{up}  Retract"), "btn", json!({"w": 118, "h": 44}));
    button(&mut p, row, "btn_extrude", &sym("{down}  Extrude"), "btn", json!({"w": 118, "h": 44}));

    caption(&mut p, side, "fan_caption", "PART FAN", 18, 192);
    let fan_val = label(&mut p, side, "fan_value", "70%", json!({"x": 214, "y": 190, "style": {"text_color": TEXT, "text_font": "montserrat_14"}}));
    bind_text(&mut p, fan_val, "fan", "%d%%");
    let fan = add(&mut p, side, "slider", json!({"name": "fan_slider", "x": 18, "y": 224, "w": 244, "h": 8, "props": {"min": 0, "max": 100, "value": 70}, "style": {"main": {"bg_color": BORDER, "radius": 32767}, "indicator": {"bg_color": BED, "radius": 32767}, "knob": {"bg_color": TEXT, "pad_top": 5, "pad_bottom": 5, "pad_left": 5, "pad_right": 5}}}));
    bind_value(&mut p, fan, "fan");

    caption(&mut p, side, "feed_caption", "FEED RATE", 18, 252);
    let feed_val = label(&mut p, side, "feed_value", "100%", json!({"x": 206, "y": 250, "style": {"text_color": TEXT, "text_font": "montserrat_14"}}));
    bind_text(&mut p, feed_val, "feed_rate", "%d%%");
    let feed = add(&mut p, side, "slider", json!({"name": "feed_slider", "x": 18, "y": 284, "w": 244, "h": 8, "props": {"min": 50, "max": 200, "value": 100}, "style": {"main": {"bg_color": BORDER, "radius": 32767}, "indicator": {"bg_color": OK, "radius": 32767}, "knob": {"bg_color": TEXT, "pad_top": 5, "pad_bottom": 5, "pad_left": 5, "pad_right": 5}}}));
    bind_value(&mut p, feed, "feed_rate");

    // =========================================================================================
    // files: scrolling list of jobs
    // =========================================================================================
    top_bar(&mut p, files, "files", "Files", false);
    let storage = label(&mut p, files, "files_storage", &sym("{sd_card}  12.4 GB free"), json!({"x": 24, "y": 66, "style": {"text_color": MUTED, "text_font": "montserrat_12"}}));
    let _ = storage;
    let list = add(
        &mut p,
        files,
        "container",
        json!({
            "name": "files_list", "x": 24, "y": 92, "w": 752, "h": 312,
            "layout": {"kind": "flex", "flow": "column", "main": "start", "cross": "start"},
            "style": {"bg_opa": 0, "border_width": 0, "pad_left": 0, "pad_right": 0, "pad_top": 0, "pad_bottom": 8, "pad_row": 10}
        }),
    );
    for (i, (name, meta)) in [
        ("benchy_0.2mm_PLA.gcode", "2 h 22 min   •   37 g   •   PLA"),
        ("calibration_cube.gcode", "0 h 38 min   •   9 g   •   PLA"),
        ("phone_stand_v3.gcode", "3 h 05 min   •   52 g   •   PETG"),
        ("vase_spiral_mode.gcode", "1 h 47 min   •   21 g   •   PLA"),
        ("planetary_gear_set.gcode", "5 h 31 min   •   88 g   •   PETG"),
        ("cable_clip_x10.gcode", "0 h 54 min   •   14 g   •   PLA"),
    ]
    .iter()
    .enumerate()
    {
        let row = add(&mut p, list, "container", json!({"name": format!("file_{i}"), "w": "100%", "h": 68, "flags": {"scrollable": false}, "layout": {"kind": "flex", "flow": "row", "main": "space_between", "cross": "center", "track": "center"}, "style": {"pad_left": 18, "pad_right": 14}}));
        use_style(&mut p, row, "card");
        let left = frame(&mut p, row, &format!("file_{i}_info"), json!({"w": "content", "h": "content", "layout": {"kind": "flex", "flow": "row", "main": "start", "cross": "center"}, "style": {"pad_column": 16}}));
        let icon = frame(&mut p, left, &format!("file_{i}_icon"), json!({"w": 40, "h": 40, "layout": {"kind": "flex", "flow": "row", "main": "center", "cross": "center"}, "style": {"bg_color": RAISED, "bg_opa": 255, "radius": 10}}));
        label(&mut p, icon, &format!("file_{i}_glyph"), &sym("{file}"), json!({"style": {"text_color": HOT, "text_font": "montserrat_20"}}));
        let txt = frame(&mut p, left, &format!("file_{i}_text"), json!({"w": "content", "h": "content", "layout": {"kind": "flex", "flow": "column", "main": "start", "cross": "start"}, "style": {"pad_row": 3}}));
        label(&mut p, txt, &format!("file_{i}_name"), name, json!({"style": {"text_color": TEXT, "text_font": "montserrat_16"}}));
        let m = label(&mut p, txt, &format!("file_{i}_meta"), meta, json!({}));
        use_style(&mut p, m, "caption");
        let go_b = button(&mut p, row, &format!("file_{i}_print"), &sym("{play}  Print"), "btn_accent", json!({"w": 110, "h": 40}));
        ops::add_event(&mut p, go_b, "clicked", "set_variable", json!({"variable": "print_state", "value": "Printing"})).unwrap();
        ops::add_event(&mut p, go_b, "clicked", "change_screen", json!({"screen": "home", "anim": "fade_in", "time": 250})).unwrap();
    }

    // =========================================================================================
    // settings
    // =========================================================================================
    top_bar(&mut p, settings, "settings", "Setup", false);
    let machine = card(&mut p, settings, "machine_card", 24, 72, 368, 328);
    caption(&mut p, machine, "machine_caption", "MACHINE", 20, 16);
    let mcol = frame(&mut p, machine, "machine_rows", json!({"x": 20, "y": 40, "w": 328, "h": 270, "layout": {"kind": "flex", "flow": "column", "main": "start", "cross": "start"}}));
    for (i, (name, title, sub, on)) in [
        ("light", "Chamber light", "Turn the LED strip on", true),
        ("runout", "Filament sensor", "Pause when filament runs out", true),
        ("recovery", "Power loss recovery", "Resume after an outage", false),
        ("leveling", "Auto bed leveling", "Probe the bed before each print", true),
        ("sound", "Key sounds", "Beep on touch", false),
    ]
    .iter()
    .enumerate()
    {
        let row = setting_row(&mut p, mcol, name, title, sub);
        let states: Vec<&str> = if *on { vec!["checked"] } else { vec![] };
        add(&mut p, row, "switch", json!({"name": format!("{name}_switch"), "w": 52, "h": 28, "states": states, "style": {"main": {"bg_color": BORDER}}}));
        if i < 4 {
            divider(&mut p, mcol, &format!("{name}_divider"));
        }
    }

    let display = card(&mut p, settings, "display_card", 408, 72, 368, 328);
    caption(&mut p, display, "display_caption", "DISPLAY & UNITS", 20, 16);
    let dcol = frame(&mut p, display, "display_rows", json!({"x": 20, "y": 40, "w": 328, "h": 270, "layout": {"kind": "flex", "flow": "column", "main": "start", "cross": "start"}}));
    let r = setting_row(&mut p, dcol, "brightness", "Brightness", "Screen backlight");
    let bs = add(&mut p, r, "slider", json!({"name": "brightness_slider", "w": 140, "h": 8, "props": {"min": 10, "max": 100, "value": 80}, "style": {"main": {"bg_color": BORDER, "radius": 32767}, "indicator": {"bg_color": HOT, "radius": 32767}, "knob": {"bg_color": TEXT, "pad_top": 5, "pad_bottom": 5, "pad_left": 5, "pad_right": 5}}}));
    bind_value(&mut p, bs, "brightness");
    divider(&mut p, dcol, "brightness_divider");
    let r = setting_row(&mut p, dcol, "units", "Units", "Distances and speeds");
    add(&mut p, r, "dropdown", json!({"name": "units_dropdown", "w": 140, "props": {"options": "Metric\nImperial", "selected": 0}}));
    divider(&mut p, dcol, "units_divider");
    let r = setting_row(&mut p, dcol, "language", "Language", "Interface language");
    add(&mut p, r, "dropdown", json!({"name": "language_dropdown", "w": 140, "props": {"options": "English\nDeutsch\nFrançais\nEspañol", "selected": 0}}));
    divider(&mut p, dcol, "language_divider");
    let r = setting_row(&mut p, dcol, "network", "Network", "Workshop-5G  •  192.168.1.42");
    button(&mut p, r, "btn_network", "Change", "btn", json!({"w": 96, "h": 36}));
    divider(&mut p, dcol, "network_divider");
    let r = setting_row(&mut p, dcol, "firmware", "Firmware", "Forge OS 2.4.1");
    let upd = button(&mut p, r, "btn_update", "Check", "btn", json!({"w": 96, "h": 36}));
    let _ = upd;

    nav_bar(&mut p);

    // =========================================================================================
    // animations
    // =========================================================================================
    let anim = ops::add_animation(&mut p, "printing_pulse").unwrap();
    let a = p.animations.iter_mut().find(|a| a.id == anim).unwrap();
    a.steps.push(AnimStep { target: "home_led".into(), prop: "opacity".into(), from: 255, to: 70, duration: 900, delay: 0, easing: "ease_in_out".into(), repeat: -1, playback: 900 });
    a.steps.push(AnimStep { target: "noz_led".into(), prop: "opacity".into(), from: 255, to: 90, duration: 1200, delay: 0, easing: "ease_in_out".into(), repeat: -1, playback: 1200 });
    a.on_screen_load = "home".into();

    p.repair_ids();
    p
}
