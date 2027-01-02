//! Executes the IR against the real LVGL library and renders frames.
//!
//! LVGL keeps global state and is not thread safe: an [`Engine`] must stay on one thread and
//! only one engine may exist per process.

use std::cell::Cell;
use std::collections::HashMap;
use std::ffi::{c_void, CStr, CString};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use web_time::Instant;

use lvgl_sys as lv;
use lvgl_sys::{DynArg, DynRet};
use lvs_core::assets::{self, Dsc};
use lvs_core::ir::*;
use lvs_core::model::Id;

use crate::proto::*;

static START: OnceLock<Instant> = OnceLock::new();
static INITED: AtomicBool = AtomicBool::new(false);
static FLUSHED: AtomicBool = AtomicBool::new(false);
static PTR_X: AtomicI32 = AtomicI32::new(0);
static PTR_Y: AtomicI32 = AtomicI32::new(0);
static PTR_DOWN: AtomicBool = AtomicBool::new(false);
static WHEEL: AtomicI32 = AtomicI32::new(0);
static KEYS: Mutex<Vec<u32>> = Mutex::new(Vec::new());

thread_local! {
    static CUR: Cell<*mut Scene> = const { Cell::new(std::ptr::null_mut()) };
}

unsafe extern "C" fn tick_cb() -> u32 {
    START.get_or_init(Instant::now).elapsed().as_millis() as u32
}

unsafe extern "C" fn flush_cb(disp: *mut lv::lv_display_t, _area: *const lv::lv_area_t, _px: *mut u8) {
    FLUSHED.store(true, Ordering::SeqCst);
    lv::lv_display_flush_ready(disp);
}

unsafe extern "C" fn pointer_read(_indev: *mut lv::lv_indev_t, data: *mut lv::lv_indev_data_t) {
    (*data).point.x = PTR_X.load(Ordering::SeqCst);
    (*data).point.y = PTR_Y.load(Ordering::SeqCst);
    (*data).state = if PTR_DOWN.load(Ordering::SeqCst) { lv::LV_INDEV_STATE_PRESSED } else { lv::LV_INDEV_STATE_RELEASED };
}

unsafe extern "C" fn keypad_read(_indev: *mut lv::lv_indev_t, data: *mut lv::lv_indev_data_t) {
    let mut keys = KEYS.lock().unwrap();
    if keys.is_empty() {
        (*data).state = lv::LV_INDEV_STATE_RELEASED;
        return;
    }
    // A key is delivered as pressed, then released on the next read.
    let k = keys[0];
    if k & 0x8000_0000 != 0 {
        (*data).key = k & 0x7FFF_FFFF;
        (*data).state = lv::LV_INDEV_STATE_RELEASED;
        keys.remove(0);
    } else {
        (*data).key = k;
        (*data).state = lv::LV_INDEV_STATE_PRESSED;
        keys[0] = k | 0x8000_0000;
    }
    (*data).continue_reading = keys.len() > 0;
}

// ---- float variables: what `ui_helpers.c` does in the generated code -----------------------------

unsafe extern "C" fn float_text(observer: *mut lv::lv_observer_t, subject: *mut lv::lv_subject_t) {
    unsafe {
        let fmt = CStr::from_ptr(lv::lv_observer_get_user_data(observer) as *const _).to_string_lossy();
        let text = CString::new(lvs_core::float::format(&fmt, i64::from(lv::lv_subject_get_int(subject)))).unwrap_or_default();
        lv::lv_label_set_text(lv::lv_observer_get_target(observer) as *mut lv::lv_obj_t, text.as_ptr());
    }
}

/// Arcs and sliders move in whole numbers: they show the nearest one.
unsafe fn float_nearest(subject: *mut lv::lv_subject_t) -> i32 {
    let v = unsafe { lv::lv_subject_get_int(subject) };
    (v + if v < 0 { -500 } else { 500 }) / 1000
}

unsafe extern "C" fn float_arc(observer: *mut lv::lv_observer_t, subject: *mut lv::lv_subject_t) {
    unsafe { lv::lv_arc_set_value(lv::lv_observer_get_target(observer) as *mut lv::lv_obj_t, float_nearest(subject)) }
}

unsafe extern "C" fn float_slider(observer: *mut lv::lv_observer_t, subject: *mut lv::lv_subject_t) {
    unsafe { lv::lv_slider_set_value(lv::lv_observer_get_target(observer) as *mut lv::lv_obj_t, float_nearest(subject), false) }
}

unsafe extern "C" fn float_arc_changed(e: *mut lv::lv_event_t) {
    unsafe {
        let value = lv::lv_arc_get_value(lv::lv_event_get_target(e) as *mut lv::lv_obj_t);
        lv::lv_subject_set_int(lv::lv_event_get_user_data(e) as *mut lv::lv_subject_t, value.saturating_mul(1000));
    }
}

unsafe extern "C" fn float_slider_changed(e: *mut lv::lv_event_t) {
    unsafe {
        let value = lv::lv_slider_get_value(lv::lv_event_get_target(e) as *mut lv::lv_obj_t);
        lv::lv_subject_set_int(lv::lv_event_get_user_data(e) as *mut lv::lv_subject_t, value.saturating_mul(1000));
    }
}

unsafe extern "C" fn trampoline(e: *mut lv::lv_event_t) {
    let idx = lv::lv_event_get_user_data(e) as usize;
    CUR.with(|c| {
        let s = c.get();
        if !s.is_null() {
            (*s).run_handler(idx, e as usize);
        }
    });
}

macro_rules! anim_cb {
    ($name:ident, $v:ident, $obj:ident, $body:block) => {
        unsafe extern "C" fn $name(var: *mut c_void, $v: i32) {
            let $obj = var as *mut lv::lv_obj_t;
            $body
        }
    };
}
anim_cb!(anim_x, v, o, { lv::lv_obj_set_x(o, v) });
anim_cb!(anim_y, v, o, { lv::lv_obj_set_y(o, v) });
anim_cb!(anim_w, v, o, { lv::lv_obj_set_width(o, v) });
anim_cb!(anim_h, v, o, { lv::lv_obj_set_height(o, v) });
anim_cb!(anim_opa, v, o, { lv::lv_obj_set_style_opa(o, v.clamp(0, 255) as u8, 0) });
anim_cb!(anim_rot, v, o, { lv::lv_obj_set_style_transform_rotation(o, v, 0) });
anim_cb!(anim_scale, v, o, { lv::lv_obj_set_style_transform_scale(o, v, 0) });
anim_cb!(anim_value, v, o, {
    if lv::lv_obj_check_type(o, &raw const lv::lv_arc_class) {
        lv::lv_arc_set_value(o, v);
    } else if lv::lv_obj_check_type(o, &raw const lv::lv_slider_class) {
        lv::lv_slider_set_value(o, v, false);
    } else if lv::lv_obj_check_type(o, &raw const lv::lv_bar_class) {
        lv::lv_bar_set_value(o, v, false);
    }
});

// ---------------------------------------------------------------------------------------------

/// Decoded assets are cached across scene rebuilds.
#[derive(Default)]
pub struct AssetCache {
    images: HashMap<String, Arc<Dsc>>,
    blobs: HashMap<String, Arc<Vec<u8>>>,
}

impl AssetCache {
    fn key(spec: &AssetSpec, extra: &str) -> String {
        let mtime = lvs_core::vfs::version(std::path::Path::new(&spec.path));
        format!("{}|{}|{:?}|{}|{}", spec.path, spec.format, spec.size, extra, mtime)
    }
    fn image(&mut self, spec: &AssetSpec, cf: &str) -> Result<Arc<Dsc>, String> {
        let k = Self::key(spec, cf);
        if let Some(i) = self.images.get(&k) {
            return Ok(i.clone());
        }
        let px = assets::load_asset_pixels(std::path::Path::new(&spec.path), spec.size)?;
        let dsc = Arc::new(assets::convert(&px, &spec.format, cf));
        if self.images.len() > 64 {
            self.images.clear();
        }
        self.images.insert(k, dsc.clone());
        Ok(dsc)
    }
    fn blob(&mut self, spec: &AssetSpec) -> Result<Arc<Vec<u8>>, String> {
        let k = Self::key(spec, "blob");
        if let Some(b) = self.blobs.get(&k) {
            return Ok(b.clone());
        }
        let data = Arc::new(lvs_core::vfs::read(std::path::Path::new(&spec.path)).map_err(|e| format!("{}: {e}", spec.path))?);
        self.blobs.insert(k, data.clone());
        Ok(data)
    }
}

struct ImageHolder {
    dsc: lv::lv_image_dsc_t,
    _data: Arc<Dsc>,
}

struct Scene {
    disp: *mut lv::lv_display_t,
    buf: *mut lv::lv_draw_buf_t,
    pointer: *mut lv::lv_indev_t,
    keypad: *mut lv::lv_indev_t,
    group: *mut lv::lv_group_t,
    width: u32,
    height: u32,
    /// Render into a 16-bit RGB565 buffer like the device does (gradients band, colours snap).
    rgb565: bool,
    env: HashMap<String, usize>,
    styles: HashMap<String, Box<lv::lv_style_t>>,
    subjects: HashMap<String, Box<lv::lv_subject_t>>,
    fonts: HashMap<String, usize>,
    images: HashMap<String, Box<ImageHolder>>,
    font_data: HashMap<String, Arc<Vec<u8>>>,
    strs: Vec<CString>,
    ints: Vec<Box<[i32]>>,
    ptrs: Vec<Box<[usize]>>,
    points: Vec<Box<[lv::lv_point_precise_t]>>,
    bufs: Vec<Box<[u8]>>,
    handlers: Vec<Vec<Stmt>>,
    handler_index: HashMap<String, usize>,
    widget_objs: Vec<(Id, usize)>,
    /// (screen id, start, end) ranges into `widget_objs`.
    screen_ranges: Vec<(Id, usize, usize)>,
    /// The shared layer's id and container, and the empty screen it is shown on by itself.
    layer: Option<(Id, usize)>,
    blank: usize,
    screens: Vec<(Id, usize)>,
    logs: Vec<String>,
    live: bool,
    ttf_fonts: Vec<*mut lv::lv_font_t>,
    /// Writable copies of built-in fonts, so that they can have a fallback.
    font_copies: Vec<Box<lv::lv_font_t>>,
}

impl Drop for Scene {
    fn drop(&mut self) {
        unsafe {
            CUR.with(|c| {
                if c.get() == self as *mut Scene {
                    c.set(std::ptr::null_mut());
                }
            });
            if !self.pointer.is_null() {
                lv::lv_indev_delete(self.pointer);
            }
            if !self.keypad.is_null() {
                lv::lv_indev_delete(self.keypad);
            }
            if !self.disp.is_null() {
                lv::lv_display_delete(self.disp);
            }
            if !self.group.is_null() {
                lv::lv_group_delete(self.group);
            }
            if !self.buf.is_null() {
                lv::lv_draw_buf_destroy(self.buf);
            }
            for f in self.ttf_fonts.drain(..) {
                lv::lv_tiny_ttf_destroy(f);
            }
            for (_, s) in self.styles.iter_mut() {
                lv::lv_style_reset(&mut **s as *mut lv::lv_style_t);
            }
        }
    }
}

fn anim_prop_ids() -> HashMap<&'static str, i64> {
    [
        ("UI_ANIM_X", 0),
        ("UI_ANIM_Y", 1),
        ("UI_ANIM_WIDTH", 2),
        ("UI_ANIM_HEIGHT", 3),
        ("UI_ANIM_OPACITY", 4),
        ("UI_ANIM_ROTATION", 5),
        ("UI_ANIM_SCALE", 6),
        ("UI_ANIM_VALUE", 7),
    ]
    .into_iter()
    .collect()
}

impl Scene {
    fn konst(&self, expr: &str) -> Result<i64, String> {
        let mut v: i64 = 0;
        for tok in expr.split('|') {
            let t = tok.trim();
            if t.is_empty() {
                continue;
            }
            let n = if let Ok(n) = t.parse::<i64>() {
                n
            } else if let Some(n) = anim_prop_ids().get(t) {
                *n
            } else if let Some(n) = lv::const_value(t) {
                n
            } else {
                return Err(format!("unknown constant `{t}`"));
            };
            v |= n;
        }
        Ok(v)
    }

    fn cstr(&mut self, s: &str) -> usize {
        // interior NULs cannot be represented
        let c = CString::new(s.replace('\0', "")).unwrap();
        let p = c.as_ptr() as usize;
        self.strs.push(c);
        p
    }

    fn coord_spec(&self) -> i64 {
        lv::const_value("LV_COORD_TYPE_SPEC").unwrap_or(1 << 29)
    }

    fn arg(&mut self, a: &Arg, event: usize) -> Result<DynArg, String> {
        Ok(match a {
            Arg::Obj(n) => DynArg::Ptr(*self.env.get(n).ok_or_else(|| format!("unknown object `{n}`"))?),
            Arg::Null => DynArg::Ptr(0),
            Arg::Int(v) => DynArg::Int(*v),
            Arg::Float(v) => DynArg::Float(*v),
            Arg::Bool(b) => DynArg::Int(*b as i64),
            Arg::Str(s) => DynArg::Ptr(self.cstr(s)),
            Arg::Color(c) => DynArg::Color(*c),
            Arg::Const(s) => DynArg::Int(self.konst(s)?),
            Arg::Pct(v) => {
                let x = *v as i64;
                DynArg::Int(self.coord_spec() | if x < 0 { 1000 - x } else { x })
            }
            // LV_SIZE_CONTENT = LV_COORD_SET_SPEC(LV_COORD_MAX) with LV_COORD_MAX = LV_COORD_TYPE_SPEC - 1
            Arg::Content => DynArg::Int(self.coord_spec() | (self.coord_spec() - 1)),
            Arg::Font(r) => {
                if let Some(p) = self.fonts.get(r) {
                    DynArg::Ptr(*p)
                } else {
                    let p = lv::static_ptr(&format!("lv_font_{r}")).ok_or_else(|| format!("unknown font `{r}`"))?;
                    DynArg::Ptr(p)
                }
            }
            Arg::Asset(n) => DynArg::Ptr(self.images.get(n).map(|h| &h.dsc as *const _ as usize).ok_or_else(|| format!("image asset `{n}` failed to load"))?),
            Arg::Style(n) => DynArg::Ptr(self.styles.get_mut(n).map(|s| &mut **s as *mut _ as usize).ok_or_else(|| format!("unknown style `{n}`"))?),
            Arg::Var(n) => DynArg::Ptr(self.subjects.get_mut(n).map(|s| &mut **s as *mut _ as usize).ok_or_else(|| format!("unknown variable `{n}`"))?),
            Arg::FnPtr(n) => match lv::fn_ptr(n) {
                Some(p) => DynArg::Ptr(p),
                None => DynArg::Ptr(0),
            },
            Arg::StrArray(v) => {
                let ptrs: Vec<usize> = v.iter().map(|s| self.cstr(s)).collect();
                let b = ptrs.into_boxed_slice();
                let p = b.as_ptr() as usize;
                self.ptrs.push(b);
                DynArg::Ptr(p)
            }
            Arg::IntArray(v) => {
                let b: Box<[i32]> = v.iter().map(|x| *x as i32).collect::<Vec<_>>().into_boxed_slice();
                let p = b.as_ptr() as usize;
                self.ints.push(b);
                DynArg::Ptr(p)
            }
            Arg::PointArray(v) => {
                let b: Box<[lv::lv_point_precise_t]> = v.iter().map(|(x, y)| lv::lv_point_precise_t { x: *x as _, y: *y as _ }).collect::<Vec<_>>().into_boxed_slice();
                let p = b.as_ptr() as usize;
                self.points.push(b);
                DynArg::Ptr(p)
            }
            Arg::GridDsc(v) => {
                let max = lv::const_value("LV_COORD_MAX").unwrap_or((1 << 29) - 1);
                let mut items: Vec<i32> = v
                    .iter()
                    .map(|t| {
                        if let Some(n) = t.strip_prefix("fr:") {
                            (max - 100 + n.parse::<i64>().unwrap_or(1)) as i32
                        } else if let Some(n) = t.strip_prefix("px:") {
                            n.parse::<i32>().unwrap_or(50)
                        } else {
                            (max - 101) as i32
                        }
                    })
                    .collect();
                items.push(max as i32);
                let b = items.into_boxed_slice();
                let p = b.as_ptr() as usize;
                self.ints.push(b);
                DynArg::Ptr(p)
            }
            Arg::Data(n) => DynArg::Ptr(self.font_data.get(n).map(|d| d.as_ptr() as usize).ok_or_else(|| format!("font data `{n}` missing"))?),
            Arg::DataLen(n) => DynArg::Int(self.font_data.get(n).map(|d| d.len() as i64).ok_or_else(|| format!("font data `{n}` missing"))?),
            Arg::Display => DynArg::Ptr(self.disp as usize),
            Arg::Event => DynArg::Ptr(event),
            Arg::Raw(s) => return Err(format!("raw expression `{s}` cannot be simulated")),
        })
    }

    fn exec(&mut self, c: &Call, event: usize) -> Result<(), String> {
        // ---- helpers that exist only in generated code -------------------------------------
        match c.func.as_str() {
            "lv_obj_add_event_cb" => {
                if let (Some(Arg::Obj(o)), Some(Arg::FnPtr(h)), Some(Arg::Const(f))) = (c.args.first(), c.args.get(1), c.args.get(2)) {
                    if !self.live {
                        return Ok(());
                    }
                    let Some(idx) = self.handler_index.get(h).copied() else { return Ok(()) };
                    let obj = *self.env.get(o).ok_or_else(|| format!("unknown object `{o}`"))?;
                    let filter = self.konst(f)?;
                    unsafe {
                        lv::lv_obj_add_event_cb(obj as *mut lv::lv_obj_t, Some(trampoline), filter as lv::lv_event_code_t, idx as *mut c_void);
                    }
                    return Ok(());
                }
            }
            "ui_flag_add" | "ui_flag_remove" => {
                let o = self.arg(&c.args[0], event)?;
                let f = self.arg(&c.args[1], event)?;
                let (DynArg::Ptr(o), DynArg::Int(f)) = (o, f) else { return Err("bad arguments".into()) };
                unsafe {
                    if c.func == "ui_flag_add" {
                        lv::lv_obj_add_flag(o as *mut lv::lv_obj_t, f as lv::lv_obj_flag_t)
                    } else {
                        lv::lv_obj_remove_flag(o as *mut lv::lv_obj_t, f as lv::lv_obj_flag_t)
                    }
                }
                return Ok(());
            }
            "ui_flag_toggle" | "ui_state_toggle" => {
                let o = self.arg(&c.args[0], event)?;
                let f = self.arg(&c.args[1], event)?;
                let (DynArg::Ptr(o), DynArg::Int(f)) = (o, f) else { return Err("bad arguments".into()) };
                unsafe {
                    let obj = o as *mut lv::lv_obj_t;
                    if c.func == "ui_flag_toggle" {
                        if lv::lv_obj_has_flag(obj, f as lv::lv_obj_flag_t) {
                            lv::lv_obj_remove_flag(obj, f as lv::lv_obj_flag_t)
                        } else {
                            lv::lv_obj_add_flag(obj, f as lv::lv_obj_flag_t)
                        }
                    } else if lv::lv_obj_has_state(obj, f as lv::lv_state_t) {
                        lv::lv_obj_remove_state(obj, f as lv::lv_state_t)
                    } else {
                        lv::lv_obj_add_state(obj, f as lv::lv_state_t)
                    }
                }
                return Ok(());
            }
            "ui_flex_baseline" => {
                let DynArg::Ptr(row) = self.arg(&c.args[0], event)? else { return Err("bad arguments".into()) };
                unsafe {
                    let row = row as *mut lv::lv_obj_t;
                    let n = lv::lv_obj_get_child_count(row);
                    let baseline = |o: *mut lv::lv_obj_t| -> i32 {
                        if !lv::lv_obj_check_type(o, &lv::lv_label_class) {
                            return 0;
                        }
                        let f = lv::lv_obj_get_style_text_font(o, lv::LV_PART_MAIN);
                        (if f.is_null() { 0 } else { (*f).base_line as i32 })
                            + lv::lv_obj_get_style_pad_bottom(o, lv::LV_PART_MAIN)
                            + lv::lv_obj_get_style_border_width(o, lv::LV_PART_MAIN)
                    };
                    let kids: Vec<*mut lv::lv_obj_t> = (0..n).map(|i| lv::lv_obj_get_child(row, i as i32)).collect();
                    let max_b = kids.iter().map(|k| baseline(*k)).max().unwrap_or(0);
                    for k in kids {
                        lv::lv_obj_set_style_margin_bottom(k, max_b - baseline(k), lv::LV_PART_MAIN as lv::lv_style_selector_t);
                    }
                }
                return Ok(());
            }
            "ui_subject_inc" => {
                let (DynArg::Ptr(s), DynArg::Int(d)) = (self.arg(&c.args[0], event)?, self.arg(&c.args[1], event)?) else { return Err("bad arguments".into()) };
                unsafe {
                    let s = s as *mut lv::lv_subject_t;
                    lv::lv_subject_set_int(s, lv::lv_subject_get_int(s) + d as i32);
                }
                return Ok(());
            }
            "ui_label_bind_float" => {
                let (DynArg::Ptr(o), DynArg::Ptr(s), DynArg::Ptr(fmt)) = (self.arg(&c.args[0], event)?, self.arg(&c.args[1], event)?, self.arg(&c.args[2], event)?) else { return Err("bad arguments".into()) };
                unsafe {
                    // the format is kept in `strs`, which lives as long as the label
                    lv::lv_subject_add_observer_obj(s as *mut lv::lv_subject_t, Some(float_text), o as *mut lv::lv_obj_t, fmt as *mut c_void);
                }
                return Ok(());
            }
            "ui_arc_bind_float" | "ui_slider_bind_float" => {
                let (DynArg::Ptr(o), DynArg::Ptr(s)) = (self.arg(&c.args[0], event)?, self.arg(&c.args[1], event)?) else { return Err("bad arguments".into()) };
                let (show, changed): (lv::lv_observer_cb_t, lv::lv_event_cb_t) = if c.func == "ui_arc_bind_float" {
                    (Some(float_arc), Some(float_arc_changed))
                } else {
                    (Some(float_slider), Some(float_slider_changed))
                };
                unsafe {
                    let s = s as *mut lv::lv_subject_t;
                    lv::lv_subject_add_observer_obj(s, show, o as *mut lv::lv_obj_t, std::ptr::null_mut());
                    lv::lv_obj_add_event_cb(o as *mut lv::lv_obj_t, changed, lv::LV_EVENT_VALUE_CHANGED as lv::lv_event_code_t, s as *mut c_void);
                }
                return Ok(());
            }
            "ui_anim_start" => {
                let mut v = vec![];
                for a in &c.args {
                    v.push(self.arg(a, event)?);
                }
                let int = |i: usize| match v.get(i) {
                    Some(DynArg::Int(x)) => *x,
                    _ => 0,
                };
                let obj = match v.first() {
                    Some(DynArg::Ptr(p)) => *p,
                    _ => return Err("bad object".into()),
                };
                let path = match v.get(6) {
                    Some(DynArg::Ptr(p)) => *p,
                    _ => 0,
                };
                let cb: lv::lv_anim_exec_xcb_t = match int(1) {
                    0 => Some(anim_x),
                    1 => Some(anim_y),
                    2 => Some(anim_w),
                    3 => Some(anim_h),
                    4 => Some(anim_opa),
                    5 => Some(anim_rot),
                    6 => Some(anim_scale),
                    _ => Some(anim_value),
                };
                unsafe {
                    let mut a: lv::lv_anim_t = std::mem::zeroed();
                    lv::lv_anim_init(&mut a);
                    lv::lv_anim_set_var(&mut a, obj as *mut c_void);
                    lv::lv_anim_set_exec_cb(&mut a, cb);
                    lv::lv_anim_set_values(&mut a, int(2) as i32, int(3) as i32);
                    lv::lv_anim_set_duration(&mut a, int(4) as u32);
                    lv::lv_anim_set_delay(&mut a, int(5) as u32);
                    if path != 0 {
                        lv::lv_anim_set_path_cb(&mut a, std::mem::transmute::<usize, lv::lv_anim_path_cb_t>(path));
                    }
                    let rep = int(7);
                    lv::lv_anim_set_repeat_count(&mut a, if rep < 0 { 0xFFFF } else { rep as u32 });
                    if int(8) > 0 {
                        lv::lv_anim_set_reverse_duration(&mut a, int(8) as u32);
                    }
                    lv::lv_anim_start(&a);
                }
                return Ok(());
            }
            "ui_subject_init_string" => {
                let (DynArg::Ptr(s), DynArg::Ptr(init)) = (self.arg(&c.args[0], event)?, self.arg(&c.args[1], event)?) else { return Err("bad arguments".into()) };
                let b1 = vec![0u8; 64].into_boxed_slice();
                let b2 = vec![0u8; 64].into_boxed_slice();
                let (p1, p2) = (b1.as_ptr() as usize, b2.as_ptr() as usize);
                self.bufs.push(b1);
                self.bufs.push(b2);
                unsafe {
                    lv::lv_subject_init_string(s as *mut lv::lv_subject_t, p1 as *mut _, p2 as *mut _, 64, init as *const _);
                }
                return Ok(());
            }
            "lv_style_init" => {
                if let Some(Arg::Style(n)) = c.args.first() {
                    let st = self.styles.entry(n.clone()).or_insert_with(|| Box::new(unsafe { std::mem::zeroed() }));
                    unsafe { lv::lv_style_init(&mut **st as *mut _) };
                    return Ok(());
                }
            }
            _ => {}
        }

        // ---- plain LVGL call ------------------------------------------------------------------
        let mut args = Vec::with_capacity(c.args.len());
        for a in &c.args {
            args.push(self.arg(a, event)?);
        }
        let ret = match unsafe { lv::call(&c.func, &args) } {
            Ok(r) => r,
            Err(e) if e.starts_with("unsupported function") => {
                if c.func.starts_with("lv_") {
                    // looks like LVGL but this build does not have it: tell the user instead of
                    // pretending it ran
                    return Err(format!("`{}` does not exist in the bundled LVGL 9.6, the action was skipped", c.func));
                }
                // Not an LVGL function: a user supplied C handler.
                self.logs.push(format!("call {}()", c.func));
                return Ok(());
            }
            Err(e) => return Err(format!("{}: {e}", c.func)),
        };
        if let (Some(name), DynRet::Ptr(p)) = (&c.ret, ret) {
            if p == 0 {
                return Err(format!("{} returned NULL", c.func));
            }
            self.env.insert(name.clone(), p);
            if let Some(id) = c.widget {
                if id != 0 {
                    self.widget_objs.push((id, p));
                }
            }
        }
        Ok(())
    }

    fn run_stmts(&mut self, stmts: &[Stmt], event: usize) {
        for s in stmts {
            if let Stmt::Call(c) = s {
                if let Err(e) = self.exec(c, event) {
                    self.logs.push(format!("error: {e}"));
                }
            }
        }
    }

    fn run_handler(&mut self, idx: usize, event: usize) {
        if let Some(body) = self.handlers.get(idx).cloned() {
            self.run_stmts(&body, event);
        }
    }
}

// ---------------------------------------------------------------------------------------------

pub struct Engine {
    scene: Option<Box<Scene>>,
    cache: AssetCache,
    seq: u64,
}

impl Default for Engine {
    fn default() -> Self {
        Engine::new()
    }
}

impl Engine {
    pub fn new() -> Engine {
        if !INITED.swap(true, Ordering::SeqCst) {
            START.get_or_init(Instant::now);
            unsafe {
                lv::lv_init();
                lv::lv_tick_set_cb(Some(tick_cb));
            }
        }
        Engine { scene: None, cache: AssetCache::default(), seq: 0 }
    }

    fn bind(&mut self) {
        if let Some(s) = self.scene.as_mut() {
            let p: *mut Scene = &mut **s;
            CUR.with(|c| c.set(p));
        }
    }

    /// Build the scene and render a single frame.
    pub fn render(&mut self, spec: &SceneSpec) -> Result<Frame, String> {
        self.build(spec)?;
        let mut fr = self.capture(true)?;
        if !spec.live {
            self.scene = None;
        }
        fr.info.logs.retain(|l| !l.starts_with("call "));
        Ok(fr)
    }

    /// Start an interactive simulation.
    pub fn live_start(&mut self, spec: &SceneSpec) -> Result<Frame, String> {
        let mut s = spec.clone();
        s.live = true;
        self.build(&s)?;
        self.capture(true)
    }

    pub fn live_stop(&mut self) {
        self.scene = None;
    }

    pub fn is_live(&self) -> bool {
        self.scene.is_some()
    }

    pub fn live_pointer(&mut self, x: i32, y: i32, down: bool) {
        PTR_X.store(x, Ordering::SeqCst);
        PTR_Y.store(y, Ordering::SeqCst);
        PTR_DOWN.store(down, Ordering::SeqCst);
    }

    pub fn live_wheel(&mut self, delta: i32) {
        WHEEL.fetch_add(delta, Ordering::SeqCst);
    }

    pub fn live_key(&mut self, key: u32) {
        KEYS.lock().unwrap().push(key);
    }

    /// Advance LVGL timers; returns a frame if something was redrawn.
    pub fn live_step(&mut self) -> Option<Frame> {
        self.scene.as_ref()?;
        self.bind();
        FLUSHED.store(false, Ordering::SeqCst);
        unsafe {
            lv::lv_timer_handler();
        }
        if FLUSHED.load(Ordering::SeqCst) {
            self.capture(false).ok()
        } else {
            None
        }
    }

    fn build(&mut self, spec: &SceneSpec) -> Result<(), String> {
        self.scene = None;
        let prog = &spec.program;
        let (w, h) = (prog.width.max(1), prog.height.max(1));
        let mut sc = Box::new(Scene {
            disp: std::ptr::null_mut(),
            buf: std::ptr::null_mut(),
            pointer: std::ptr::null_mut(),
            keypad: std::ptr::null_mut(),
            group: std::ptr::null_mut(),
            width: w,
            height: h,
            rgb565: spec.display_cf.eq_ignore_ascii_case("RGB565"),
            env: HashMap::new(),
            styles: HashMap::new(),
            subjects: HashMap::new(),
            fonts: HashMap::new(),
            images: HashMap::new(),
            font_data: HashMap::new(),
            strs: vec![],
            ints: vec![],
            ptrs: vec![],
            points: vec![],
            bufs: vec![],
            handlers: vec![],
            handler_index: HashMap::new(),
            widget_objs: vec![],
            screen_ranges: vec![],
            layer: None,
            blank: 0,
            screens: vec![],
            logs: vec![],
            live: spec.live,
            ttf_fonts: vec![],
            font_copies: vec![],
        });
        unsafe {
            sc.disp = lv::lv_display_create(w as i32, h as i32);
            if sc.disp.is_null() {
                return Err("lv_display_create failed".into());
            }
            lv::lv_display_set_dpi(sc.disp, prog.dpi as i32);
            let cf = if sc.rgb565 { lv::LV_COLOR_FORMAT_RGB565 } else { lv::LV_COLOR_FORMAT_ARGB8888 };
            sc.buf = lv::lv_draw_buf_create(w, h, cf, 0);
            if sc.buf.is_null() {
                return Err("could not allocate the frame buffer".into());
            }
            lv::lv_display_set_color_format(sc.disp, cf);
            lv::lv_display_set_draw_buffers(sc.disp, sc.buf, std::ptr::null_mut());
            lv::lv_display_set_render_mode(sc.disp, lv::LV_DISPLAY_RENDER_MODE_FULL);
            lv::lv_display_set_flush_cb(sc.disp, Some(flush_cb));
            if spec.live {
                sc.pointer = lv::lv_indev_create();
                lv::lv_indev_set_type(sc.pointer, lv::LV_INDEV_TYPE_POINTER);
                lv::lv_indev_set_read_cb(sc.pointer, Some(pointer_read));
                lv::lv_indev_set_display(sc.pointer, sc.disp);
                sc.group = lv::lv_group_create();
                sc.keypad = lv::lv_indev_create();
                lv::lv_indev_set_type(sc.keypad, lv::LV_INDEV_TYPE_KEYPAD);
                lv::lv_indev_set_read_cb(sc.keypad, Some(keypad_read));
                lv::lv_indev_set_display(sc.keypad, sc.disp);
                lv::lv_indev_set_group(sc.keypad, sc.group);
                lv::lv_group_set_default(sc.group);
                // LVGL focuses the first object added to a group. Give that role to an invisible
                // placeholder so no real widget looks focused until it is clicked (a device
                // without a group never focuses anything on its own either).
                let holder = lv::lv_obj_create(lv::lv_display_get_layer_bottom(sc.disp));
                lv::lv_obj_add_flag(holder, lv::LV_OBJ_FLAG_HIDDEN);
                lv::lv_group_add_obj(sc.group, holder);
            }
        }
        self.scene = Some(sc);
        self.bind();
        let cache = &mut self.cache;
        let sc = self.scene.as_mut().unwrap();

        // ---- assets -------------------------------------------------------------------------
        let used_fonts: Vec<&FontDecl> = prog.fonts.iter().collect();
        for a in &spec.assets {
            match a.kind.as_str() {
                "image" => match cache.image(a, &spec.display_cf) {
                    Ok(dsc) => unsafe {
                        let mut d: lv::lv_image_dsc_t = std::mem::zeroed();
                        d.header.set_magic(lv::LV_IMAGE_HEADER_MAGIC as u32);
                        d.header.set_cf(lv::const_value(dsc.cf).unwrap_or(0) as u32);
                        d.header.set_flags(0);
                        d.header.set_w(dsc.w);
                        d.header.set_h(dsc.h);
                        d.header.set_stride(dsc.stride);
                        d.data_size = dsc.data.len() as u32;
                        d.data = dsc.data.as_ptr();
                        sc.images.insert(a.name.clone(), Box::new(ImageHolder { dsc: d, _data: dsc }));
                    },
                    Err(e) => sc.logs.push(format!("error: image `{}`: {e}", a.name)),
                },
                "font" if used_fonts.iter().any(|f| f.asset == a.name) => match cache.blob(a) {
                    Ok(b) => {
                        sc.font_data.insert(a.name.clone(), b);
                    }
                    Err(e) => sc.logs.push(format!("error: font `{}`: {e}", a.name)),
                },
                _ => {}
            }
        }
        let mut by_var: HashMap<&str, *mut lv::lv_font_t> = HashMap::new();
        for f in &prog.fonts {
            if let Some(d) = sc.font_data.get(&f.asset) {
                let p = unsafe { lv::lv_tiny_ttf_create_data(d.as_ptr() as *const c_void, d.len(), f.px as i32) };
                if p.is_null() {
                    sc.logs.push(format!("error: could not load font `{}`", f.asset));
                } else {
                    if !f.icon_fallback {
                        sc.fonts.insert(format!("ttf:{}:{}", f.asset, f.px), p as usize);
                    }
                    by_var.insert(&f.var, p);
                    sc.ttf_fonts.push(p);
                }
            }
        }
        for f in &prog.fonts {
            if let (Some(&font), Some(&next)) = (by_var.get(f.var.as_str()), f.fallback.as_deref().and_then(|v| by_var.get(v))) {
                unsafe { (*font).fallback = next };
            }
        }
        for f in &prog.font_copies {
            let Some(original) = lv::static_ptr(&format!("lv_font_{}", f.name)) else { continue };
            // SAFETY: `original` is one of LVGL's `lv_font_t` statics; the copy shares its (static) glyph data
            let mut copy = Box::new(unsafe { std::ptr::read(original as *const lv::lv_font_t) });
            if let Some(&next) = by_var.get(f.fallback.as_str()) {
                copy.fallback = next;
            }
            sc.fonts.insert(f.name.clone(), &*copy as *const lv::lv_font_t as usize);
            sc.font_copies.push(copy);
        }

        // ---- theme, subjects, styles ----------------------------------------------------------
        for c in &prog.theme {
            if let Err(e) = sc.exec(c, 0) {
                sc.logs.push(format!("error: {e}"));
            }
        }
        for s in &prog.subjects {
            let mut subj: Box<lv::lv_subject_t> = Box::new(unsafe { std::mem::zeroed() });
            let p: *mut lv::lv_subject_t = &mut *subj;
            sc.subjects.insert(s.name.clone(), subj);
            if s.kind == "string" {
                let init = s.init.as_str().unwrap_or("").to_string();
                let c = Call::new("ui_subject_init_string", vec![Arg::Var(s.name.clone()), Arg::Str(init)]);
                if let Err(e) = sc.exec(&c, 0) {
                    sc.logs.push(format!("error: {e}"));
                }
            } else {
                unsafe { lv::lv_subject_init_int(p, s.int_init() as i32) };
            }
        }
        for st in &prog.styles {
            for c in &st.calls {
                if let Err(e) = sc.exec(c, 0) {
                    sc.logs.push(format!("error: style `{}`: {e}", st.name));
                }
            }
        }

        // ---- handlers must be registered before widgets reference them -------------------------
        for scr in &prog.screens {
            for h in &scr.handlers {
                sc.handler_index.insert(h.name.clone(), sc.handlers.len());
                sc.handlers.push(h.body.clone());
            }
        }

        // ---- screens ---------------------------------------------------------------------------
        for scr in &prog.screens {
            let start = sc.widget_objs.len();
            sc.run_stmts(&scr.stmts, 0);
            let end = sc.widget_objs.len();
            sc.screen_ranges.push((scr.id, start, end));
            if scr.shared {
                sc.layer = sc.env.get(&scr.var).map(|p| (scr.id, *p));
            } else if let Some(p) = sc.env.get(&scr.var) {
                sc.screens.push((scr.id, *p));
            }
        }
        // The shared layer on its own (to design it): shown over an empty screen, as built.
        if let Some((_, layer)) = sc.layer.filter(|(id, _)| spec.screen == Some(*id)) {
            unsafe {
                lv::lv_obj_remove_flag(layer as *mut lv::lv_obj_t, lv::LV_OBJ_FLAG_HIDDEN);
                let blank = lv::lv_obj_create(std::ptr::null_mut());
                lv::lv_screen_load(blank);
                sc.blank = blank as usize;
            }
            return Ok(());
        }
        let target = spec.screen.and_then(|id| sc.screens.iter().find(|(i, _)| *i == id)).or_else(|| sc.screens.first()).copied();
        match target {
            Some((id, p)) => {
                // events are only registered in a live scene, and the first screen may not be the one asked for
                if let Some(scr) = prog.screens.iter().find(|s| s.id == id && !s.shared) {
                    sc.run_stmts(&scr.layer_state, 0);
                }
                unsafe { lv::lv_screen_load(p as *mut lv::lv_obj_t) };
            }
            None => sc.logs.push("error: the project has no screen to show".into()),
        }
        Ok(())
    }

    fn capture(&mut self, force_layout: bool) -> Result<Frame, String> {
        self.bind();
        let sc = self.scene.as_mut().ok_or("no scene")?;
        unsafe {
            if force_layout {
                let act = lv::lv_screen_active();
                if !act.is_null() {
                    lv::lv_obj_update_layout(act);
                }
                lv::lv_refr_now(sc.disp);
            }
            let (w, h) = (sc.width as usize, sc.height as usize);
            let stride = (*sc.buf).header.stride() as usize;
            let data = (*sc.buf).data;
            let mut rgba = vec![0u8; w * h * 4];
            for y in 0..h {
                let dst = &mut rgba[y * w * 4..(y + 1) * w * 4];
                if sc.rgb565 {
                    let src = std::slice::from_raw_parts(data.add(y * stride), w * 2);
                    for x in 0..w {
                        let v = u16::from_le_bytes([src[x * 2], src[x * 2 + 1]]) as u32;
                        // the same widening a 16-bit panel applies
                        dst[x * 4] = ((((v >> 11) & 31) * 527 + 23) >> 6) as u8;
                        dst[x * 4 + 1] = ((((v >> 5) & 63) * 259 + 33) >> 6) as u8;
                        dst[x * 4 + 2] = (((v & 31) * 527 + 23) >> 6) as u8;
                        dst[x * 4 + 3] = 255;
                    }
                } else {
                    let src = std::slice::from_raw_parts(data.add(y * stride), w * 4);
                    for x in 0..w {
                        dst[x * 4] = src[x * 4 + 2];
                        dst[x * 4 + 1] = src[x * 4 + 1];
                        dst[x * 4 + 2] = src[x * 4];
                        dst[x * 4 + 3] = 255;
                    }
                }
            }
            let active = lv::lv_screen_active();
            let active_id = sc.screens.iter().find(|(_, p)| *p == active as usize).map(|(i, _)| *i);
            let range = |id: Option<Id>| id.and_then(|a| sc.screen_ranges.iter().find(|r| r.0 == a)).map(|r| (r.1, r.2)).unwrap_or((0, 0));
            let layer_id = sc.layer.map(|(i, _)| i);
            let editing_layer = sc.blank != 0 && active as usize == sc.blank;
            let (rs, re) = range(if editing_layer { layer_id } else { active_id });
            // A running UI also reports the layer's widgets (they can be clicked), after and so above the screen's own.
            let (ls, le) = if sc.live && !editing_layer { range(layer_id) } else { (0, 0) };
            let mut rects = Vec::with_capacity(re - rs + le - ls);
            for (id, p) in sc.widget_objs[rs..re].iter().chain(&sc.widget_objs[ls..le]) {
                let o = *p as *mut lv::lv_obj_t;
                let mut a: lv::lv_area_t = std::mem::zeroed();
                lv::lv_obj_get_coords(o, &mut a);
                let mut hidden = false;
                let (mut cx1, mut cy1, mut cx2, mut cy2) = (a.x1, a.y1, a.x2, a.y2);
                let mut cur = o;
                while !cur.is_null() {
                    if lv::lv_obj_has_flag(cur, lv::LV_OBJ_FLAG_HIDDEN) {
                        hidden = true;
                    }
                    let par = lv::lv_obj_get_parent(cur);
                    if !par.is_null() {
                        let mut pa: lv::lv_area_t = std::mem::zeroed();
                        lv::lv_obj_get_coords(par, &mut pa);
                        cx1 = cx1.max(pa.x1);
                        cy1 = cy1.max(pa.y1);
                        cx2 = cx2.min(pa.x2);
                        cy2 = cy2.min(pa.y2);
                    }
                    cur = par;
                }
                let own_empty = a.x2 < a.x1 || a.y2 < a.y1;
                let clipped_out = !own_empty && (cx2 < cx1 || cy2 < cy1);
                let clip = if cx2 < cx1 || cy2 < cy1 { Rect::default() } else { Rect { x: cx1, y: cy1, w: cx2 - cx1 + 1, h: cy2 - cy1 + 1 } };
                rects.push(WidgetRect {
                    id: *id,
                    rect: Rect { x: a.x1, y: a.y1, w: a.x2 - a.x1 + 1, h: a.y2 - a.y1 + 1 },
                    clip: if own_empty { Rect { x: a.x1, y: a.y1, w: a.x2 - a.x1 + 1, h: a.y2 - a.y1 + 1 } } else { clip },
                    hidden: hidden || clipped_out,
                    out_of_view: clipped_out && !hidden,
                    origin: {
                        let mut content: lv::lv_area_t = std::mem::zeroed();
                        lv::lv_obj_get_content_coords(o, &mut content);
                        (content.x1 - lv::lv_obj_get_scroll_x(o), content.y1 - lv::lv_obj_get_scroll_y(o))
                    },
                });
            }
            self.seq += 1;
            let logs = std::mem::take(&mut sc.logs);
            Ok(Frame { info: FrameInfo { width: sc.width, height: sc.height, rects, logs, active_screen: if editing_layer { layer_id } else { active_id }, seq: self.seq }, rgba })
        }
    }
}
