//! Visual identity of the editor: a neutral, low-chrome palette with a single warm accent.

use std::sync::Arc;

use eframe::egui::{
    self, epaint::CornerRadius, Align2, Color32, CursorIcon, FontData, FontDefinitions, FontFamily, FontId, Key, Margin, Rect, Response, RichText, Sense, Stroke, TextStyle, Ui, Vec2,
};

pub const ICON_FAMILY: &str = "icons";
pub const SEMIBOLD: &str = "semibold";
pub const MEDIUM: &str = "medium";

/// Spacing scale: S1 = 2, S2 = 4, S3 = 6, S4 = 8, S5 = 12, S6 = 16, S7 = 20, S8 = 24.
pub const S1: f32 = 2.0;
pub const S2: f32 = 4.0;
pub const S3: f32 = 6.0;
pub const S4: f32 = 8.0;
pub const S5: f32 = 12.0;
pub const S6: f32 = 16.0;
pub const S7: f32 = 20.0;
pub const S8: f32 = 24.0;

/// Control heights: dense inline edits, standard inputs/buttons, large primary actions/tabs.
pub const H_SM: f32 = 22.0;
pub const H_MD: f32 = 26.0;
pub const H_LG: f32 = 32.0;

/// Corner radii: inputs/chips, cards/buttons, windows/palette.
pub const R_SM: f32 = 3.0;
pub const R_MD: f32 = 5.0;
pub const R_LG: f32 = 8.0;

/// Label column width shared by every form (`fields::row`, dialogs, new project, hardware editor).
pub const LABEL_W: f32 = 104.0;
/// Hit boxes for icon-only controls.
pub const ICON_HIT: f32 = 28.0;
pub const TINY_ICON_HIT: f32 = 24.0;
/// Toggle switch track size (the interact rect is taller).
pub const TOGGLE_W: f32 = 32.0;
pub const TOGGLE_H: f32 = 18.0;
/// Tab strip height.
pub const TAB_H: f32 = 30.0;

/// Dialog width tokens: S = small confirmation, M = standard, L = wide, XL = full landing/new project.
pub const DIALOG_S: f32 = 420.0;
pub const DIALOG_M: f32 = 520.0;
pub const DIALOG_L: f32 = 640.0;
pub const DIALOG_XL: f32 = 900.0;

/// Type scale sizes.
pub const FS_DISPLAY: f32 = 20.0;
pub const FS_TITLE: f32 = 14.0;
pub const FS_HEADING: f32 = 12.5;
pub const FS_BODY: f32 = 13.0;
pub const FS_BODY_SMALL: f32 = 12.0;
pub const FS_CAPTION: f32 = 11.5;
pub const FS_MICRO: f32 = 10.5;

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg_app: Color32,
    pub bg_panel: Color32,
    pub bg_raised: Color32,
    pub bg_input: Color32,
    pub bg_canvas: Color32,
    pub bg_overlay: Color32,
    /// Hover fill for rows, menu items and tabs.
    pub bg_hover: Color32,
    /// Selected/active row fill (accent tint, premultiplied).
    pub bg_selected: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    /// Focus ring color.
    pub focus: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    /// Tertiary text; >= 4.5:1 on `bg_panel` in both palettes.
    pub text_faint: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    /// Soft accent fill (premultiplied 14%).
    pub accent_soft: Color32,
    pub on_accent: Color32,
    pub guide: Color32,
    pub danger: Color32,
    pub danger_soft: Color32,
    pub warn: Color32,
    pub warn_soft: Color32,
    pub ok: Color32,
    pub ok_soft: Color32,
    // Backwards-compatible aliases used by code outside this pass.
    pub hover: Color32,
    pub accent_text: Color32,
}

impl Palette {
    /// The same color at `alpha` opacity (premultiplied, like `Color32::gamma_multiply`),
    /// for soft fills that blend over whatever panel or card is underneath.
    pub fn tint(color: Color32, alpha: f32) -> Color32 {
        color.gamma_multiply(alpha.clamp(0.0, 1.0))
    }
}

pub const DARK: Palette = Palette {
    bg_app: Color32::from_rgb(0x16, 0x17, 0x19),
    bg_panel: Color32::from_rgb(0x1c, 0x1d, 0x20),
    bg_raised: Color32::from_rgb(0x25, 0x26, 0x2a),
    bg_input: Color32::from_rgb(0x13, 0x14, 0x15),
    bg_canvas: Color32::from_rgb(0x0f, 0x10, 0x11),
    bg_overlay: Color32::from_rgb(0x24, 0x26, 0x2a),
    bg_hover: Color32::from_rgb(0x2e, 0x30, 0x35),
    bg_selected: Color32::from_rgba_premultiplied(47, 33, 12, 51),
    border: Color32::from_rgb(0x2a, 0x2c, 0x30),
    border_strong: Color32::from_rgb(0x3b, 0x3e, 0x44),
    focus: Color32::from_rgb(0xe9, 0xa4, 0x3c),
    text: Color32::from_rgb(0xd7, 0xd9, 0xdc),
    text_dim: Color32::from_rgb(0x9b, 0x9f, 0xa6),
    // 5.18:1 on bg_panel
    text_faint: Color32::from_rgb(0x8a, 0x8f, 0x97),
    accent: Color32::from_rgb(0xe9, 0xa4, 0x3c),
    accent_hover: Color32::from_rgb(0xf0, 0xb0, 0x4e),
    accent_soft: Color32::from_rgba_premultiplied(33, 23, 8, 36),
    on_accent: Color32::from_rgb(0x1a, 0x13, 0x07),
    guide: Color32::from_rgb(0x4f, 0xb7, 0xa8),
    danger: Color32::from_rgb(0xe5, 0x5a, 0x50),
    danger_soft: Color32::from_rgba_premultiplied(37, 14, 13, 41),
    warn: Color32::from_rgb(0xe0, 0xb3, 0x42),
    warn_soft: Color32::from_rgba_premultiplied(36, 29, 11, 41),
    ok: Color32::from_rgb(0x6c, 0xbf, 0x73),
    ok_soft: Color32::from_rgba_premultiplied(17, 31, 18, 41),
    hover: Color32::from_rgb(0x2e, 0x30, 0x35),
    accent_text: Color32::from_rgb(0x1a, 0x13, 0x07),
};

pub const LIGHT: Palette = Palette {
    bg_app: Color32::from_rgb(0xe6, 0xe7, 0xe9),
    bg_panel: Color32::from_rgb(0xf1, 0xf2, 0xf3),
    bg_raised: Color32::from_rgb(0xff, 0xff, 0xff),
    bg_input: Color32::from_rgb(0xff, 0xff, 0xff),
    bg_canvas: Color32::from_rgb(0xd5, 0xd7, 0xda),
    bg_overlay: Color32::from_rgb(0xff, 0xff, 0xff),
    bg_hover: Color32::from_rgb(0xe0, 0xe2, 0xe5),
    bg_selected: Color32::from_rgba_premultiplied(40, 25, 3, 51),
    border: Color32::from_rgb(0xcd, 0xd0, 0xd4),
    border_strong: Color32::from_rgb(0xb2, 0xb6, 0xbc),
    focus: Color32::from_rgb(0xc9, 0x7d, 0x0e),
    text: Color32::from_rgb(0x1f, 0x21, 0x24),
    text_dim: Color32::from_rgb(0x5a, 0x5f, 0x66),
    // 4.65:1 on bg_panel
    text_faint: Color32::from_rgb(0x68, 0x6d, 0x75),
    accent: Color32::from_rgb(0xc9, 0x7d, 0x0e),
    accent_hover: Color32::from_rgb(0xb5, 0x70, 0x0a),
    accent_soft: Color32::from_rgba_premultiplied(28, 18, 2, 36),
    on_accent: Color32::from_rgb(0xff, 0xff, 0xff),
    guide: Color32::from_rgb(0x1f, 0x93, 0x84),
    danger: Color32::from_rgb(0xc9, 0x3b, 0x32),
    danger_soft: Color32::from_rgba_premultiplied(32, 9, 8, 41),
    warn: Color32::from_rgb(0xa8, 0x7a, 0x0a),
    warn_soft: Color32::from_rgba_premultiplied(27, 20, 2, 41),
    ok: Color32::from_rgb(0x2f, 0x93, 0x3a),
    ok_soft: Color32::from_rgba_premultiplied(8, 24, 9, 41),
    hover: Color32::from_rgb(0xe0, 0xe2, 0xe5),
    accent_text: Color32::from_rgb(0xff, 0xff, 0xff),
};

pub fn palette(ctx: &egui::Context) -> Palette {
    if ctx.global_style().visuals.dark_mode {
        DARK
    } else {
        LIGHT
    }
}

pub fn pal(ui: &Ui) -> Palette {
    if ui.visuals().dark_mode {
        DARK
    } else {
        LIGHT
    }
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let add = |fonts: &mut FontDefinitions, name: &str, bytes: &'static [u8]| {
        fonts.font_data.insert(name.to_string(), Arc::new(FontData::from_static(bytes)));
    };
    add(&mut fonts, "inter", include_bytes!("../assets/fonts/Inter-Regular.ttf"));
    add(&mut fonts, "inter-medium", include_bytes!("../assets/fonts/Inter-Medium.ttf"));
    add(&mut fonts, "inter-semibold", include_bytes!("../assets/fonts/Inter-SemiBold.ttf"));
    add(&mut fonts, "jetbrains", include_bytes!("../assets/fonts/JetBrainsMono.ttf"));
    add(&mut fonts, "lucide", include_bytes!("../assets/fonts/lucide.ttf"));

    // Lucide goes first: Inter ships its own private-use glyphs that would shadow the icons.
    fonts.families.insert(FontFamily::Proportional, vec!["lucide".into(), "inter".into()]);
    fonts.families.insert(FontFamily::Monospace, vec!["jetbrains".into(), "inter".into()]);
    fonts.families.insert(FontFamily::Name(SEMIBOLD.into()), vec!["lucide".into(), "inter-semibold".into()]);
    fonts.families.insert(FontFamily::Name(MEDIUM.into()), vec!["lucide".into(), "inter-medium".into()]);
    fonts.families.insert(FontFamily::Name(ICON_FAMILY.into()), vec!["lucide".into()]);
    ctx.set_fonts(fonts);
}

pub fn apply(ctx: &egui::Context, dark: bool) {
    let p = if dark { DARK } else { LIGHT };
    let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    let r = CornerRadius::same(R_SM as u8);
    v.dark_mode = dark;
    v.panel_fill = p.bg_panel;
    v.window_fill = p.bg_overlay;
    v.extreme_bg_color = p.bg_input;
    v.faint_bg_color = p.bg_raised;
    v.code_bg_color_hack(p.bg_input);
    v.window_stroke = Stroke::new(1.0, p.border_strong);
    v.window_corner_radius = CornerRadius::same(R_LG as u8);
    v.menu_corner_radius = CornerRadius::same(R_MD as u8);
    v.window_shadow = egui::epaint::Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(if dark { 110 } else { 50 }) };
    v.popup_shadow = egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(if dark { 100 } else { 40 }) };
    v.selection.bg_fill = Palette::tint(p.accent, 0.28);
    v.selection.stroke = Stroke::new(1.0, p.accent);
    v.hyperlink_color = p.accent;
    v.warn_fg_color = p.warn;
    v.error_fg_color = p.danger;
    v.override_text_color = None;
    v.weak_text_alpha = 0.68;

    let w = &mut v.widgets;
    w.noninteractive.bg_fill = p.bg_panel;
    w.noninteractive.weak_bg_fill = p.bg_panel;
    w.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    w.noninteractive.fg_stroke = Stroke::new(1.0, p.text_dim);
    w.noninteractive.corner_radius = r;

    w.inactive.bg_fill = p.bg_raised;
    w.inactive.weak_bg_fill = p.bg_raised;
    w.inactive.bg_stroke = Stroke::new(1.0, p.border);
    w.inactive.fg_stroke = Stroke::new(1.0, p.text);
    w.inactive.corner_radius = r;

    w.hovered.bg_fill = p.bg_hover;
    w.hovered.weak_bg_fill = p.bg_hover;
    w.hovered.bg_stroke = Stroke::new(1.0, p.border_strong);
    w.hovered.fg_stroke = Stroke::new(1.0, p.text);
    w.hovered.corner_radius = r;
    w.hovered.expansion = 0.0;

    w.active.bg_fill = Palette::tint(p.accent, 0.35);
    w.active.weak_bg_fill = Palette::tint(p.accent, 0.35);
    w.active.bg_stroke = Stroke::new(1.0, p.accent);
    w.active.fg_stroke = Stroke::new(1.0, p.text);
    w.active.corner_radius = r;
    w.active.expansion = 0.0;

    w.open.bg_fill = p.bg_hover;
    w.open.weak_bg_fill = p.bg_hover;
    w.open.bg_stroke = Stroke::new(1.0, p.border_strong);
    w.open.fg_stroke = Stroke::new(1.0, p.text);
    w.open.corner_radius = r;

    ctx.set_visuals_of(if dark { egui::Theme::Dark } else { egui::Theme::Light }, v);
    ctx.set_theme(if dark { egui::Theme::Dark } else { egui::Theme::Light });

    ctx.all_styles_mut(|style| {
        // plain labels are not text fields: no I-beam cursor over headings, logo or status bar (code views opt back in)
        style.interaction.selectable_labels = false;
        style.spacing.item_spacing = Vec2::new(S3, S2);
        style.spacing.button_padding = Vec2::new(S4, S2);
        style.spacing.interact_size = Vec2::new(ICON_HIT, H_SM);
        style.spacing.indent = 12.0;
        style.spacing.window_margin = Margin::same(S5 as i8);
        style.spacing.menu_margin = Margin::same(S2 as i8);
        style.spacing.combo_width = 90.0;
        style.spacing.scroll.floating = true;
        style.spacing.scroll.bar_width = 6.0;
        style.spacing.scroll.floating_width = 4.0;
        style.spacing.scroll.floating_allocated_width = 6.0;
        style.spacing.slider_width = 120.0;
        style.spacing.slider_rail_height = 4.0;
        style.text_styles.insert(TextStyle::Body, FontId::new(FS_BODY, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Button, FontId::new(FS_BODY, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Small, FontId::new(FS_CAPTION, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Heading, FontId::new(FS_TITLE, FontFamily::Name(SEMIBOLD.into())));
        style.text_styles.insert(TextStyle::Monospace, FontId::new(FS_BODY_SMALL, FontFamily::Monospace));
        style.interaction.tooltip_delay = 0.35;
    });
}

trait VisualsExt {
    fn code_bg_color_hack(&mut self, c: Color32);
}
impl VisualsExt for egui::Visuals {
    fn code_bg_color_hack(&mut self, c: Color32) {
        self.code.bg_color = c;
    }
}

// ---------------------------------------------------------------------------------------------
// Type scale
// ---------------------------------------------------------------------------------------------

/// Display 20/Semibold — Welcome/About only.
pub fn display(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).family(FontFamily::Name(SEMIBOLD.into())).size(FS_DISPLAY)
}

/// Title 14/Semibold — dialog titles, inspector widget name.
pub fn title(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).family(FontFamily::Name(SEMIBOLD.into())).size(FS_TITLE)
}

/// Heading 12.5/Semibold — panel titles, section headers, active tabs.
pub fn heading(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).family(FontFamily::Name(SEMIBOLD.into())).size(FS_HEADING)
}

/// Body 13/Regular — labels, buttons, inputs.
pub fn body(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).size(FS_BODY)
}

/// Body 13/Medium — emphasis inside body copy.
pub fn body_medium(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).family(FontFamily::Name(MEDIUM.into())).size(FS_BODY)
}

/// Body-sm 12/Regular — secondary rows (lists, chips).
pub fn body_small(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).size(FS_BODY_SMALL)
}

/// Body-sm 12/Medium — emphasised list rows / chip labels.
pub fn body_small_medium(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).family(FontFamily::Name(MEDIUM.into())).size(FS_BODY_SMALL)
}

/// Caption 11.5/Regular in `text_dim` — hints, help and metadata.
pub fn caption(ui: &Ui, text: impl Into<String>) -> RichText {
    RichText::new(text.into()).color(pal(ui).text_dim).size(FS_CAPTION)
}

/// Caption 11.5/Regular without a color (callers pick the semantic color).
pub fn caption_plain(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).size(FS_CAPTION)
}

/// Micro 10.5/Medium — badges and dense metadata only.
pub fn micro(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).family(FontFamily::Name(MEDIUM.into())).size(FS_MICRO)
}

// ---------------------------------------------------------------------------------------------
// Small widgets
// ---------------------------------------------------------------------------------------------

pub fn icon_text(glyph: &str, size: f32) -> RichText {
    RichText::new(glyph).family(FontFamily::Name(ICON_FAMILY.into())).size(size)
}

pub fn semibold(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).family(FontFamily::Name(SEMIBOLD.into()))
}

pub fn medium(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).family(FontFamily::Name(MEDIUM.into()))
}

pub fn muted(ui: &Ui, text: impl Into<String>) -> RichText {
    RichText::new(text.into()).color(pal(ui).text_dim)
}

pub fn faint(ui: &Ui, text: impl Into<String>) -> RichText {
    RichText::new(text.into()).color(pal(ui).text_faint)
}

fn focus_stroke(ui: &Ui, rect: Rect, radius: f32, focused: bool) {
    if focused {
        ui.painter().rect_stroke(rect.shrink(0.75), CornerRadius::same(radius as u8), Stroke::new(1.5, pal(ui).focus), egui::StrokeKind::Inside);
    }
}

/// A flat 28 px icon button; `active` draws it in the accent color. Focusable, with Space/Enter.
pub fn icon_button(ui: &mut Ui, glyph: &str, tip: &str, active: bool) -> Response {
    let p = pal(ui);
    let size = Vec2::splat(ICON_HIT);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let enabled = ui.is_enabled();
    let hovered = resp.hovered() && enabled;
    let focused = resp.has_focus();
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if ui.is_rect_visible(rect) {
        if active {
            ui.painter().rect_filled(rect, R_SM, p.accent_soft);
        } else if hovered {
            ui.painter().rect_filled(rect, R_SM, p.bg_hover);
        }
        focus_stroke(ui, rect, R_SM, focused);
        let color = if !enabled {
            p.text_faint
        } else if active {
            p.accent
        } else if hovered || focused {
            p.text
        } else {
            p.text_dim
        };
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, glyph, FontId::new(15.0, FontFamily::Name(ICON_FAMILY.into())), color);
    }
    if tip.is_empty() { resp } else { resp.on_hover_text(tip) }
}

/// Small row icon button with a 24 px hit box and a hover background.
pub fn tiny_icon(ui: &mut Ui, glyph: &str, tip: &str, color: Color32) -> Response {
    let p = pal(ui);
    let size = Vec2::splat(TINY_ICON_HIT);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let enabled = ui.is_enabled();
    let hovered = resp.hovered() && enabled;
    let focused = resp.has_focus();
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if ui.is_rect_visible(rect) {
        if hovered {
            ui.painter().rect_filled(rect, R_SM, p.bg_hover);
        }
        focus_stroke(ui, rect, R_SM, focused);
        let c = if !enabled {
            p.text_faint
        } else if hovered || focused {
            p.text
        } else {
            color
        };
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, glyph, FontId::new(13.0, FontFamily::Name(ICON_FAMILY.into())), c);
    }
    if tip.is_empty() { resp } else { resp.on_hover_text(tip) }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

/// The one button primitive: `Primary` accent fill, `Secondary` raised bordered,
/// `Ghost` borderless for toolbars/cards, `Danger` tinted with danger text.
pub fn button(ui: &mut Ui, label: &str, icon: Option<&str>, kind: Kind) -> Response {
    let p = pal(ui);
    let enabled = ui.is_enabled();
    let family = match kind {
        Kind::Primary => FontFamily::Name(SEMIBOLD.into()),
        _ => FontFamily::Name(MEDIUM.into()),
    };
    let label_font = FontId::new(FS_BODY, family);
    let text_color = match kind {
        Kind::Primary => p.on_accent,
        Kind::Danger => p.danger,
        Kind::Secondary => p.text,
        Kind::Ghost => p.text_dim,
    };
    let text_w = ui.painter().layout_no_wrap(label.to_string(), label_font.clone(), text_color).size().x;
    let icon_w = if icon.is_some() { 15.0 + S3 } else { 0.0 };
    let pad_x = if matches!(kind, Kind::Ghost) { S4 } else { S5 };
    let w = (text_w + icon_w + pad_x * 2.0).max(H_MD);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, H_MD), Sense::click());
    let hovered = resp.hovered() && enabled;
    let focused = resp.has_focus();
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if ui.is_rect_visible(rect) {
        let (fill, stroke, stroke_w, fg): (Color32, Color32, f32, Color32) = if !enabled {
            (if matches!(kind, Kind::Primary) { Palette::tint(p.accent, 0.35) } else { p.bg_raised }, p.border, 1.0, p.text_faint)
        } else {
            match kind {
                Kind::Primary => (if hovered { p.accent_hover } else { p.accent }, p.accent, 1.0, p.on_accent),
                Kind::Secondary => (if hovered { p.bg_hover } else { p.bg_raised }, p.border_strong, 1.0, p.text),
                Kind::Ghost => (if hovered || focused { p.bg_hover } else { Color32::TRANSPARENT }, Color32::TRANSPARENT, 0.0, if hovered || focused { p.text } else { p.text_dim }),
                Kind::Danger => (if hovered { Palette::tint(p.danger, 0.22) } else { p.danger_soft }, Palette::tint(p.danger, 0.55), 1.0, p.danger),
            }
        };
        let radius = CornerRadius::same(R_MD as u8);
        if stroke_w > 0.0 && stroke != Color32::TRANSPARENT {
            ui.painter().rect(rect, radius, fill, Stroke::new(stroke_w, stroke), egui::StrokeKind::Inside);
        } else if fill != Color32::TRANSPARENT {
            ui.painter().rect_filled(rect, radius, fill);
        }
        focus_stroke(ui, rect, R_MD, focused);
        let total = icon_w + text_w;
        let start_x = rect.center().x - total / 2.0;
        let fg = if !enabled { p.text_faint } else { fg };
        if let Some(glyph) = icon {
            ui.painter().text(
                egui::pos2(start_x + 7.5, rect.center().y),
                Align2::CENTER_CENTER,
                glyph,
                FontId::new(15.0, FontFamily::Name(ICON_FAMILY.into())),
                fg,
            );
        }
        ui.painter().text(
            egui::pos2(start_x + icon_w, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            label_font,
            fg,
        );
    }
    resp
}

/// Backwards-compatible wrapper around [`button`]: `primary` = accent fill, otherwise secondary.
pub fn text_button(ui: &mut Ui, text: &str, primary: bool) -> Response {
    button(ui, text, None, if primary { Kind::Primary } else { Kind::Secondary })
}

pub fn separator_v(ui: &mut Ui) {
    let p = pal(ui);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(S3 + 1.0, 20.0), Sense::hover());
    ui.painter().line_segment([rect.center_top() + Vec2::new(0.0, 3.0), rect.center_bottom() - Vec2::new(0.0, 3.0)], Stroke::new(1.0, p.border));
}

/// Pill-shaped switch, 32×18 track with a taller (40×26) interact rect. Focusable, Space/Enter.
pub fn toggle(ui: &mut Ui, on: &mut bool) -> Response {
    let p = pal(ui);
    let enabled = ui.is_enabled();
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(TOGGLE_W + S4, H_MD), Sense::click());
    if enabled && resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    if resp.hovered() && enabled {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let focused = resp.has_focus();
    let track = Rect::from_center_size(rect.center(), Vec2::new(TOGGLE_W, TOGGLE_H));
    let t = ui.ctx().animate_bool_responsive(resp.id, *on);
    let bg = lerp_color(p.bg_input, p.accent, t);
    let border = if enabled { p.border_strong } else { p.border };
    ui.painter().rect_filled(track, TOGGLE_H / 2.0, bg);
    ui.painter().rect_stroke(track, TOGGLE_H / 2.0, Stroke::new(1.0, border), egui::StrokeKind::Inside);
    let x = track.left() + TOGGLE_H / 2.0 + t * (TOGGLE_W - TOGGLE_H);
    let knob = if !enabled { p.text_faint } else if *on { p.on_accent } else { p.text_dim };
    ui.painter().circle_filled(egui::pos2(x, track.center().y), 6.0, knob);
    focus_stroke(ui, track.expand(2.0), (TOGGLE_H / 2.0 + 2.0) as f32, focused);
    resp
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

/// Selectable chip (used for states / flags).
pub fn chip(ui: &mut Ui, text: &str, selected: bool) -> Response {
    let p = pal(ui);
    let galley = ui.painter().layout_no_wrap(text.to_string(), FontId::new(FS_BODY_SMALL, FontFamily::Proportional), p.text);
    let size = Vec2::new(galley.size().x + S6, H_SM);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let (bg, fg, stroke) = if selected {
        (p.accent_soft, p.accent, Palette::tint(p.accent, 0.7))
    } else if resp.hovered() {
        (p.bg_hover, p.text, p.border_strong)
    } else {
        (p.bg_raised, p.text_dim, p.border)
    };
    ui.painter().rect(rect, H_SM / 2.0, bg, Stroke::new(1.0, stroke), egui::StrokeKind::Inside);
    focus_stroke(ui, rect, H_SM / 2.0, resp.has_focus());
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, FontId::new(FS_BODY_SMALL, FontFamily::Proportional), fg);
    resp
}

/// Selectable chip with an optional edited marker (a dot when the target has local properties).
/// Selected chips use the accent fill; edited-but-unselected chips keep the normal chip look plus
/// a small dot so the two states cannot be confused.
pub fn chip_mark(ui: &mut Ui, text: &str, selected: bool, count: usize) -> Response {
    let p = pal(ui);
    let marked = count > 0;
    let font = FontId::new(FS_BODY_SMALL, FontFamily::Proportional);
    let text_w = ui.painter().layout_no_wrap(text.to_string(), font.clone(), p.text).size().x;
    let marker_w = if marked { 4.0 + 5.0 } else { 0.0 };
    let size = Vec2::new(text_w + marker_w + S6, H_SM);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let (bg, fg, stroke) = if selected {
        (p.accent, p.on_accent, p.accent)
    } else if resp.hovered() {
        (p.bg_hover, p.text, p.border_strong)
    } else {
        (p.bg_raised, p.text_dim, p.border)
    };
    ui.painter().rect(rect, H_SM / 2.0, bg, Stroke::new(1.0, stroke), egui::StrokeKind::Inside);
    focus_stroke(ui, rect, H_SM / 2.0, resp.has_focus());
    let content_w = text_w + marker_w;
    let start_x = rect.center().x - content_w / 2.0;
    ui.painter().text(egui::pos2(start_x, rect.center().y), Align2::LEFT_CENTER, text, font, fg);
    if marked {
        let dot = if selected { p.on_accent } else { p.accent };
        ui.painter().circle_filled(egui::pos2(start_x + text_w + 4.0 + 2.5, rect.center().y), 2.5, dot);
    }
    if marked {
        resp.on_hover_text(format!(
            "{text}: {count} local propert{}",
            if count == 1 { "y" } else { "ies" }
        ))
    } else {
        resp
    }
}

// ---------------------------------------------------------------------------------------------
// Tabs, segmented controls and small chrome
// ---------------------------------------------------------------------------------------------

fn measure_text(ui: &Ui, text: &str, font: FontId) -> f32 {
    if text.is_empty() {
        0.0
    } else {
        ui.painter().layout_no_wrap(text.to_string(), font, Color32::WHITE).size().x
    }
}

fn tab_strip<K: Copy + PartialEq>(ui: &mut Ui, id_salt: impl std::hash::Hash + std::fmt::Debug, items: &[(K, &str, Option<&str>)], selected: &mut K, show_labels: bool, height: f32) -> bool {
    if items.is_empty() {
        return false;
    }
    let p = pal(ui);
    let base = ui.make_persistent_id(id_salt);
    let n = items.len();
    let width = ui.available_width().max(1.0);
    let enabled = ui.is_enabled();
    let mut changed = false;

    // ---- responsive tab metrics -----------------------------------------------------------------
    // Prefer labelled tabs with icons when they fit comfortably; otherwise keep the labels and
    // drop the icons with reduced padding, shrink the label font to a readable minimum, and only
    // fall back to icon-only (labels in tooltips) in very narrow strips or when labels are hidden.
    // Labels that still do not fit are ellipsized with an ellipsis and a tooltip.
    let show_ic = items.iter().any(|(_, _, icon)| icon.is_some());
    let has_label = show_labels && items.iter().any(|(_, label, _)| !label.is_empty());
    let label_widths = |fs: f32| -> Vec<f32> {
        items
            .iter()
            .map(|(_, label, _)| {
                if has_label && !label.is_empty() {
                    measure_text(ui, label, FontId::new(fs, FontFamily::Name(SEMIBOLD.into())))
                } else {
                    0.0
                }
            })
            .collect()
    };
    let natural_for = |label_ws: &[f32], icon_size: f32, gap: f32, pad: f32, icons: bool| -> Vec<f32> {
        items
            .iter()
            .enumerate()
            .map(|(i, (_, _, icon))| {
                let lw = label_ws[i];
                let has_icon = icons && icon.is_some();
                let iw = if has_icon { icon_size + if lw > 0.0 { gap } else { 0.0 } } else { 0.0 };
                lw + iw + pad * 2.0
            })
            .collect()
    };
    let sum = |v: &[f32]| v.iter().sum::<f32>();

    const MIN_LABEL_FS: f32 = 10.5;
    let normal_pad = S3;
    let compact_pad = S2;
    let full_lw = label_widths(FS_HEADING);
    let normal_nat = natural_for(&full_lw, 14.0, S2, normal_pad, show_ic && has_label);
    let label_only_nat = natural_for(&full_lw, 0.0, 0.0, compact_pad, false);
    let min_lw = label_widths(MIN_LABEL_FS);
    let min_label_only_nat = natural_for(&min_lw, 0.0, 0.0, compact_pad, false);
    // Below ~52 px per tab, icon-only tabs read better than tiny ellipsized labels.
    let icon_only_threshold = 52.0 * n as f32;

    let (label_fs, icon_size, gap, pad, use_icons, show_text, natural) = if !has_label {
        if show_ic {
            (FS_HEADING, 14.0, 0.0, compact_pad, true, false, vec![width / n as f32; n])
        } else {
            (FS_HEADING, 0.0, 0.0, normal_pad, false, false, vec![width / n as f32; n])
        }
    } else if sum(&normal_nat) <= width + 0.01 {
        (FS_HEADING, 14.0, S2, normal_pad, show_ic, true, normal_nat)
    } else if sum(&label_only_nat) <= width + 0.01 && (!show_ic || width >= icon_only_threshold) {
        (FS_HEADING, 0.0, 0.0, compact_pad, false, true, label_only_nat)
    } else if show_ic && (width < icon_only_threshold || sum(&min_label_only_nat) > width + 0.01) {
        (FS_HEADING, 14.0, 0.0, compact_pad, true, false, vec![width / n as f32; n])
    } else {
        let label_px_per_fs = full_lw.iter().sum::<f32>() / FS_HEADING;
        let avail = (width - compact_pad * 2.0 * n as f32).max(1.0);
        let fs = if label_px_per_fs > 0.0 { (avail / label_px_per_fs).clamp(MIN_LABEL_FS, FS_HEADING) } else { FS_HEADING };
        let lw = label_widths(fs);
        let nat = natural_for(&lw, 0.0, 0.0, compact_pad, false);
        (fs, 0.0, 0.0, compact_pad, false, true, nat)
    };

    // Widths: equal division where every tab fits; otherwise proportional to content (the label
    // layout below ellipsizes anything that still does not fit). Always sum exactly to `width`.
    let sum_natural: f32 = natural.iter().sum();
    let widths: Vec<f32> = if !show_text || (natural.iter().all(|w| *w <= width / n as f32 + 0.01) && sum_natural <= width + 0.01) {
        vec![width / n as f32; n]
    } else {
        let denom = sum_natural.max(1.0);
        natural.iter().map(|w| width * (*w / denom)).collect()
    };

    let (full, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());

    // Keyboard: Left/Right/Home/End move the selection and focus while a tab is focused.
    let focused_idx = (0..n).find(|i| {
        let id = base.with(i);
        ui.ctx().input(|inp| inp.focused) && ui.memory(|m| m.has_focus(id))
    });
    if let Some(cur) = focused_idx {
        let focus_key = ui.input(|i| {
            if i.key_pressed(Key::ArrowLeft) {
                Some((cur + n - 1) % n)
            } else if i.key_pressed(Key::ArrowRight) {
                Some((cur + 1) % n)
            } else if i.key_pressed(Key::Home) {
                Some(0)
            } else if i.key_pressed(Key::End) {
                Some(n - 1)
            } else {
                None
            }
        });
        if let Some(next) = focus_key {
            if *selected != items[next].0 {
                *selected = items[next].0;
                changed = true;
            }
            ui.memory_mut(|m| m.request_focus(base.with(next)));
        }
    }

    let mut x = full.left();
    for (i, (key, label, icon)) in items.iter().enumerate() {
        let left = x;
        let right = if i + 1 == n { full.right() } else { x + widths[i] };
        x = right;
        let rect = Rect::from_min_max(egui::pos2(left, full.top()), egui::pos2(right, full.bottom()));
        let r = ui.interact(rect, base.with(i), Sense::click());
        let active = *selected == *key;
        if enabled && r.clicked() {
            if !active {
                *selected = *key;
                changed = true;
            }
            r.request_focus();
        }
        if r.hovered() && enabled {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let mut need_tip = !show_text;
        if ui.is_rect_visible(rect) {
            if active {
                ui.painter().rect_filled(rect, 0.0, Palette::tint(p.bg_raised, 0.65));
                ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(2.0, p.accent));
            } else if r.hovered() {
                ui.painter().rect_filled(rect, 0.0, Palette::tint(p.bg_hover, 0.6));
            }
            focus_stroke(ui, rect.shrink(1.0), R_SM, r.has_focus());
            let fg = if !enabled {
                p.text_faint
            } else if active {
                p.text
            } else if r.hovered() {
                p.text
            } else {
                p.text_dim
            };
            let icon_fg = if !enabled { p.text_faint } else if active { p.accent } else { p.text_dim };
            let label_font = FontId::new(label_fs, FontFamily::Name(if active { SEMIBOLD } else { MEDIUM }.into()));
            let label_text = if show_text { *label } else { "" };
            let has_icon = use_icons && icon.is_some();
            let icon_w = if has_icon { icon_size } else { 0.0 };
            let label_gap = if has_icon && !label_text.is_empty() { gap } else { 0.0 };
            let avail_label = (rect.width() - 2.0 * pad - icon_w - label_gap).max(0.0);
            let galley = if !label_text.is_empty() {
                let mut job = egui::text::LayoutJob::simple(label_text.to_string(), label_font, fg, avail_label);
                job.wrap.max_rows = 1;
                job.wrap.break_anywhere = true;
                job.wrap.overflow_character = Some('…');
                let g = ui.painter().layout_job(job);
                if g.elided {
                    need_tip = true;
                }
                Some(g)
            } else {
                None
            };
            let label_draw_w = galley.as_ref().map(|g| g.size().x).unwrap_or(0.0);
            let icon_gap = if has_icon && label_draw_w > 0.0 { gap } else { 0.0 };
            let total = icon_w + icon_gap + label_draw_w;
            let start = (rect.center().x - total / 2.0).max(rect.left() + pad * 0.5);
            let clip = ui.painter().with_clip_rect(rect.shrink2(Vec2::new(pad * 0.5, 0.0)));
            if has_icon {
                let glyph = icon.unwrap_or("");
                clip.text(egui::pos2(start + icon_size / 2.0, rect.center().y), Align2::CENTER_CENTER, glyph, FontId::new(icon_size, FontFamily::Name(ICON_FAMILY.into())), icon_fg);
            }
            if let Some(g) = galley {
                let pos = egui::pos2(start + icon_w + icon_gap, rect.center().y - g.size().y / 2.0);
                clip.galley(pos, g, fg);
            }
        }
        if need_tip && !label.is_empty() {
            let _ = r.on_hover_text(*label);
        }
    }
    ui.painter().line_segment([full.left_bottom(), full.right_bottom()], Stroke::new(1.0, p.border));
    changed
}

/// One underline tab strip (30 px tall, semibold active tab, optional icon). Equal widths where
/// every tab fits, otherwise proportional to content so long labels are never clipped.
/// Clicking or Left/Right/Home/End selects. Returns `true` when the selection changed.
pub fn tabs<K: Copy + PartialEq>(ui: &mut Ui, id: impl std::hash::Hash + std::fmt::Debug, items: &[(K, &str, Option<&str>)], selected: &mut K) -> bool {
    tab_strip(ui, id, items, selected, true, TAB_H)
}

/// Compact segmented control for small (<= 4 ways) choices. Equal widths, fill available width.
pub fn segmented<K: Copy + PartialEq>(ui: &mut Ui, id: impl std::hash::Hash + std::fmt::Debug, items: &[(K, &str)], selected: &mut K) -> bool {
    if items.is_empty() {
        return false;
    }
    let p = pal(ui);
    let base = ui.make_persistent_id(id);
    let n = items.len();
    let width = ui.available_width().max(1.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, H_MD), Sense::hover());
    let enabled = ui.is_enabled();
    let radius = CornerRadius::same(R_MD as u8);
    ui.painter().rect(rect, radius, p.bg_input, Stroke::new(1.0, p.border), egui::StrokeKind::Inside);
    let pad = S1;
    let inner = rect.shrink(pad);
    let seg_w = inner.width() / n as f32;
    let mut changed = false;

    let focused_idx = (0..n).find(|i| {
        let id = base.with(i);
        ui.ctx().input(|inp| inp.focused) && ui.memory(|m| m.has_focus(id))
    });
    if let Some(cur) = focused_idx {
        let focus_key = ui.input(|i| {
            if i.key_pressed(Key::ArrowLeft) {
                Some((cur + n - 1) % n)
            } else if i.key_pressed(Key::ArrowRight) {
                Some((cur + 1) % n)
            } else {
                None
            }
        });
        if let Some(next) = focus_key {
            if *selected != items[next].0 {
                *selected = items[next].0;
                changed = true;
            }
            ui.memory_mut(|m| m.request_focus(base.with(next)));
        }
    }

    for (i, (key, label)) in items.iter().enumerate() {
        let left = inner.left() + i as f32 * seg_w;
        let right = if i + 1 == n { inner.right() } else { left + seg_w };
        let seg = Rect::from_min_max(egui::pos2(left, inner.top()), egui::pos2(right, inner.bottom())).shrink2(Vec2::new(1.0, 0.0));
        let r = ui.interact(seg, base.with(i), Sense::click());
        let active = *selected == *key;
        if enabled && r.clicked() {
            if !active {
                *selected = *key;
                changed = true;
            }
            r.request_focus();
        }
        if r.hovered() && enabled {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if ui.is_rect_visible(seg) {
            if active {
                ui.painter().rect(
                    seg,
                    CornerRadius::same(R_SM as u8),
                    p.accent_soft,
                    Stroke::new(1.0, Palette::tint(p.accent, 0.55)),
                    egui::StrokeKind::Inside,
                );
            } else if r.hovered() {
                ui.painter().rect_filled(seg, CornerRadius::same(R_SM as u8), Palette::tint(p.bg_hover, 0.7));
            }
            focus_stroke(ui, seg, R_SM, r.has_focus());
            let fg = if !enabled {
                p.text_faint
            } else if active {
                p.text
            } else {
                p.text_dim
            };
            let font = FontId::new(FS_BODY_SMALL, FontFamily::Name(if active { SEMIBOLD } else { MEDIUM }.into()));
            ui.painter().with_clip_rect(seg.shrink2(Vec2::new(3.0, 0.0))).text(seg.center(), Align2::CENTER_CENTER, *label, font, fg);
        }
    }
    changed
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Neutral,
    Accent,
    Info,
    Ok,
    Warn,
    Danger,
    Guide,
}

fn tone_colors(p: Palette, tone: Tone) -> (Color32, Color32, Color32) {
    // (background, border, foreground)
    match tone {
        Tone::Neutral => (p.bg_raised, p.border, p.text_dim),
        Tone::Accent => (p.accent_soft, Palette::tint(p.accent, 0.55), p.accent),
        Tone::Info => (p.bg_raised, p.border_strong, p.text_dim),
        Tone::Ok => (p.ok_soft, Palette::tint(p.ok, 0.55), p.ok),
        Tone::Warn => (p.warn_soft, Palette::tint(p.warn, 0.55), p.warn),
        Tone::Danger => (p.danger_soft, Palette::tint(p.danger, 0.55), p.danger),
        Tone::Guide => (Palette::tint(p.guide, 0.14), Palette::tint(p.guide, 0.55), p.guide),
    }
}

/// Small pill label for statuses and counts.
pub fn badge(ui: &mut Ui, text: &str, tone: Tone) -> Response {
    let p = pal(ui);
    let (bg, border, fg) = tone_colors(p, tone);
    let font = FontId::new(FS_MICRO, FontFamily::Name(MEDIUM.into()));
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, fg);
    let size = Vec2::new(galley.size().x + S3 * 2.0, 18.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect(rect, 9.0, bg, Stroke::new(1.0, border), egui::StrokeKind::Inside);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, FontId::new(FS_MICRO, FontFamily::Name(MEDIUM.into())), fg);
    resp
}

/// Keyboard key caps, e.g. `kbd(ui, "Ctrl+S")` draws `Ctrl` `+` `S`.
pub fn kbd(ui: &mut Ui, keys: &str) -> Response {
    let p = pal(ui);
    let font = FontId::new(FS_MICRO, FontFamily::Monospace);
    let mut tokens: Vec<String> = Vec::new();
    if keys.contains('+') {
        let mut rest = keys;
        let mut trailing_plus = false;
        while let Some(pos) = rest.find('+') {
            let head = rest[..pos].trim();
            if !head.is_empty() {
                tokens.push(head.to_string());
            }
            rest = &rest[pos + 1..];
            trailing_plus = rest.is_empty();
        }
        let tail = rest.trim();
        if !tail.is_empty() {
            tokens.push(tail.to_string());
        }
        if trailing_plus {
            tokens.push("+".to_string());
        }
    } else {
        // macOS builds use adjacent modifier symbols (⌘⇧S): one key cap per symbol, then the key.
        let mut rest = keys;
        while !rest.is_empty() {
            let ch = rest.chars().next().unwrap_or(' ');
            if matches!(ch, '⌘' | '⇧' | '⌥' | '⌃') {
                tokens.push(ch.to_string());
                rest = &rest[ch.len_utf8()..];
            } else {
                break;
            }
        }
        let tail = rest.trim();
        if !tail.is_empty() {
            tokens.push(tail.to_string());
        }
    }
    let cap_h = 18.0;
    let mut widths = Vec::with_capacity(tokens.len());
    let mut total = 0.0;
    for (i, t) in tokens.iter().enumerate() {
        let w = ui.painter().layout_no_wrap(t.clone(), font.clone(), p.text_dim).size().x + S2 * 2.0;
        widths.push(w);
        total += w;
        if i + 1 < tokens.len() {
            total += S2;
        }
    }
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(total.max(1.0), cap_h), Sense::hover());
    let mut x = rect.left();
    for (i, t) in tokens.iter().enumerate() {
        let w = widths[i];
        let cap = Rect::from_min_size(egui::pos2(x, rect.top()), Vec2::new(w, cap_h));
        ui.painter().rect(cap, CornerRadius::same(R_SM as u8), p.bg_raised, Stroke::new(1.0, p.border_strong), egui::StrokeKind::Inside);
        ui.painter().text(cap.center(), Align2::CENTER_CENTER, t.as_str(), font.clone(), p.text_dim);
        x += w;
        if i + 1 < tokens.len() {
            ui.painter().text(egui::pos2(x + S2 / 2.0, rect.center().y), Align2::CENTER_CENTER, "+", FontId::new(FS_MICRO, FontFamily::Proportional), p.text_faint);
            x += S2;
        }
    }
    resp
}

/// Raised card with the standard `R_MD` radius, border and padding. Contents are laid out vertically.
pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    let p = pal(ui);
    egui::Frame::new()
        .fill(p.bg_raised)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(R_MD as u8))
        .inner_margin(Margin::same(S5 as i8))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.vertical(|ui| add(ui)).inner
        })
}

/// Tinted status banner with an icon and wrapping copy.
pub fn banner(ui: &mut Ui, tone: Tone, text: &str) -> Response {
    let p = pal(ui);
    let (bg, border, fg) = tone_colors(p, tone);
    let glyph = match tone {
        Tone::Ok => crate::icons::CIRCLE_CHECK_BIG,
        Tone::Warn | Tone::Danger => crate::icons::TRIANGLE_ALERT,
        Tone::Accent => crate::icons::SPARKLES,
        _ => crate::icons::INFO,
    };
    egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(R_MD as u8))
        .inner_margin(Margin::symmetric(S5 as i8, S3 as i8))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(icon_text(glyph, 14.0).color(fg));
                ui.add(egui::Label::new(RichText::new(text).color(fg).size(FS_BODY_SMALL)).wrap());
            });
        })
        .response
}

/// Centered empty state with an icon, title, wrapping explanation and optional actions.
pub fn empty_state(ui: &mut Ui, icon: &str, title: &str, body: &str, actions: impl FnOnce(&mut Ui)) {
    let p = pal(ui);
    let max_w = ui.available_width().min(ui.max_rect().width()).max(1.0);
    ui.vertical_centered(|ui| {
        ui.set_max_width(max_w);
        ui.label(icon_text(icon, 26.0).color(p.text_faint));
        ui.add_space(S3);
        ui.label(body_medium(title).color(p.text));
        if !body.is_empty() {
            ui.add_space(S1);
            let text = caption(ui, body);
            ui.add(egui::Label::new(text).wrap());
        }
        ui.add_space(S4);
        actions(ui);
    });
}

/// Width of a standard menu item row (label, icon, right-aligned shortcut).
pub const MENU_W: f32 = 268.0;

/// Platform-aware shortcut text: `⌘⇧S` on macOS, `Ctrl+Shift+S` elsewhere.
pub fn shortcut_label(ctx: &egui::Context, modifiers: egui::Modifiers, key: &str) -> String {
    let is_mac = ctx.os().is_mac();
    let mut s = String::new();
    if is_mac {
        if modifiers.command || modifiers.mac_cmd {
            s.push('⌘');
        }
        if modifiers.shift {
            s.push('⇧');
        }
        if modifiers.alt {
            s.push('⌥');
        }
        if modifiers.ctrl {
            s.push('⌃');
        }
    } else {
        if modifiers.ctrl || modifiers.command {
            s.push_str("Ctrl+");
        }
        if modifiers.alt {
            s.push_str("Alt+");
        }
        if modifiers.shift {
            s.push_str("Shift+");
        }
    }
    s.push_str(key);
    s
}

/// One menu row: optional icon, label, right-aligned platform-aware shortcut text.
/// Returns the button response (`.clicked()` triggers the action; callers call `ui.close()`).
pub fn menu_item(ui: &mut Ui, icon: Option<&str>, label: &str, shortcut: Option<(egui::Modifiers, &str)>, enabled: bool) -> Response {
    let sc = shortcut.map(|(m, k)| shortcut_label(ui.ctx(), m, k));
    let text = match icon {
        Some(g) => format!("{g}  {label}"),
        None => format!("    {label}"),
    };
    let mut b = egui::Button::new(RichText::new(text).size(FS_BODY)).min_size(Vec2::new(MENU_W, H_SM + 2.0));
    if let Some(s) = sc {
        b = b.shortcut_text(s);
    }
    ui.add_enabled(enabled, b)
}

/// Section header with collapse arrow. Returns whether the body should be shown.
pub fn section_header(ui: &mut Ui, id: &str, title: &str, default_open: bool, right: impl FnOnce(&mut Ui)) -> bool {
    let p = pal(ui);
    let id = ui.make_persistent_id(id);
    let mut open = ui.data_mut(|d| *d.get_persisted_mut_or(id, default_open));
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), H_MD), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        ui.painter().rect_filled(rect, 0.0, Palette::tint(p.bg_hover, 0.5));
    }
    if resp.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_persisted(id, open));
    }
    ui.painter().text(
        rect.left_center() + Vec2::new(S4, 0.0),
        Align2::LEFT_CENTER,
        if open { crate::icons::CHEVRON_DOWN } else { crate::icons::CHEVRON_RIGHT },
        FontId::new(12.0, FontFamily::Name(ICON_FAMILY.into())),
        p.text_dim,
    );
    ui.painter().text(
        rect.left_center() + Vec2::new(S4 + S6, 0.0),
        Align2::LEFT_CENTER,
        title,
        FontId::new(FS_BODY_SMALL, FontFamily::Name(SEMIBOLD.into())),
        p.text,
    );
    // right side widgets
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(S3, 0.0))).layout(egui::Layout::right_to_left(egui::Align::Center)));
    right(&mut child);
    ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, p.border));
    open
}
