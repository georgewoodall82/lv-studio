//! Static knowledge about LVGL: widget types, their properties, style properties, enums,
//! events and actions.  The inspector UI, the MCP schema output, the simulator and the code
//! generator are all driven by these tables.

use std::sync::OnceLock;

use serde_json::{json, Value};

// ---------------------------------------------------------------------------------------------
// Property descriptors
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub enum PropKind {
    Int { min: i64, max: i64 },
    Float { min: f64, max: f64 },
    Bool,
    Text,
    Multiline,
    Color,
    /// Value is one of an [`EnumDef`].
    Enum(&'static str),
    /// A set of values of an [`EnumDef`], stored as a JSON array of strings.
    Flags(&'static str),
    /// Name of an image asset or a symbol glyph.
    Image,
    Font,
    /// Name of a screen.
    Screen,
    /// Name of a widget.
    Widget,
    Variable,
    Animation,
    /// Free-form JSON (editor specific UI).
    Json,
}

#[derive(Clone, Debug)]
pub struct PropDef {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: PropKind,
    /// JSON literal.
    pub default: &'static str,
    pub group: &'static str,
    pub help: &'static str,
}

impl PropDef {
    pub fn default_value(&self) -> Value {
        serde_json::from_str(self.default).unwrap_or(Value::Null)
    }
}

const fn pd(key: &'static str, label: &'static str, kind: PropKind, default: &'static str, group: &'static str) -> PropDef {
    PropDef { key, label, kind, default, group, help: "" }
}
fn int(key: &'static str, label: &'static str, min: i64, max: i64, default: &'static str, group: &'static str) -> PropDef {
    pd(key, label, PropKind::Int { min, max }, default, group)
}
fn boolean(key: &'static str, label: &'static str, default: &'static str, group: &'static str) -> PropDef {
    pd(key, label, PropKind::Bool, default, group)
}
fn en(key: &'static str, label: &'static str, e: &'static str, default: &'static str, group: &'static str) -> PropDef {
    pd(key, label, PropKind::Enum(e), default, group)
}
fn color(key: &'static str, label: &'static str, default: &'static str, group: &'static str) -> PropDef {
    pd(key, label, PropKind::Color, default, group)
}
fn text(key: &'static str, label: &'static str, default: &'static str, group: &'static str) -> PropDef {
    pd(key, label, PropKind::Text, default, group)
}
fn multi(key: &'static str, label: &'static str, default: &'static str, group: &'static str) -> PropDef {
    pd(key, label, PropKind::Multiline, default, group)
}
fn helped(mut p: PropDef, help: &'static str) -> PropDef {
    p.help = help;
    p
}

// ---------------------------------------------------------------------------------------------
// Enums
// ---------------------------------------------------------------------------------------------

#[derive(Debug)]
pub struct EnumDef {
    pub name: &'static str,
    /// C constant prefix: constant = prefix + value.to_uppercase()
    pub prefix: &'static str,
    pub items: &'static [(&'static str, &'static str)],
}

impl EnumDef {
    pub fn c_const(&self, value: &str) -> String {
        format!("{}{}", self.prefix, value.to_uppercase())
    }
    pub fn label(&self, value: &str) -> &'static str {
        self.items.iter().find(|(v, _)| *v == value).map(|(_, l)| *l).unwrap_or("?")
    }
}

macro_rules! enum_def {
    ($name:expr, $prefix:expr, [$(($v:expr, $l:expr)),* $(,)?]) => {
        EnumDef { name: $name, prefix: $prefix, items: &[$(($v, $l)),*] }
    };
}

pub static ENUMS: &[EnumDef] = &[
    enum_def!("align", "LV_ALIGN_", [
        ("top_left", "Top left"), ("top_mid", "Top middle"), ("top_right", "Top right"),
        ("left_mid", "Left middle"), ("center", "Center"), ("right_mid", "Right middle"),
        ("bottom_left", "Bottom left"), ("bottom_mid", "Bottom middle"), ("bottom_right", "Bottom right"),
        ("out_top_left", "Outside top left"), ("out_top_mid", "Outside top middle"), ("out_top_right", "Outside top right"),
        ("out_bottom_left", "Outside bottom left"), ("out_bottom_mid", "Outside bottom middle"), ("out_bottom_right", "Outside bottom right"),
        ("out_left_top", "Outside left top"), ("out_left_mid", "Outside left middle"), ("out_left_bottom", "Outside left bottom"),
        ("out_right_top", "Outside right top"), ("out_right_mid", "Outside right middle"), ("out_right_bottom", "Outside right bottom"),
    ]),
    enum_def!("flex_flow", "LV_FLEX_FLOW_", [
        ("row", "Row"), ("column", "Column"), ("row_wrap", "Row wrap"), ("row_reverse", "Row reverse"),
        ("row_wrap_reverse", "Row wrap reverse"), ("column_wrap", "Column wrap"), ("column_reverse", "Column reverse"),
        ("column_wrap_reverse", "Column wrap reverse"),
    ]),
    enum_def!("flex_align", "LV_FLEX_ALIGN_", [
        ("start", "Start"), ("end", "End"), ("center", "Center"), ("space_evenly", "Space evenly"),
        ("space_around", "Space around"), ("space_between", "Space between"),
    ]),
    // `baseline` is not an LVGL value either: it is emulated with `ui_flex_baseline()`
    enum_def!("flex_cross", "LV_FLEX_ALIGN_", [
        ("start", "Start"), ("end", "End"), ("center", "Center"), ("baseline", "Text baseline"),
        ("space_evenly", "Space evenly"), ("space_around", "Space around"), ("space_between", "Space between"),
    ]),
    // `auto` is not an LVGL value: the emitter resolves it (see `emit::flex_track`)
    enum_def!("flex_track", "LV_FLEX_ALIGN_", [
        ("auto", "Auto (follow cross axis)"), ("start", "Start"), ("end", "End"), ("center", "Center"),
        ("space_evenly", "Space evenly"), ("space_around", "Space around"), ("space_between", "Space between"),
    ]),
    enum_def!("grid_align", "LV_GRID_ALIGN_", [
        ("start", "Start"), ("center", "Center"), ("end", "End"), ("stretch", "Stretch"),
        ("space_evenly", "Space evenly"), ("space_around", "Space around"), ("space_between", "Space between"),
    ]),
    enum_def!("layout_kind", "", [("none", "None"), ("flex", "Flex"), ("grid", "Grid")]),
    enum_def!("label_long_mode", "LV_LABEL_LONG_MODE_", [
        ("wrap", "Wrap"), ("dots", "Dots"), ("scroll", "Scroll"), ("scroll_circular", "Scroll circular"), ("clip", "Clip"),
    ]),
    enum_def!("text_align", "LV_TEXT_ALIGN_", [("auto", "Auto"), ("left", "Left"), ("center", "Center"), ("right", "Right")]),
    enum_def!("grad_dir", "LV_GRAD_DIR_", [("none", "None"), ("ver", "Vertical"), ("hor", "Horizontal")]),
    enum_def!("border_side", "LV_BORDER_SIDE_", [
        ("top", "Top"), ("bottom", "Bottom"), ("left", "Left"), ("right", "Right"),
    ]),
    enum_def!("text_decor", "LV_TEXT_DECOR_", [("underline", "Underline"), ("strikethrough", "Strikethrough")]),
    enum_def!("arc_mode", "LV_ARC_MODE_", [("normal", "Normal"), ("symmetrical", "Symmetrical"), ("reverse", "Reverse")]),
    enum_def!("bar_mode", "LV_BAR_MODE_", [("normal", "Normal"), ("symmetrical", "Symmetrical"), ("range", "Range")]),
    enum_def!("slider_mode", "LV_SLIDER_MODE_", [("normal", "Normal"), ("symmetrical", "Symmetrical"), ("range", "Range")]),
    enum_def!("bar_orientation", "LV_BAR_ORIENTATION_", [("auto", "Auto"), ("horizontal", "Horizontal"), ("vertical", "Vertical")]),
    enum_def!("slider_orientation", "LV_SLIDER_ORIENTATION_", [("auto", "Auto"), ("horizontal", "Horizontal"), ("vertical", "Vertical")]),
    enum_def!("switch_orientation", "LV_SWITCH_ORIENTATION_", [("auto", "Auto"), ("horizontal", "Horizontal"), ("vertical", "Vertical")]),
    enum_def!("dir", "LV_DIR_", [("top", "Top"), ("bottom", "Bottom"), ("left", "Left"), ("right", "Right")]),
    enum_def!("tile_dir", "LV_DIR_", [("hor", "Horizontal"), ("ver", "Vertical"), ("all", "All"), ("none", "None"), ("left", "Left"), ("right", "Right"), ("top", "Top"), ("bottom", "Bottom")]),
    enum_def!("chart_type", "LV_CHART_TYPE_", [("line", "Line"), ("curve", "Curve"), ("bar", "Bar"), ("stacked", "Stacked"), ("scatter", "Scatter")]),
    enum_def!("roller_mode", "LV_ROLLER_MODE_", [("normal", "Normal"), ("infinite", "Infinite")]),
    enum_def!("keyboard_mode", "LV_KEYBOARD_MODE_", [
        ("text_lower", "Text lower"), ("text_upper", "Text upper"), ("special", "Special"), ("number", "Number"),
    ]),
    enum_def!("scale_mode", "LV_SCALE_MODE_", [
        ("horizontal_top", "Horizontal top"), ("horizontal_bottom", "Horizontal bottom"),
        ("vertical_left", "Vertical left"), ("vertical_right", "Vertical right"),
        ("round_inner", "Round inner"), ("round_outer", "Round outer"),
    ]),
    enum_def!("image_align", "LV_IMAGE_ALIGN_", [
        ("default", "Default"), ("top_left", "Top left"), ("top_mid", "Top middle"), ("top_right", "Top right"),
        ("left_mid", "Left middle"), ("center", "Center"), ("right_mid", "Right middle"),
        ("bottom_left", "Bottom left"), ("bottom_mid", "Bottom middle"), ("bottom_right", "Bottom right"),
        ("stretch", "Stretch"), ("tile", "Tile"), ("contain", "Contain"), ("cover", "Cover"),
    ]),
    enum_def!("calendar_header", "", [("none", "None"), ("arrow", "Arrows"), ("dropdown", "Dropdowns")]),
    enum_def!("screen_anim", "LV_SCREEN_LOAD_ANIM_", [
        ("none", "None"), ("fade_in", "Fade in"), ("fade_out", "Fade out"),
        ("over_left", "Over left"), ("over_right", "Over right"), ("over_top", "Over top"), ("over_bottom", "Over bottom"),
        ("move_left", "Move left"), ("move_right", "Move right"), ("move_top", "Move top"), ("move_bottom", "Move bottom"),
        ("out_left", "Out left"), ("out_right", "Out right"), ("out_top", "Out top"), ("out_bottom", "Out bottom"),
    ]),
    enum_def!("event", "LV_EVENT_", [
        ("clicked", "Clicked"), ("pressed", "Pressed"), ("pressing", "Pressing"), ("released", "Released"),
        ("short_clicked", "Short clicked"), ("double_clicked", "Double clicked"), ("triple_clicked", "Triple clicked"),
        ("long_pressed", "Long pressed"), ("long_pressed_repeat", "Long pressed (repeat)"),
        ("value_changed", "Value changed"), ("focused", "Focused"), ("defocused", "Defocused"),
        ("screen_load_start", "Screen load start"), ("screen_loaded", "Screen loaded"),
        ("screen_unload_start", "Screen unload start"), ("screen_unloaded", "Screen unloaded"),
        ("scroll_begin", "Scroll begin"), ("scroll_end", "Scroll end"), ("scroll", "Scroll"),
        ("gesture", "Gesture"), ("ready", "Ready"), ("cancel", "Cancel"), ("key", "Key"), ("leave", "Leave"),
        ("hover_over", "Hover over"), ("hover_leave", "Hover leave"),
    ]),
    enum_def!("easing", "lv_anim_path_", [
        ("linear", "Linear"), ("ease_in", "Ease in"), ("ease_out", "Ease out"), ("ease_in_out", "Ease in-out"),
        ("overshoot", "Overshoot"), ("bounce", "Bounce"), ("step", "Step"),
    ]),
    enum_def!("anim_prop", "", [
        ("x", "X position"), ("y", "Y position"), ("width", "Width"), ("height", "Height"), ("opacity", "Opacity"),
        ("rotation", "Rotation"), ("scale", "Scale"), ("value", "Value (arc / slider / bar)"),
    ]),
    enum_def!("state", "LV_STATE_", [
        ("default", "Default"), ("alt", "Alt"), ("checked", "Checked"), ("focused", "Focused"),
        ("focus_key", "Focus (key)"), ("edited", "Edited"), ("hovered", "Hovered"), ("pressed", "Pressed"),
        ("scrolled", "Scrolled"), ("disabled", "Disabled"), ("user_1", "User 1"), ("user_2", "User 2"),
        ("user_3", "User 3"), ("user_4", "User 4"),
    ]),
    enum_def!("flag", "LV_OBJ_FLAG_", [
        ("hidden", "Hidden"), ("clickable", "Clickable"), ("click_focusable", "Click focusable"),
        ("checkable", "Checkable"), ("scrollable", "Scrollable"), ("scroll_elastic", "Scroll elastic"),
        ("scroll_momentum", "Scroll momentum"), ("scroll_one", "Scroll one"), ("scroll_chain", "Scroll chain"),
        ("scroll_on_focus", "Scroll on focus"), ("scroll_with_arrow", "Scroll with arrow"),
        ("snappable", "Snappable"), ("press_lock", "Press lock"), ("event_bubble", "Event bubble"),
        ("gesture_bubble", "Gesture bubble"), ("adv_hittest", "Advanced hit test"),
        ("ignore_layout", "Ignore layout"), ("floating", "Floating"), ("overflow_visible", "Overflow visible"),
    ]),
    enum_def!("variable_kind", "", [("int", "Integer"), ("float", "Float"), ("string", "String")]),
    enum_def!("bind_prop", "", [("text", "Label text"), ("value", "Value (slider, arc, roller, dropdown)"), ("checked", "Checked state"), ("hidden_if_eq", "Hide when variable equals…")]),
];

pub fn enum_def(name: &str) -> Option<&'static EnumDef> {
    ENUMS.iter().find(|e| e.name == name)
}

pub const PARTS: &[(&str, &str)] = &[
    ("main", "Main"),
    ("scrollbar", "Scrollbar"),
    ("indicator", "Indicator"),
    ("knob", "Knob"),
    ("selected", "Selected"),
    ("items", "Items"),
    ("cursor", "Cursor"),
    ("list", "List"),
    ("list_selected", "List selected"),
];

pub const BUILTIN_FONTS: &[&str] = &[
    "montserrat_8", "montserrat_10", "montserrat_12", "montserrat_14", "montserrat_16", "montserrat_18",
    "montserrat_20", "montserrat_22", "montserrat_24", "montserrat_26", "montserrat_28", "montserrat_30",
    "montserrat_32", "montserrat_34", "montserrat_36", "montserrat_38", "montserrat_40", "montserrat_42",
    "montserrat_44", "montserrat_46", "montserrat_48", "montserrat_28_compressed", "unscii_8", "unscii_16",
];

// ---------------------------------------------------------------------------------------------
// Style properties
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct StylePropDef {
    pub key: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    pub kind: PropKind,
    pub default: &'static str,
}

impl StylePropDef {
    pub fn default_value(&self) -> Value {
        serde_json::from_str(self.default).unwrap_or(Value::Null)
    }
}

fn sp(key: &'static str, label: &'static str, group: &'static str, kind: PropKind, default: &'static str) -> StylePropDef {
    StylePropDef { key, label, group, kind, default }
}
fn spi(key: &'static str, label: &'static str, group: &'static str, min: i64, max: i64, default: &'static str) -> StylePropDef {
    sp(key, label, group, PropKind::Int { min, max }, default)
}
fn spo(key: &'static str, label: &'static str, group: &'static str) -> StylePropDef {
    // Opacity is shown in 0..255 like LVGL.
    sp(key, label, group, PropKind::Int { min: 0, max: 255 }, "255")
}

pub fn style_props() -> &'static [StylePropDef] {
    static S: OnceLock<Vec<StylePropDef>> = OnceLock::new();
    S.get_or_init(|| {
        use PropKind::*;
        vec![
            // Background
            sp("bg_color", "Color", "Background", Color, "\"#FFFFFF\""),
            spo("bg_opa", "Opacity", "Background"),
            sp("bg_grad_dir", "Gradient", "Background", Enum("grad_dir"), "\"none\""),
            sp("bg_grad_color", "Gradient color", "Background", Color, "\"#000000\""),
            spi("bg_main_stop", "Main stop", "Background", 0, 255, "0"),
            spi("bg_grad_stop", "Gradient stop", "Background", 0, 255, "255"),
            sp("bg_image_src", "Image", "Background", Image, "\"\""),
            spo("bg_image_opa", "Image opacity", "Background"),
            sp("bg_image_recolor", "Image recolor", "Background", Color, "\"#000000\""),
            spo("bg_image_recolor_opa", "Recolor opacity", "Background"),
            // Border
            spi("border_width", "Width", "Border", 0, 512, "0"),
            sp("border_color", "Color", "Border", Color, "\"#000000\""),
            spo("border_opa", "Opacity", "Border"),
            sp("border_side", "Sides", "Border", Flags("border_side"), "[\"top\",\"bottom\",\"left\",\"right\"]"),
            sp("border_post", "Draw on top", "Border", Bool, "false"),
            // Outline
            spi("outline_width", "Width", "Outline", 0, 512, "0"),
            sp("outline_color", "Color", "Outline", Color, "\"#000000\""),
            spo("outline_opa", "Opacity", "Outline"),
            spi("outline_pad", "Padding", "Outline", -512, 512, "0"),
            // Shadow
            spi("shadow_width", "Width", "Shadow", 0, 512, "0"),
            spi("shadow_offset_x", "Offset X", "Shadow", -512, 512, "0"),
            spi("shadow_offset_y", "Offset Y", "Shadow", -512, 512, "0"),
            spi("shadow_spread", "Spread", "Shadow", -512, 512, "0"),
            sp("shadow_color", "Color", "Shadow", Color, "\"#000000\""),
            spo("shadow_opa", "Opacity", "Shadow"),
            // Shape
            spi("radius", "Radius", "Shape", 0, 32767, "0"),
            sp("clip_corner", "Clip corners", "Shape", Bool, "false"),
            // Padding
            spi("pad_top", "Top", "Padding", -2000, 2000, "0"),
            spi("pad_bottom", "Bottom", "Padding", -2000, 2000, "0"),
            spi("pad_left", "Left", "Padding", -2000, 2000, "0"),
            spi("pad_right", "Right", "Padding", -2000, 2000, "0"),
            spi("pad_row", "Row gap", "Padding", -2000, 2000, "0"),
            spi("pad_column", "Column gap", "Padding", -2000, 2000, "0"),
            // Margin
            spi("margin_top", "Top", "Margin", -2000, 2000, "0"),
            spi("margin_bottom", "Bottom", "Margin", -2000, 2000, "0"),
            spi("margin_left", "Left", "Margin", -2000, 2000, "0"),
            spi("margin_right", "Right", "Margin", -2000, 2000, "0"),
            // Size limits
            spi("width", "Width (part)", "Size", 0, 4000, "0"),
            spi("height", "Height (part)", "Size", 0, 4000, "0"),
            spi("min_width", "Min width", "Size", 0, 4000, "0"),
            spi("max_width", "Max width", "Size", 0, 4000, "4000"),
            spi("min_height", "Min height", "Size", 0, 4000, "0"),
            spi("max_height", "Max height", "Size", 0, 4000, "4000"),
            // Text
            sp("text_color", "Color", "Text", Color, "\"#000000\""),
            spo("text_opa", "Opacity", "Text"),
            sp("text_font", "Font", "Text", Font, "\"montserrat_14\""),
            spi("text_letter_space", "Letter spacing", "Text", -100, 100, "0"),
            spi("text_line_space", "Line spacing", "Text", -100, 200, "0"),
            sp("text_align", "Alignment", "Text", Enum("text_align"), "\"auto\""),
            sp("text_decor", "Decoration", "Text", Flags("text_decor"), "[]"),
            // Arc
            spi("arc_width", "Width", "Arc", 0, 512, "0"),
            sp("arc_color", "Color", "Arc", Color, "\"#000000\""),
            spo("arc_opa", "Opacity", "Arc"),
            sp("arc_rounded", "Rounded ends", "Arc", Bool, "false"),
            // Line
            spi("line_width", "Width", "Line", 0, 512, "0"),
            sp("line_color", "Color", "Line", Color, "\"#000000\""),
            spo("line_opa", "Opacity", "Line"),
            sp("line_rounded", "Rounded ends", "Line", Bool, "false"),
            spi("line_dash_width", "Dash width", "Line", 0, 512, "0"),
            spi("line_dash_gap", "Dash gap", "Line", 0, 512, "0"),
            // Image
            spo("image_opa", "Opacity", "Image"),
            sp("image_recolor", "Recolor", "Image", Color, "\"#000000\""),
            spo("image_recolor_opa", "Recolor opacity", "Image"),
            // Transform
            spo("opa", "Opacity", "Transform"),
            sp("transform_rotation", "Rotation (°)", "Transform", Float { min: -3600.0, max: 3600.0 }, "0"),
            spi("transform_scale_x", "Scale X (%)", "Transform", 1, 1000, "100"),
            spi("transform_scale_y", "Scale Y (%)", "Transform", 1, 1000, "100"),
            spi("transform_pivot_x", "Pivot X", "Transform", -4000, 4000, "0"),
            spi("transform_pivot_y", "Pivot Y", "Transform", -4000, 4000, "0"),
            spi("translate_x", "Translate X", "Transform", -4000, 4000, "0"),
            spi("translate_y", "Translate Y", "Transform", -4000, 4000, "0"),
        ]
    })
}

pub fn style_prop(key: &str) -> Option<&'static StylePropDef> {
    style_props().iter().find(|p| p.key == key)
}

pub const STYLE_GROUPS: &[&str] = &[
    "Background", "Border", "Outline", "Shadow", "Shape", "Padding", "Margin", "Size", "Text", "Arc", "Line", "Image",
    "Transform",
];

// ---------------------------------------------------------------------------------------------
// Widgets
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct WidgetDef {
    pub kind: &'static str,
    pub label: &'static str,
    pub category: &'static str,
    /// Short glyph shown in the palette / tree.
    pub glyph: &'static str,
    pub description: &'static str,
    pub parts: &'static [&'static str],
    pub props: Vec<PropDef>,
    pub default_w: i32,
    pub default_h: i32,
    pub container: bool,
    /// If set, only these child kinds can be added.
    pub child_kinds: Option<&'static [&'static str]>,
    /// Only valid below this kind (e.g. `tab` below `tabview`).
    pub only_in: Option<&'static str>,
    /// Children that are created together with the widget.
    pub default_children: &'static [&'static str],
    /// Flags that are *off* by default for this widget in LVGL.
    pub flags_off: &'static [&'static str],
    /// Flags that are *on* by default for this widget in LVGL (beyond the generic object ones).
    pub flags_on: &'static [&'static str],
    pub states: &'static [&'static str],
}

impl WidgetDef {
    pub fn prop(&self, key: &str) -> Option<&PropDef> {
        self.props.iter().find(|p| p.key == key)
    }
}

pub const BASE_FLAGS_ON: &[&str] = &["clickable", "click_focusable", "scrollable", "scroll_elastic", "scroll_momentum", "scroll_chain", "scroll_with_arrow", "snappable", "press_lock", "gesture_bubble", "scroll_on_focus"];

pub fn widget_defs() -> &'static [WidgetDef] {
    static W: OnceLock<Vec<WidgetDef>> = OnceLock::new();
    W.get_or_init(build_widgets)
}

/// The size LVGL gives a freshly created widget at the default 130 dpi. Only used by the editor to
/// centre a widget on the drop position; the exported code never sets these sizes.
pub fn nominal_size(kind: &str) -> (i32, i32) {
    match kind {
        "container" => (130, 130),
        "label" => (29, 16),
        "button" => (32, 20),
        "switch" => (52, 30),
        "checkbox" => (105, 20),
        "slider" | "bar" => (260, 13),
        "dropdown" | "spinbox" => (130, 40),
        "roller" => (100, 130),
        "textarea" | "buttonmatrix" => (260, 130),
        "keyboard" => (480, 160),
        "arc" | "spinner" | "scale" | "qrcode" => (130, 130),
        "led" => (26, 26),
        "chart" => (480, 260),
        "table" => (133, 51),
        "calendar" => (195, 195),
        "list" => (195, 260),
        "tabview" | "tileview" => (480, 320),
        "msgbox" => (260, 24),
        _ => (40, 24),
    }
}

/// Whether the editor should offer property `key` of a `kind` widget given its current props.
/// Some properties only mean something in one mode of the widget (LVGL ignores them otherwise).
pub fn prop_visible(kind: &str, key: &str, props: &std::collections::BTreeMap<String, Value>) -> bool {
    let mode = props.get("mode").and_then(|v| v.as_str()).unwrap_or("normal");
    match (kind, key) {
        // the second knob / start of the filled range only exists in range mode
        ("bar", "start_value") | ("slider", "left_value") => mode == "range",
        _ => true,
    }
}

pub fn widget_def(kind: &str) -> Option<&'static WidgetDef> {
    widget_defs().iter().find(|w| w.kind == kind)
}

fn build_widgets() -> Vec<WidgetDef> {
    use PropKind::*;
    const MAIN: &[&str] = &["main", "scrollbar"];
    let base = |kind, label, category, glyph, description, parts, props, w, h| WidgetDef {
        kind,
        label,
        category,
        glyph,
        description,
        parts,
        props,
        default_w: w,
        default_h: h,
        container: false,
        child_kinds: None,
        only_in: None,
        default_children: &[],
        flags_off: &[],
        flags_on: &[],
        states: &["checked", "disabled", "focused", "pressed"],
    };
    let mut v: Vec<WidgetDef> = Vec::new();

    v.push(WidgetDef {
        container: true,
        states: &[],
        ..base("screen", "Screen", "Hidden", "▭", "A full display screen.", MAIN, vec![], 0, 0)
    });
    v.push(WidgetDef {
        container: true,
        ..base("container", "Container", "Basic", "▢", "A plain object. Use it to group and layout other widgets.", MAIN, vec![], 130, 130)
    });
    v.push(WidgetDef {
        flags_off: &["clickable", "scrollable"],
        ..base("label", "Label", "Basic", "T", "Static or dynamic text.", &["main", "scrollbar", "selected"], vec![
            multi("text", "Text", "\"Text\"", "Label"),
            en("long_mode", "Long mode", "label_long_mode", "\"wrap\"", "Label"),
        ], 0, 0)
    });
    v.push(WidgetDef {
        container: true,
        flags_off: &["scroll_on_focus"],
        ..base("button", "Button", "Basic", "▬", "A clickable button. Add a label as a child.", MAIN, vec![], 0, 0)
    });
    v.push(WidgetDef {
        flags_off: &["clickable", "scrollable"],
        ..base("image", "Image", "Basic", "▨", "Displays an image asset or a symbol.", MAIN, vec![
            pd("src", "Source", Image, "\"\"", "Image"),
            helped(int("scale", "Scale", 1, 4096, "256", "Image"), "256 = 100 %. For a size in pixels, set the width and height of the image asset."),
            pd("rotation", "Rotation (°)", Float { min: -360.0, max: 360.0 }, "0", "Image"),
            boolean("antialias", "Anti-alias", "true", "Image"),
            en("inner_align", "Inner align", "image_align", "\"center\"", "Image"),
        ], 0, 0)
    });
    v.push(WidgetDef {
        flags_off: &["clickable", "scrollable"],
        ..base("line", "Line", "Basic", "╱", "A poly-line through a list of points.", MAIN, vec![
            pd("points", "Points", Json, "[[0,0],[60,40],[120,0]]", "Line"),
            boolean("y_invert", "Invert Y", "false", "Line"),
        ], 0, 0)
    });
    v.push(base("switch", "Switch", "Input", "◐", "On / off toggle.", &["main", "indicator", "knob"], vec![
        en("orientation", "Orientation", "switch_orientation", "\"auto\"", "Switch"),
    ], 0, 0));
    v.push(base("checkbox", "Checkbox", "Input", "☑", "A checkbox with a label.", &["main", "indicator"], vec![
        text("text", "Text", "\"Check box\"", "Checkbox"),
    ], 0, 0));
    v.push(base("slider", "Slider", "Input", "━", "Pick a value by dragging a knob.", &["main", "indicator", "knob"], vec![
        int("value", "Value", -100000, 100000, "0", "Slider"),
        int("left_value", "Left value", -100000, 100000, "0", "Slider"),
        int("min", "Minimum", -100000, 100000, "0", "Slider"),
        int("max", "Maximum", -100000, 100000, "100", "Slider"),
        en("mode", "Mode", "slider_mode", "\"normal\"", "Slider"),
        en("orientation", "Orientation", "slider_orientation", "\"auto\"", "Slider"),
    ], 0, 0));
    v.push(base("dropdown", "Dropdown", "Input", "▾", "Pick one entry from a drop-down list.", &["main", "indicator", "list", "list_selected"], vec![
        multi("options", "Options", "\"Option 1\\nOption 2\\nOption 3\"", "Dropdown"),
        int("selected", "Selected index", 0, 1000, "0", "Dropdown"),
        text("text", "Fixed text", "\"\"", "Dropdown"),
        en("dir", "Open direction", "dir", "\"bottom\"", "Dropdown"),
        boolean("highlight", "Highlight selected", "true", "Dropdown"),
    ], 0, 0));
    v.push(base("roller", "Roller", "Input", "☰", "Scrolling list with the selected row in the middle.", &["main", "selected"], vec![
        multi("options", "Options (one per line)", "\"Option 1\\nOption 2\\nOption 3\\nOption 4\\nOption 5\"", "Roller"),
        int("selected", "Selected index", 0, 1000, "0", "Roller"),
        en("mode", "Mode", "roller_mode", "\"normal\"", "Roller"),
        helped(int("visible_rows", "Visible rows", 0, 20, "0", "Roller"), "0 = LVGL default (height decides)"),
    ], 0, 0));
    v.push(base("textarea", "Text area", "Input", "⌨", "Multi- or single-line text input.", &["main", "scrollbar", "selected", "cursor"], vec![
        multi("text", "Text", "\"\"", "Text area"),
        text("placeholder", "Placeholder", "\"\"", "Text area"),
        boolean("one_line", "One line", "false", "Text area"),
        boolean("password", "Password mode", "false", "Text area"),
        int("max_length", "Max length", 0, 10000, "0", "Text area"),
        text("accepted_chars", "Accepted characters", "\"\"", "Text area"),
    ], 0, 0));
    v.push(base("spinbox", "Spinbox", "Input", "±", "Numeric input with increment / decrement.", &["main", "selected", "cursor"], vec![
        int("value", "Value", -1000000, 1000000, "0", "Spinbox"),
        int("min", "Minimum", -1000000, 1000000, "-99999", "Spinbox"),
        int("max", "Maximum", -1000000, 1000000, "99999", "Spinbox"),
        int("digits", "Digits", 1, 10, "5", "Spinbox"),
        int("separator", "Separator pos.", 0, 10, "0", "Spinbox"),
        int("step", "Step", 1, 1000000, "1", "Spinbox"),
    ], 0, 0));
    v.push(base("keyboard", "Keyboard", "Input", "⌗", "On-screen keyboard.", &["main", "items"], vec![
        en("mode", "Mode", "keyboard_mode", "\"text_lower\"", "Keyboard"),
        pd("textarea", "Linked text area", Widget, "\"\"", "Keyboard"),
    ], 0, 0));
    v.push(base("buttonmatrix", "Button matrix", "Input", "▦", "A grid of buttons from a text map.", &["main", "items"], vec![
        multi("map", "Map (rows = lines, buttons = words)", "\"Btn1 Btn2 Btn3\\nBtn4 Btn5\"", "Button matrix"),
        boolean("one_checked", "Only one checked", "false", "Button matrix"),
        helped(int("checked", "Initially checked", -1, 99, "-1", "Button matrix"), "Index of the button that starts checked, -1 for none. Makes every button checkable."),
    ], 0, 0));
    v.push(base("arc", "Arc", "Display", "◠", "A circular slider / gauge.", &["main", "indicator", "knob"], vec![
        int("value", "Value", -100000, 100000, "50", "Arc"),
        int("min", "Minimum", -100000, 100000, "0", "Arc"),
        int("max", "Maximum", -100000, 100000, "100", "Arc"),
        int("bg_start", "Start angle", 0, 360, "135", "Arc"),
        int("bg_end", "End angle", 0, 360, "45", "Arc"),
        int("rotation", "Rotation", 0, 360, "0", "Arc"),
        en("mode", "Mode", "arc_mode", "\"normal\"", "Arc"),
        helped(boolean("display_only", "Display only", "false", "Arc"), "Gauge use: hides the knob and ignores touch, so the arc cannot be dragged."),
        helped(boolean("show_indicator", "Show indicator", "true", "Arc"), "Turn off to draw only the background track (e.g. colored zone rings)."),
    ], 0, 0));
    v.push(base("bar", "Bar", "Display", "▰", "A progress bar.", &["main", "indicator"], vec![
        int("value", "Value", -100000, 100000, "0", "Bar"),
        int("start_value", "Start value", -100000, 100000, "0", "Bar"),
        int("min", "Minimum", -100000, 100000, "0", "Bar"),
        int("max", "Maximum", -100000, 100000, "100", "Bar"),
        en("mode", "Mode", "bar_mode", "\"normal\"", "Bar"),
        en("orientation", "Orientation", "bar_orientation", "\"auto\"", "Bar"),
    ], 0, 0));
    v.push(base("led", "LED", "Display", "●", "A status LED.", &["main"], vec![
        pd("led_color", "LED color", Color, "\"#2196F3\"", "LED"),
        int("brightness", "Brightness", 0, 255, "255", "LED"),
        boolean("on", "On", "true", "LED"),
    ], 0, 0));
    v.push(base("spinner", "Spinner", "Display", "◌", "A spinning arc for loading states.", &["main", "indicator"], vec![
        int("duration", "Spin time (ms)", 100, 20000, "1000", "Spinner"),
        helped(int("arc_length", "Arc sweep", 180, 360, "200", "Spinner"), "LVGL 9: the arc grows and shrinks around this value. Below 180 LVGL's own animation glitches (the arc snaps to a full ring), so 180 is the minimum."),
    ], 0, 0));
    v.push(base("scale", "Scale", "Display", "⏲", "Ruler / gauge scale with ticks and labels.", &["main", "indicator", "items"], vec![
        en("mode", "Mode", "scale_mode", "\"horizontal_bottom\"", "Scale"),
        int("min", "Minimum", -100000, 100000, "0", "Scale"),
        int("max", "Maximum", -100000, 100000, "100", "Scale"),
        int("tick_count", "Tick count", 2, 200, "11", "Scale"),
        int("major_every", "Major tick every", 1, 100, "5", "Scale"),
        boolean("show_labels", "Show labels", "true", "Scale"),
        int("angle_range", "Angle range (round)", 1, 360, "270", "Scale"),
        int("rotation", "Rotation (round)", 0, 360, "135", "Scale"),
    ], 0, 0));
    v.push(base("chart", "Chart", "Display", "📈", "Line, bar or scatter chart.", &["main", "indicator", "items", "cursor"], vec![
        en("type", "Type", "chart_type", "\"line\"", "Chart"),
        int("point_count", "Point count", 2, 1000, "10", "Chart"),
        helped(boolean("show_points", "Point markers", "true", "Chart"), "The dot LVGL draws on every data point of line / curve charts."),
        int("y_min", "Y minimum", -100000, 100000, "0", "Chart"),
        int("y_max", "Y maximum", -100000, 100000, "100", "Chart"),
        int("h_div", "H. grid lines", 0, 50, "3", "Chart"),
        int("v_div", "V. grid lines", 0, 50, "5", "Chart"),
        helped(pd("series", "Series", Json, "[{\"name\":\"Series 1\",\"color\":\"#2196F3\",\"values\":[10,40,25,60,45,80,55,70,30,50]}]", "Chart"), "List of series with name, color and values. (LVGL starts with none; one sample series is added so the chart is not empty.)"),
    ], 0, 0));
    v.push(base("table", "Table", "Display", "▤", "A table of text cells.", &["main", "items"], vec![
        int("rows", "Rows", 1, 100, "1", "Table"),
        int("cols", "Columns", 1, 20, "1", "Table"),
        int("col_width", "Column width", 10, 2000, "130", "Table"),
        helped(pd("cells", "Cells", Json, "[[\"\"]]", "Table"), "Row-major list of strings."),
    ], 0, 0));
    v.push(base("qrcode", "QR code", "Display", "▣", "Renders a QR code from text.", &["main"], vec![
        text("data", "Data", "\"https://lvgl.io\"", "QR code"),
        int("size", "Size", 20, 1000, "130", "QR code"),
        color("dark_color", "Dark color", "\"#000000\"", "QR code"),
        color("light_color", "Light color", "\"#FFFFFF\"", "QR code"),
    ], 0, 0));
    v.push(base("calendar", "Calendar", "Display", "▥", "Month view calendar.", &["main", "items"], vec![
        int("today_year", "Today year", 1970, 2100, "2025", "Calendar"),
        int("today_month", "Today month", 1, 12, "6", "Calendar"),
        int("today_day", "Today day", 1, 31, "15", "Calendar"),
        int("shown_year", "Shown year", 1970, 2100, "2025", "Calendar"),
        int("shown_month", "Shown month", 1, 12, "6", "Calendar"),
        en("header", "Header", "calendar_header", "\"arrow\"", "Calendar"),
    ], 0, 0));
    v.push(WidgetDef {
        container: true,
        child_kinds: Some(&["list_button", "list_text"]),
        default_children: &["list_text", "list_button", "list_button", "list_button"],
        ..base("list", "List", "Containers", "≡", "A vertical list of text and buttons.", &["main", "scrollbar"], vec![], 0, 0)
    });
    v.push(WidgetDef {
        only_in: Some("list"),
        flags_off: &[],
        ..base("list_button", "List button", "Hidden", "▭", "A button inside a list.", &["main"], vec![
            text("text", "Text", "\"Item\"", "List button"),
            pd("icon", "Icon", Image, "\"\"", "List button"),
        ], 0, 0)
    });
    v.push(WidgetDef {
        only_in: Some("list"),
        ..base("list_text", "List heading", "Hidden", "T", "A heading inside a list.", &["main"], vec![
            text("text", "Text", "\"Heading\"", "List heading"),
        ], 0, 0)
    });
    v.push(WidgetDef {
        container: true,
        child_kinds: Some(&["tab"]),
        default_children: &["tab", "tab", "tab"],
        states: &[],
        ..base("tabview", "Tab view", "Containers", "▤", "Tabs with swipeable pages.", &["main", "scrollbar"], vec![
            en("tab_position", "Tab bar position", "dir", "\"top\"", "Tab view"),
            int("tab_size", "Tab bar size", 10, 400, "65", "Tab view"),
            int("active_tab", "Tab shown at start", 0, 50, "0", "Tab view"),
        ], 0, 0)
    });
    v.push(WidgetDef {
        container: true,
        only_in: Some("tabview"),
        states: &[],
        ..base("tab", "Tab", "Hidden", "▭", "A page of a tab view.", MAIN, vec![
            text("title", "Title", "\"Tab\"", "Tab"),
        ], 0, 0)
    });
    v.push(WidgetDef {
        container: true,
        child_kinds: Some(&["tile"]),
        default_children: &["tile", "tile"],
        states: &[],
        ..base("tileview", "Tile view", "Containers", "▦", "Swipeable tiles on a grid.", MAIN, vec![
            int("active_tile", "Tile shown at start", 0, 100, "0", "Tile view"),
        ], 0, 0)
    });
    v.push(WidgetDef {
        container: true,
        only_in: Some("tileview"),
        states: &[],
        ..base("tile", "Tile", "Hidden", "▭", "A tile in a tile view.", MAIN, vec![
            int("col", "Column", 0, 20, "0", "Tile"),
            int("row", "Row", 0, 20, "0", "Tile"),
            en("dir", "Allowed swipe direction", "tile_dir", "\"all\"", "Tile"),
        ], 0, 0)
    });
    v.push(base("msgbox", "Message box", "Containers", "▣", "A dialog with title, text and buttons.", &["main", "items"], vec![
        text("title", "Title", "\"\"", "Message box"),
        multi("text", "Text", "\"\"", "Message box"),
        multi("buttons", "Footer buttons (one per line)", "\"\"", "Message box"),
        boolean("close_button", "Close button", "false", "Message box"),
    ], 0, 0));
    v
}

pub fn widget_categories() -> Vec<(&'static str, Vec<&'static WidgetDef>)> {
    let order = ["Basic", "Input", "Display", "Containers"];
    order
        .iter()
        .map(|c| (*c, widget_defs().iter().filter(|w| w.category == *c).collect::<Vec<_>>()))
        .collect()
}

/// A ready-made configuration of a widget kind that shows up in the palette.
pub struct Preset {
    pub id: &'static str,
    pub label: &'static str,
    pub base: &'static str,
    pub category: &'static str,
    pub description: &'static str,
}

pub const PRESETS: &[Preset] = &[Preset {
    id: "layout_box",
    label: "Layout box",
    base: "container",
    category: "Containers",
    description: "An invisible container (no background, border or padding) that only arranges its children in a row.",
}];

pub fn preset(id: &str) -> Option<&'static Preset> {
    PRESETS.iter().find(|p| p.id == id)
}

/// The widget kind behind a palette entry (`layout_box` -> `container`).
pub fn base_kind(id: &str) -> &str {
    preset(id).map(|p| p.base).unwrap_or(id)
}

/// Can `child` be added below `parent`?
pub fn can_contain(parent: &str, child: &str) -> bool {
    let child = base_kind(child);
    let (Some(p), Some(c)) = (widget_def(parent), widget_def(child)) else { return false };
    if c.kind == "screen" {
        return false;
    }
    if let Some(only) = c.only_in {
        return only == p.kind;
    }
    if let Some(kinds) = p.child_kinds {
        return kinds.contains(&child);
    }
    p.container
}

// ---------------------------------------------------------------------------------------------
// Actions
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct ActionDef {
    pub kind: &'static str,
    pub label: &'static str,
    pub args: Vec<PropDef>,
}

pub fn actions() -> &'static [ActionDef] {
    static A: OnceLock<Vec<ActionDef>> = OnceLock::new();
    A.get_or_init(|| {
        use PropKind::*;
        let target = || pd("target", "Target widget", Widget, "\"\"", "");
        vec![
            ActionDef {
                kind: "change_screen",
                label: "Change screen",
                args: vec![
                    pd("screen", "Screen", Screen, "\"\"", ""),
                    en("anim", "Animation", "screen_anim", "\"fade_in\"", ""),
                    int("time", "Duration (ms)", 0, 10000, "300", ""),
                    int("delay", "Delay (ms)", 0, 10000, "0", ""),
                ],
            },
            ActionDef { kind: "set_text", label: "Set text", args: vec![target(), multi("text", "Text", "\"\"", "")] },
            ActionDef { kind: "set_value", label: "Set value", args: vec![target(), int("value", "Value", -100000, 100000, "0", ""), boolean("animate", "Animate", "false", "")] },
            ActionDef { kind: "show", label: "Show widget", args: vec![target()] },
            ActionDef { kind: "hide", label: "Hide widget", args: vec![target()] },
            ActionDef { kind: "toggle_visibility", label: "Toggle visibility", args: vec![target()] },
            ActionDef { kind: "add_state", label: "Add state", args: vec![target(), en("state", "State", "state", "\"checked\"", "")] },
            ActionDef { kind: "clear_state", label: "Clear state", args: vec![target(), en("state", "State", "state", "\"checked\"", "")] },
            ActionDef { kind: "toggle_state", label: "Toggle state", args: vec![target(), en("state", "State", "state", "\"checked\"", "")] },
            ActionDef { kind: "add_flag", label: "Add flag", args: vec![target(), en("flag", "Flag", "flag", "\"hidden\"", "")] },
            ActionDef { kind: "clear_flag", label: "Clear flag", args: vec![target(), en("flag", "Flag", "flag", "\"hidden\"", "")] },
            ActionDef { kind: "set_variable", label: "Set variable", args: vec![pd("variable", "Variable", Variable, "\"\"", ""), text("value", "Value", "\"0\"", "")] },
            ActionDef { kind: "increment_variable", label: "Increment variable", args: vec![pd("variable", "Variable", Variable, "\"\"", ""), pd("delta", "Delta", PropKind::Float { min: -100000.0, max: 100000.0 }, "1", "")] },
            ActionDef { kind: "play_animation", label: "Play animation", args: vec![pd("animation", "Animation", Animation, "\"\"", "")] },
            ActionDef { kind: "call_function", label: "Call C function", args: vec![text("name", "Function name", "\"my_handler\"", "")] },
        ]
    })
}

pub fn action_def(kind: &str) -> Option<&'static ActionDef> {
    actions().iter().find(|a| a.kind == kind)
}

// ---------------------------------------------------------------------------------------------
// Introspection helpers (MCP / docs)
// ---------------------------------------------------------------------------------------------

fn kind_json(k: &PropKind) -> Value {
    match k {
        PropKind::Int { min, max } => json!({"type":"integer","min":min,"max":max}),
        PropKind::Float { min, max } => json!({"type":"number","min":min,"max":max}),
        PropKind::Bool => json!({"type":"boolean"}),
        PropKind::Text => json!({"type":"string"}),
        PropKind::Multiline => json!({"type":"string","multiline":true}),
        PropKind::Color => json!({"type":"color","format":"#RRGGBB"}),
        PropKind::Enum(e) => json!({"type":"enum","values": enum_def(e).map(|d| d.items.iter().map(|(v,_)| *v).collect::<Vec<_>>()).unwrap_or_default()}),
        PropKind::Flags(e) => json!({"type":"flags","values": enum_def(e).map(|d| d.items.iter().map(|(v,_)| *v).collect::<Vec<_>>()).unwrap_or_default()}),
        PropKind::Image => json!({"type":"image","help":"asset name or a symbol glyph"}),
        PropKind::Font => json!({"type":"font","values": BUILTIN_FONTS, "help":"or ttf:<asset>:<px>"}),
        PropKind::Screen => json!({"type":"screen-name"}),
        PropKind::Widget => json!({"type":"widget-name"}),
        PropKind::Variable => json!({"type":"variable-name"}),
        PropKind::Animation => json!({"type":"animation-name"}),
        PropKind::Json => json!({"type":"json"}),
    }
}

pub fn prop_def_json(p: &PropDef) -> Value {
    let mut v = kind_json(&p.kind);
    v["key"] = json!(p.key);
    v["label"] = json!(p.label);
    v["default"] = p.default_value();
    if !p.help.is_empty() {
        v["help"] = json!(p.help);
    }
    v
}

/// Machine readable description of every widget type (used by the MCP `list_widget_types` tool).
pub fn catalog_json() -> Value {
    let widgets: Vec<Value> = widget_defs()
        .iter()
        .map(|w| {
            json!({
                "kind": w.kind,
                "label": w.label,
                "category": w.category,
                "description": w.description,
                "container": w.container,
                "child_kinds": w.child_kinds,
                "only_in": w.only_in,
                "parts": w.parts,
                "states": w.states,
                "default_size": [w.default_w, w.default_h],
                "props": w.props.iter().map(prop_def_json).collect::<Vec<_>>(),
            })
        })
        .collect();
    let styles: Vec<Value> = style_props()
        .iter()
        .map(|p| {
            let mut v = kind_json(&p.kind);
            v["key"] = json!(p.key);
            v["group"] = json!(p.group);
            v["default"] = p.default_value();
            v
        })
        .collect();
    let enums: serde_json::Map<String, Value> = ENUMS
        .iter()
        .map(|e| (e.name.to_string(), json!(e.items.iter().map(|(v, _)| *v).collect::<Vec<_>>())))
        .collect();
    let acts: Vec<Value> = actions()
        .iter()
        .map(|a| json!({"kind": a.kind, "label": a.label, "args": a.args.iter().map(prop_def_json).collect::<Vec<_>>()}))
        .collect();
    json!({
        "widgets": widgets,
        "style_properties": styles,
        "style_selector": "part[:state[+state]] e.g. `main`, `indicator:checked`, `knob:pressed`",
        "parts": PARTS.iter().map(|(k,_)| *k).collect::<Vec<_>>(),
        "enums": enums,
        "actions": acts,
        "fonts": BUILTIN_FONTS,
        "symbols": crate::palette::SYMBOLS.iter().map(|(n,_)| *n).collect::<Vec<_>>(),
    })
}
