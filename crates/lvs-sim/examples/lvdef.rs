//! Prints LVGL's real default values by creating bare widgets and calling getters.
use lvgl_sys as lv;
use lvgl_sys::{call, DynArg::*, DynRet};
use std::ffi::CStr;

unsafe extern "C" fn flush_cb(d: *mut lv::lv_display_t, _a: *const lv::lv_area_t, _p: *mut u8) { lv::lv_display_flush_ready(d); }

fn s(p: usize) -> String { if p == 0 { "NULL".into() } else { unsafe { CStr::from_ptr(p as *const _).to_string_lossy().replace('\n', "\\n") } } }
fn g(name: &str, o: usize) -> String {
    match unsafe { call(name, &[Ptr(o)]) } {
        Ok(DynRet::Int(v)) => v.to_string(),
        Ok(DynRet::Ptr(p)) => format!("ptr:{}", if p == 0 { "NULL".into() } else { s(p) }),
        Ok(DynRet::Void) => "void".into(),
        Err(e) => format!("ERR({e})"),
    }
}
fn main() {
    let _e = lvs_sim::Engine::new();
    unsafe {
        let disp = lv::lv_display_create(480, 320);
        lv::lv_display_set_dpi(disp, 130);
        let buf = lv::lv_draw_buf_create(480, 320, lv::LV_COLOR_FORMAT_ARGB8888, 0);
        lv::lv_display_set_color_format(disp, lv::LV_COLOR_FORMAT_ARGB8888);
        lv::lv_display_set_draw_buffers(disp, buf, std::ptr::null_mut());
        lv::lv_display_set_render_mode(disp, lv::LV_DISPLAY_RENDER_MODE_FULL);
        lv::lv_display_set_flush_cb(disp, Some(flush_cb));
        let th = lv::lv_theme_default_init(disp, lv::lv_color_t { red: 0x21, green: 0x96, blue: 0xF3 }, lv::lv_color_t { red: 0xF4, green: 0x43, blue: 0x36 }, false, &lv::lv_font_montserrat_14);
        lv::lv_display_set_theme(disp, th);
        let scr = lv::lv_screen_active() as usize;
        let list: &[(&str, &[&str])] = &[
            ("lv_obj_create", &[]),
            ("lv_label_create", &["lv_label_get_text", "lv_label_get_long_mode"]),
            ("lv_button_create", &[]),
            ("lv_image_create", &["lv_image_get_scale", "lv_image_get_rotation", "lv_image_get_antialias", "lv_image_get_inner_align"]),
            ("lv_line_create", &["lv_line_get_y_invert", "lv_line_get_point_count"]),
            ("lv_switch_create", &["lv_switch_get_orientation"]),
            ("lv_checkbox_create", &["lv_checkbox_get_text"]),
            ("lv_slider_create", &["lv_slider_get_value", "lv_slider_get_left_value", "lv_slider_get_min_value", "lv_slider_get_max_value", "lv_slider_get_mode", "lv_slider_get_orientation"]),
            ("lv_dropdown_create", &["lv_dropdown_get_options", "lv_dropdown_get_selected", "lv_dropdown_get_text", "lv_dropdown_get_dir", "lv_dropdown_get_selected_highlight"]),
            ("lv_roller_create", &["lv_roller_get_options", "lv_roller_get_selected", "lv_roller_get_visible_row_count"]),
            ("lv_textarea_create", &["lv_textarea_get_text", "lv_textarea_get_placeholder_text", "lv_textarea_get_one_line", "lv_textarea_get_password_mode", "lv_textarea_get_max_length", "lv_textarea_get_accepted_chars"]),
            ("lv_spinbox_create", &["lv_spinbox_get_value", "lv_spinbox_get_step", "lv_spinbox_get_min_value", "lv_spinbox_get_max_value", "lv_spinbox_get_digit_count", "lv_spinbox_get_dec_point_pos"]),
            ("lv_keyboard_create", &["lv_keyboard_get_mode"]),
            ("lv_buttonmatrix_create", &["lv_buttonmatrix_get_one_checked"]),
            ("lv_arc_create", &["lv_arc_get_value", "lv_arc_get_min_value", "lv_arc_get_max_value", "lv_arc_get_angle_start", "lv_arc_get_angle_end", "lv_arc_get_bg_angle_start", "lv_arc_get_bg_angle_end", "lv_arc_get_rotation", "lv_arc_get_mode"]),
            ("lv_bar_create", &["lv_bar_get_value", "lv_bar_get_start_value", "lv_bar_get_min_value", "lv_bar_get_max_value", "lv_bar_get_mode", "lv_bar_get_orientation"]),
            ("lv_led_create", &["lv_led_get_brightness"]),
            ("lv_spinner_create", &["lv_spinner_get_anim_duration", "lv_spinner_get_arc_sweep"]),
            ("lv_scale_create", &["lv_scale_get_mode", "lv_scale_get_range_min_value", "lv_scale_get_range_max_value", "lv_scale_get_total_tick_count", "lv_scale_get_major_tick_every", "lv_scale_get_label_show", "lv_scale_get_angle_range", "lv_scale_get_rotation"]),
            ("lv_chart_create", &["lv_chart_get_type", "lv_chart_get_point_count", "lv_chart_get_hor_div_line_count", "lv_chart_get_ver_div_line_count"]),
            ("lv_table_create", &["lv_table_get_row_count", "lv_table_get_column_count", "lv_table_get_column_width"]),
            ("lv_qrcode_create", &["lv_qrcode_get_size"]),
            ("lv_calendar_create", &["lv_calendar_get_showed_date"]),
            ("lv_list_create", &[]),
            ("lv_tabview_create", &["lv_tabview_get_tab_bar_position", "lv_tabview_get_tab_bar_size"]),
            ("lv_tileview_create", &[]),
        ];
        for (ctor, getters) in list {
            let o = match call(ctor, &[Ptr(scr)]) { Ok(DynRet::Ptr(p)) => p, e => { println!("{ctor}: {e:?}"); continue } };
            lv::lv_obj_update_layout(o as *mut _);
            let w = lv::lv_obj_get_width(o as *mut _); let h = lv::lv_obj_get_height(o as *mut _);
            let (cw, ch) = (call("lv_obj_get_style_width", &[Ptr(o), Int(0)]), call("lv_obj_get_style_height", &[Ptr(o), Int(0)]));
            let mut out = format!("{:22} size {}x{} (style w/h {:?}/{:?})", ctor.trim_start_matches("lv_").trim_end_matches("_create"), w, h, cw, ch);
            for gt in *getters { out += &format!("\n      {} = {}", gt.trim_start_matches("lv_"), g(gt, o)); }
            println!("{out}");
        }
        // misc defaults
        let m = lv::lv_msgbox_create(scr as *mut _) as usize;
        lv::lv_obj_update_layout(m as *mut _);
        println!("msgbox size {}x{}", lv::lv_obj_get_width(m as *mut _), lv::lv_obj_get_height(m as *mut _));
        let led = call("lv_led_create", &[Ptr(scr)]).unwrap();
        let _ = led;
        let ta = call("lv_obj_create", &[Ptr(scr)]).unwrap();
        let _ = ta;
    }
}
