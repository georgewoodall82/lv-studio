//! The registry's property defaults must be what LVGL itself gives a freshly created widget.
//! These tests create bare widgets through LVGL, read the values back with its getters and compare.

use std::ffi::CStr;
use std::sync::Mutex;

use lvgl_sys as lv;
use lvgl_sys::{call, DynArg::*, DynRet};
use lvs_core::*;
use lvs_sim::*;

static LOCK: Mutex<()> = Mutex::new(());

unsafe extern "C" fn flush_cb(d: *mut lv::lv_display_t, _a: *const lv::lv_area_t, _p: *mut u8) {
    lv::lv_display_flush_ready(d);
}

fn getter_int(name: &str, o: usize) -> i64 {
    match unsafe { call(name, &[Ptr(o)]) } {
        Ok(DynRet::Int(v)) => v,
        other => panic!("{name}: {other:?}"),
    }
}

fn getter_str(name: &str, o: usize) -> String {
    match unsafe { call(name, &[Ptr(o)]) } {
        Ok(DynRet::Ptr(p)) if p != 0 => unsafe { CStr::from_ptr(p as *const _).to_string_lossy().to_string() },
        Ok(DynRet::Ptr(_)) => String::new(),
        other => panic!("{name}: {other:?}"),
    }
}

fn default_i64(kind: &str, key: &str) -> i64 {
    let d = registry::widget_def(kind).unwrap().prop(key).unwrap_or_else(|| panic!("{kind}.{key}"));
    d.default_value().as_i64().unwrap_or_else(|| panic!("{kind}.{key} default is not an int"))
}

fn default_str(kind: &str, key: &str) -> String {
    registry::widget_def(kind).unwrap().prop(key).unwrap().default_value().as_str().unwrap().to_string()
}

#[test]
fn property_defaults_match_lvgl() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _engine = Engine::new();
    unsafe {
        let disp = lv::lv_display_create(480, 320);
        lv::lv_display_set_dpi(disp, 130);
        let buf = lv::lv_draw_buf_create(480, 320, lv::LV_COLOR_FORMAT_ARGB8888, 0);
        lv::lv_display_set_color_format(disp, lv::LV_COLOR_FORMAT_ARGB8888);
        lv::lv_display_set_draw_buffers(disp, buf, std::ptr::null_mut());
        lv::lv_display_set_render_mode(disp, lv::LV_DISPLAY_RENDER_MODE_FULL);
        lv::lv_display_set_flush_cb(disp, Some(flush_cb));
        let th = lv::lv_theme_default_init(
            disp,
            lv::lv_color_t { red: 0x21, green: 0x96, blue: 0xF3 },
            lv::lv_color_t { red: 0xF4, green: 0x43, blue: 0x36 },
            false,
            &lv::lv_font_montserrat_14,
        );
        lv::lv_display_set_theme(disp, th);
        let scr = lv::lv_screen_active() as usize;
        let mk = |ctor: &str| match call(ctor, &[Ptr(scr)]) {
            Ok(DynRet::Ptr(p)) => p,
            other => panic!("{ctor}: {other:?}"),
        };

        let ints: &[(&str, &str, &[(&str, &str)])] = &[
            ("slider", "lv_slider_create", &[("value", "lv_slider_get_value"), ("left_value", "lv_slider_get_left_value"), ("min", "lv_slider_get_min_value"), ("max", "lv_slider_get_max_value")]),
            ("bar", "lv_bar_create", &[("value", "lv_bar_get_value"), ("start_value", "lv_bar_get_start_value"), ("min", "lv_bar_get_min_value"), ("max", "lv_bar_get_max_value")]),
            ("arc", "lv_arc_create", &[("min", "lv_arc_get_min_value"), ("max", "lv_arc_get_max_value"), ("bg_start", "lv_arc_get_bg_angle_start"), ("bg_end", "lv_arc_get_bg_angle_end"), ("rotation", "lv_arc_get_rotation")]),
            ("spinbox", "lv_spinbox_create", &[("value", "lv_spinbox_get_value"), ("step", "lv_spinbox_get_step"), ("min", "lv_spinbox_get_min_value"), ("max", "lv_spinbox_get_max_value"), ("digits", "lv_spinbox_get_digit_count"), ("separator", "lv_spinbox_get_dec_point_pos")]),
            ("led", "lv_led_create", &[("brightness", "lv_led_get_brightness")]),
            ("spinner", "lv_spinner_create", &[("duration", "lv_spinner_get_anim_duration"), ("arc_length", "lv_spinner_get_arc_sweep")]),
            ("scale", "lv_scale_create", &[("min", "lv_scale_get_range_min_value"), ("max", "lv_scale_get_range_max_value"), ("tick_count", "lv_scale_get_total_tick_count"), ("major_every", "lv_scale_get_major_tick_every"), ("angle_range", "lv_scale_get_angle_range"), ("rotation", "lv_scale_get_rotation")]),
            ("chart", "lv_chart_create", &[("point_count", "lv_chart_get_point_count"), ("h_div", "lv_chart_get_hor_div_line_count"), ("v_div", "lv_chart_get_ver_div_line_count")]),
            ("dropdown", "lv_dropdown_create", &[("selected", "lv_dropdown_get_selected")]),
            ("roller", "lv_roller_create", &[("selected", "lv_roller_get_selected")]),
            ("image", "lv_image_create", &[("scale", "lv_image_get_scale")]),
            ("table", "lv_table_create", &[("rows", "lv_table_get_row_count"), ("cols", "lv_table_get_column_count")]),
        ];
        for (kind, ctor, props) in ints {
            let o = mk(ctor);
            for (key, getter) in *props {
                assert_eq!(default_i64(kind, key), getter_int(getter, o), "{kind}.{key} default differs from LVGL ({getter})");
            }
        }

        let strs: &[(&str, &str, &str, &str)] = &[
            ("label", "lv_label_create", "text", "lv_label_get_text"),
            ("checkbox", "lv_checkbox_create", "text", "lv_checkbox_get_text"),
            ("dropdown", "lv_dropdown_create", "options", "lv_dropdown_get_options"),
            ("roller", "lv_roller_create", "options", "lv_roller_get_options"),
            ("textarea", "lv_textarea_create", "placeholder", "lv_textarea_get_placeholder_text"),
            ("textarea", "lv_textarea_create", "text", "lv_textarea_get_text"),
        ];
        for (kind, ctor, key, getter) in strs {
            let o = mk(ctor);
            assert_eq!(default_str(kind, key), getter_str(getter, o), "{kind}.{key} default differs from LVGL ({getter})");
        }

        // table column width = LV_DPI_DEF
        let t = mk("lv_table_create");
        match call("lv_table_get_column_width", &[Ptr(t), Int(0)]) {
            Ok(DynRet::Int(v)) => assert_eq!(default_i64("table", "col_width"), v),
            other => panic!("{other:?}"),
        }
        // tab bar size = dpi / 2 for a top tab bar
        assert_eq!(default_i64("tabview", "tab_size"), 130 / 2);
    }
}

/// Widgets created with the registry defaults must have the size LVGL gives a bare widget.
#[test]
fn default_sizes_match_lvgl() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut eng = Engine::new();
    for k in registry::widget_defs().iter().map(|w| w.kind) {
        if matches!(k, "screen" | "tab" | "tile" | "list_button" | "list_text" | "image" | "line") {
            continue;
        }
        let mut p = templates::blank("t", 480, 320);
        let s = p.screens[0].id;
        let id = ops::add_widget(&mut p, s, k, None).unwrap();
        let spec = SceneSpec::from_project(&p, None, Some(s), false);
        let f = eng.render(&spec).unwrap();
        let r = f.rect_of(id).unwrap().rect;
        let (w, h) = registry::nominal_size(k);
        // the editor adds no explicit size: whatever LVGL picks must equal the documented nominal size
        // (text widgets depend on the font, so allow a little slack for them)
        let slack = if matches!(k, "label" | "checkbox" | "table") { 12 } else { 0 };
        assert!((r.w - w).abs() <= slack && (r.h - h).abs() <= slack.max(if k == "table" { 4 } else { 0 }), "{k}: LVGL gives {}x{}, nominal_size says {w}x{h}", r.w, r.h);
    }
}
