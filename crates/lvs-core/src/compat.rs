//! Target LVGL version of an export.
//!
//! The IR ([`crate::ir`]) is written once, against the **newest** LVGL API (see [`SUPPORTED`]). The
//! simulator runs it as is. When C is exported, the printer asks a [`Target`] to *lower* every call for
//! the LVGL version the project is built against, so the same project produces correct code for each
//! release (9.0 ... 9.6 for now).
//!
//! Everything version dependent is in this file and is data first:
//!
//! * [`RENAMES`]: functions / constants that were renamed. One row per rename, `since` is the first
//!   version that has the new name; older targets get the old one. Chains (`a -> b -> c`) are fine.
//! * [`FEATURES`]: things that do not exist before some version (e.g. the observer / variables).
//! * the `*_SINCE` constants below: API *shapes* that changed (not just a name), each with the code
//!   that handles them in [`Target::lower`], [`Target::subject_*`](Target::subject_init) and the helpers.
//!
//! ### Adding a newer LVGL version (say 9.7)
//! 1. Append `"9.7"` to [`SUPPORTED`] (the last entry is the default for new projects).
//! 2. Copy the new `lv_api_map_v9_6.h` of that release next to the others in `third_party/lvgl`
//!    (when you update the vendored LVGL) and add one [`Rename`] row with `since: (9, 7)` for every
//!    function/constant the emitter uses that it renames. `cargo test -p lvs-core --test compat`
//!    parses those headers and complains about typos and about IR names that became aliases.
//! 3. Switch the IR to the new names (emit.rs) so it stays "newest API"; the older rows keep working.
//! 4. A change that is more than a rename gets a `*_SINCE` constant and a branch in `lower()`.
//!
//! ### Adding an older version
//! Prepend it to [`SUPPORTED`] and add rows for what it did differently, with `since` set to the
//! version that introduced the new name. Features that are absent go into [`FEATURES`].
//!
//! Rows were derived from LVGL's own `lv_api_map_v9_*.h` (renames show up there one release after
//! they happened) and checked against real 9.1, 9.4, 9.5 and 9.6 headers. 9.0, 9.2 and 9.3 are
//! interpolated from the same data; see [`VERIFIED`].

use std::borrow::Cow;

use crate::ir::{Arg, Call};

/// A LVGL release, `(major, minor)`.
pub type Ver = (u8, u8);

/// Supported targets, oldest first. The last one is the newest API the IR is written against and
/// the default for new projects.
pub const SUPPORTED: &[&str] = &["9.0", "9.1", "9.2", "9.3", "9.4", "9.5", "9.6"];

/// Releases whose headers were compared against the data in this file. The others are inferred.
pub const VERIFIED: &[&str] = &["9.1", "9.4", "9.5", "9.6"];

/// First version with per-flag setters (`lv_obj_set_hidden`, ...); `lv_obj_add_flag` & co are deprecated.
pub const FLAG_SETTERS_SINCE: Ver = (9, 6);
/// First version where subjects are created with `lv_subject_create()` (a heap pointer) instead of
/// `lv_subject_init_*(&subject)`, which is deprecated from here on.
pub const SUBJECT_CREATE_SINCE: Ver = (9, 6);
/// First version with `lv_chart_set_series_values()`; before that points are set one by one.
pub const CHART_SERIES_VALUES_SINCE: Ver = (9, 2);
/// First version that configures the colour format with `LV_COLOR_FORMAT_DEFAULT` (before:
/// `LV_COLOR_DEPTH`, which 9.6 still reads but warns about).
pub const COLOR_FORMAT_DEFAULT_SINCE: Ver = (9, 6);

/// Something that does not exist before `since`.
pub struct Feature {
    pub id: &'static str,
    pub since: Ver,
    pub what: &'static str,
}

pub const FEATURES: &[Feature] = &[Feature { id: "observer", since: (9, 1), what: "variables and bindings (subjects / observers)" }];

/// A renamed identifier. `since` is the first version that spells it `new`.
pub struct Rename {
    pub new: &'static str,
    pub old: &'static str,
    pub since: Ver,
    /// `new` / `old` are prefixes (e.g. `LV_SCREEN_LOAD_ANIM_`): the rest of the identifier is kept.
    pub prefix: bool,
}

const fn r(new: &'static str, old: &'static str, since: Ver) -> Rename {
    Rename { new, old, since, prefix: false }
}
const fn rp(new: &'static str, old: &'static str, since: Ver) -> Rename {
    Rename { new, old, since, prefix: true }
}

pub const RENAMES: &[Rename] = &[
    // --- 9.1 (lv_api_map_v9_0.h)
    r("lv_image_set_inner_align", "lv_image_set_align", (9, 1)),
    r("lv_image_get_inner_align", "lv_image_get_align", (9, 1)),
    // --- 9.2 (lv_api_map_v9_1.h). `lv_obj_bind_checked` only shows up between 9.1 and 9.4.
    r("lv_obj_bind_checked", "lv_button_bind_checked", (9, 2)),
    r("lv_obj_set_flag", "lv_obj_update_flag", (9, 2)),
    r("lv_obj_find_by_id", "lv_obj_get_child_by_id", (9, 2)),
    r("lv_chart_set_all_values", "lv_chart_set_all_value", (9, 2)),
    r("lv_chart_set_axis_range", "lv_chart_set_range", (9, 2)),
    r("lv_chart_set_series_value_by_id", "lv_chart_set_value_by_id", (9, 2)),
    r("lv_chart_get_series_x_array", "lv_chart_get_x_array", (9, 2)),
    r("lv_chart_get_series_y_array", "lv_chart_get_y_array", (9, 2)),
    r("lv_chart_set_series_ext_x_array", "lv_chart_set_ext_x_array", (9, 2)),
    r("lv_chart_set_series_ext_y_array", "lv_chart_set_ext_y_array", (9, 2)),
    r("lv_calendar_set_month_shown", "lv_calendar_set_showed_date", (9, 2)),
    r("lv_calendar_add_header_arrow", "lv_calendar_header_arrow_create", (9, 2)),
    r("lv_calendar_add_header_dropdown", "lv_calendar_header_dropdown_create", (9, 2)),
    r("LV_LABEL_LONG_MODE_WRAP", "LV_LABEL_LONG_WRAP", (9, 2)),
    r("LV_LABEL_LONG_MODE_DOTS", "LV_LABEL_LONG_DOT", (9, 2)),
    r("LV_LABEL_LONG_MODE_SCROLL", "LV_LABEL_LONG_SCROLL", (9, 2)),
    r("LV_LABEL_LONG_MODE_SCROLL_CIRCULAR", "LV_LABEL_LONG_SCROLL_CIRCULAR", (9, 2)),
    r("LV_LABEL_LONG_MODE_CLIP", "LV_LABEL_LONG_CLIP", (9, 2)),
    r("lv_anim_set_reverse_duration", "lv_anim_set_playback_duration", (9, 2)),
    r("lv_anim_set_reverse_delay", "lv_anim_set_playback_delay", (9, 2)),
    r("lv_spangroup_add_span", "lv_spangroup_new_span", (9, 2)),
    r("lv_spangroup_refresh", "lv_spangroup_refr_mode", (9, 2)),
    r("lv_slider_set_start_value", "lv_slider_set_left_value", (9, 2)),
    r("lv_grad_init_stops", "lv_gradient_init_stops", (9, 2)),
    // --- 9.3 (lv_api_map_v9_2.h)
    rp("LV_SCREEN_LOAD_ANIM_", "LV_SCR_LOAD_ANIM_", (9, 3)),
    // --- 9.5 (lv_api_map_v9_4.h)
    r("lv_tabview_set_tab_text", "lv_tabview_rename_tab", (9, 5)),
    // --- 9.6 (lv_api_map_v9_5.h)
    r("lv_subject_set_string", "lv_subject_copy_string", (9, 6)),
    r("lv_observer_delete", "lv_observer_remove", (9, 6)),
    r("lv_obj_is_in_widget_tree", "lv_obj_is_valid", (9, 6)),
    r("lv_display_remove_event", "lv_display_delete_event", (9, 6)),
    // Before 9.2 the playback name was spelled `time` (a chain: 9.0 -> 9.1/9.2 -> 9.2).
    r("lv_anim_set_playback_duration", "lv_anim_set_playback_time", (9, 1)),
];

/// The LVGL version an export is generated for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Target {
    pub ver: Ver,
}

/// What lowering a call produces.
#[derive(Clone, Debug, PartialEq)]
pub enum Lowered {
    Call(Call),
    /// A line of C that is not a plain function call (printed verbatim, with `;`).
    Line(String),
}

impl Target {
    pub fn parse(s: &str) -> Option<Target> {
        let s = s.trim().trim_start_matches('v');
        let mut it = s.split('.');
        let ver = (it.next()?.parse().ok()?, it.next()?.parse().ok()?);
        SUPPORTED.contains(&format!("{}.{}", ver.0, ver.1).as_str()).then_some(Target { ver })
    }

    pub fn latest() -> Target {
        Target::parse(SUPPORTED[SUPPORTED.len() - 1]).expect("SUPPORTED lists valid versions")
    }

    /// `"9.6"`.
    pub fn label(&self) -> String {
        format!("{}.{}", self.ver.0, self.ver.1)
    }

    pub fn at_least(&self, v: Ver) -> bool {
        self.ver >= v
    }

    pub fn has(&self, feature: &str) -> bool {
        FEATURES.iter().find(|f| f.id == feature).map(|f| self.at_least(f.since)).unwrap_or(true)
    }

    /// The first release that has `feature`, for messages.
    pub fn feature_since(feature: &str) -> Option<String> {
        FEATURES.iter().find(|f| f.id == feature).map(|f| format!("{}.{}", f.since.0, f.since.1))
    }

    // ---- renames --------------------------------------------------------------------------

    /// The spelling of identifier `id` in this version.
    pub fn name<'a>(&self, id: &'a str) -> Cow<'a, str> {
        if !id.starts_with("lv_") && !id.starts_with("LV_") {
            return Cow::Borrowed(id);
        }
        let mut cur = Cow::Borrowed(id);
        // newest rename first, so chains resolve from the new name down to the old one
        let mut rows: Vec<&Rename> = RENAMES.iter().filter(|r| self.ver < r.since).collect();
        rows.sort_by(|a, b| b.since.cmp(&a.since));
        for r in rows {
            if r.prefix {
                if let Some(rest) = cur.strip_prefix(r.new) {
                    cur = Cow::Owned(format!("{}{}", r.old, rest));
                }
            } else if cur == r.new {
                cur = Cow::Borrowed(r.old);
            }
        }
        cur
    }

    /// Apply [`name`](Self::name) to every identifier in `text` (a C expression such as `A | B`, or a source file).
    pub fn port_source(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let bytes = text.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            let c = bytes[i] as char;
            if c.is_ascii_alphabetic() || c == '_' {
                let start = i;
                while i < bytes.len() && ((bytes[i] as char).is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                out.push_str(&self.name(&text[start..i]));
            } else {
                out.push(c);
                i += 1;
            }
        }
        out
    }

    // ---- calls ----------------------------------------------------------------------------

    /// Lower one IR call for this version: handle API shape changes, then apply renames.
    pub fn lower(&self, c: &Call) -> Vec<Lowered> {
        let mut out = vec![];
        // the observer does not exist yet: drop everything that touches a variable
        if !self.has("observer") && c.args.iter().any(|a| matches!(a, Arg::Var(_))) {
            out.push(Lowered::Line(format!("/* skipped `{}`: variables need LVGL {} or newer */", c.func, Target::feature_since("observer").unwrap_or_default())));
            return out;
        }
        match c.func.as_str() {
            "ui_flag_add" | "ui_flag_remove" | "ui_flag_toggle" => self.flag(c, &mut out),
            "lv_chart_set_series_values" if !self.at_least(CHART_SERIES_VALUES_SINCE) => {
                if let [obj, ser, Arg::IntArray(vals), _] = &c.args[..] {
                    for (i, v) in vals.iter().enumerate() {
                        out.push(Lowered::Call(Call::new("lv_chart_set_series_value_by_id", vec![obj.clone(), ser.clone(), Arg::Int(i as i64), Arg::Int(*v)])));
                    }
                } else {
                    out.push(Lowered::Call(c.clone()));
                }
            }
            _ => out.push(Lowered::Call(c.clone())),
        }
        out.into_iter().map(|l| self.rename(l)).collect()
    }

    fn rename(&self, l: Lowered) -> Lowered {
        match l {
            Lowered::Call(mut c) => {
                c.func = self.name(&c.func).into_owned();
                for a in &mut c.args {
                    if let Arg::Const(s) = a {
                        *s = self.port_source(s);
                    }
                }
                Lowered::Call(c)
            }
            other => other,
        }
    }

    /// `ui_flag_add/remove/toggle(obj, LV_OBJ_FLAG_X)`: one setter per flag from 9.6, the generic
    /// add/remove functions before.
    fn flag(&self, c: &Call, out: &mut Vec<Lowered>) {
        let (Some(Arg::Obj(obj)), Some(Arg::Const(flag))) = (c.args.first(), c.args.get(1)) else {
            out.push(Lowered::Call(c.clone()));
            return;
        };
        let add = c.func == "ui_flag_add";
        let toggle = c.func == "ui_flag_toggle";
        if self.at_least(FLAG_SETTERS_SINCE) {
            let name = flag.trim_start_matches("LV_OBJ_FLAG_").to_ascii_lowercase();
            let is = if name == "scroll_chain" { "scroll_chain_hor".to_string() } else { name.clone() };
            if toggle {
                out.push(Lowered::Call(Call::new(&format!("lv_obj_set_{name}"), vec![Arg::Obj(obj.clone()), Arg::Raw(format!("!lv_obj_is_{is}({obj})"))])));
            } else {
                out.push(Lowered::Call(Call::new(&format!("lv_obj_set_{name}"), vec![Arg::Obj(obj.clone()), Arg::Bool(add)])));
            }
        } else if toggle {
            out.push(Lowered::Line(format!("if(lv_obj_has_flag({obj}, {flag})) lv_obj_remove_flag({obj}, {flag}); else lv_obj_add_flag({obj}, {flag})")));
        } else {
            out.push(Lowered::Call(Call::new(if add { "lv_obj_add_flag" } else { "lv_obj_remove_flag" }, c.args.clone())));
        }
    }

    // ---- subjects (variables) ---------------------------------------------------------------

    /// From 9.6 a subject is a `lv_subject_t *` created at start-up, before a `lv_subject_t` global.
    pub fn subjects_are_pointers(&self) -> bool {
        self.at_least(SUBJECT_CREATE_SINCE)
    }

    /// C type + name of a subject global, e.g. `lv_subject_t * ui_var_x`.
    pub fn subject_decl(&self, var: &str) -> String {
        if self.subjects_are_pointers() {
            format!("lv_subject_t * {var}")
        } else {
            format!("lv_subject_t {var}")
        }
    }

    /// How a subject is passed to LVGL functions.
    pub fn subject_ref(&self, var: &str) -> String {
        if self.subjects_are_pointers() {
            var.to_string()
        } else {
            format!("&{var}")
        }
    }

    /// Statements that create the subject `var` with its initial value (`init` is a C literal).
    pub fn subject_init(&self, var: &str, string: bool, init: &str) -> Vec<String> {
        let r = self.subject_ref(var);
        let mut v = vec![];
        if string {
            v.push(format!("static char {var}_buf[64], {var}_prev[64];"));
        }
        match (self.subjects_are_pointers(), string) {
            (true, false) => {
                v.push(format!("{var} = lv_subject_create(LV_SUBJECT_TYPE_INT);"));
                v.push(format!("lv_subject_set_int({r}, {init});"));
            }
            (true, true) => {
                v.push(format!("{var} = lv_subject_create(LV_SUBJECT_TYPE_STRING);"));
                v.push(format!("lv_subject_set_string_buffer_static({r}, {var}_buf, {var}_prev, sizeof({var}_buf));"));
                v.push(format!("lv_subject_set_string({r}, {init});"));
            }
            (false, false) => v.push(format!("lv_subject_init_int({r}, {init});")),
            (false, true) => v.push(format!("lv_subject_init_string({r}, {var}_buf, {var}_prev, sizeof({var}_buf), {init});")),
        }
        v
    }

    // ---- lv_conf.h ----------------------------------------------------------------------------

    /// `(name, value, comment)` for the colour format of a display format (`RGB565`, ...).
    pub fn color_conf(&self, color_format: &str) -> (String, String, String) {
        let (format, depth) = match color_format.to_ascii_uppercase().as_str() {
            "RGB565" => ("LV_COLOR_FORMAT_RGB565", "16"),
            "RGB888" => ("LV_COLOR_FORMAT_RGB888", "24"),
            "XRGB8888" => ("LV_COLOR_FORMAT_XRGB8888", "32"),
            _ => ("LV_COLOR_FORMAT_ARGB8888", "32"),
        };
        if self.at_least(COLOR_FORMAT_DEFAULT_SINCE) {
            ("LV_COLOR_FORMAT_DEFAULT".into(), format.into(), format!("display colour format {color_format}"))
        } else {
            ("LV_COLOR_DEPTH".into(), depth.into(), format!("display colour format {color_format}"))
        }
    }
}

impl Default for Target {
    fn default() -> Self {
        Target::latest()
    }
}
