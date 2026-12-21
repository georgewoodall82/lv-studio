//! Visual identity of the editor: a neutral, low-chrome palette with a single warm accent.

use std::sync::Arc;

use eframe::egui::{
    self, epaint::CornerRadius, Align2, Color32, FontData, FontDefinitions, FontFamily, FontId, Margin, Response, RichText, Sense, Stroke, TextStyle, Ui,
    Vec2,
};

pub const ICON_FAMILY: &str = "icons";
pub const SEMIBOLD: &str = "semibold";
pub const MEDIUM: &str = "medium";

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg_app: Color32,
    pub bg_panel: Color32,
    pub bg_raised: Color32,
    pub bg_input: Color32,
    pub bg_canvas: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub text_faint: Color32,
    pub accent: Color32,
    pub accent_text: Color32,
    pub guide: Color32,
    pub danger: Color32,
    pub warn: Color32,
    pub ok: Color32,
    pub hover: Color32,
}

pub const DARK: Palette = Palette {
    bg_app: Color32::from_rgb(0x16, 0x17, 0x19),
    bg_panel: Color32::from_rgb(0x1c, 0x1d, 0x20),
    bg_raised: Color32::from_rgb(0x25, 0x26, 0x2a),
    bg_input: Color32::from_rgb(0x13, 0x14, 0x15),
    bg_canvas: Color32::from_rgb(0x0f, 0x10, 0x11),
    border: Color32::from_rgb(0x2a, 0x2c, 0x30),
    border_strong: Color32::from_rgb(0x3b, 0x3e, 0x44),
    text: Color32::from_rgb(0xd7, 0xd9, 0xdc),
    text_dim: Color32::from_rgb(0x9b, 0x9f, 0xa6),
    text_faint: Color32::from_rgb(0x69, 0x6d, 0x74),
    accent: Color32::from_rgb(0xe9, 0xa4, 0x3c),
    accent_text: Color32::from_rgb(0x1a, 0x13, 0x07),
    guide: Color32::from_rgb(0x4f, 0xb7, 0xa8),
    danger: Color32::from_rgb(0xe5, 0x5a, 0x50),
    warn: Color32::from_rgb(0xe0, 0xb3, 0x42),
    ok: Color32::from_rgb(0x6c, 0xbf, 0x73),
    hover: Color32::from_rgb(0x2e, 0x30, 0x35),
};

pub const LIGHT: Palette = Palette {
    bg_app: Color32::from_rgb(0xe6, 0xe7, 0xe9),
    bg_panel: Color32::from_rgb(0xf1, 0xf2, 0xf3),
    bg_raised: Color32::from_rgb(0xff, 0xff, 0xff),
    bg_input: Color32::from_rgb(0xff, 0xff, 0xff),
    bg_canvas: Color32::from_rgb(0xd5, 0xd7, 0xda),
    border: Color32::from_rgb(0xcd, 0xd0, 0xd4),
    border_strong: Color32::from_rgb(0xb2, 0xb6, 0xbc),
    text: Color32::from_rgb(0x1f, 0x21, 0x24),
    text_dim: Color32::from_rgb(0x5a, 0x5f, 0x66),
    text_faint: Color32::from_rgb(0x8b, 0x90, 0x96),
    accent: Color32::from_rgb(0xc9, 0x7d, 0x0e),
    accent_text: Color32::from_rgb(0xff, 0xff, 0xff),
    guide: Color32::from_rgb(0x1f, 0x93, 0x84),
    danger: Color32::from_rgb(0xc9, 0x3b, 0x32),
    warn: Color32::from_rgb(0xa8, 0x7a, 0x0a),
    ok: Color32::from_rgb(0x2f, 0x93, 0x3a),
    hover: Color32::from_rgb(0xe0, 0xe2, 0xe5),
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
    let r = CornerRadius::same(3);
    v.dark_mode = dark;
    v.panel_fill = p.bg_panel;
    v.window_fill = p.bg_panel;
    v.extreme_bg_color = p.bg_input;
    v.faint_bg_color = p.bg_raised;
    v.code_bg_color_hack(p.bg_input);
    v.window_stroke = Stroke::new(1.0, p.border_strong);
    v.window_corner_radius = CornerRadius::same(6);
    v.menu_corner_radius = CornerRadius::same(5);
    v.window_shadow = egui::epaint::Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(if dark { 110 } else { 50 }) };
    v.popup_shadow = egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(if dark { 100 } else { 40 }) };
    v.selection.bg_fill = p.accent.gamma_multiply(0.28);
    v.selection.stroke = Stroke::new(1.0, p.accent);
    v.hyperlink_color = p.accent;
    v.warn_fg_color = p.warn;
    v.error_fg_color = p.danger;
    v.override_text_color = None;
    v.weak_text_alpha = 0.6;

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

    w.hovered.bg_fill = p.hover;
    w.hovered.weak_bg_fill = p.hover;
    w.hovered.bg_stroke = Stroke::new(1.0, p.border_strong);
    w.hovered.fg_stroke = Stroke::new(1.0, p.text);
    w.hovered.corner_radius = r;
    w.hovered.expansion = 0.0;

    w.active.bg_fill = p.accent.gamma_multiply(0.35);
    w.active.weak_bg_fill = p.accent.gamma_multiply(0.35);
    w.active.bg_stroke = Stroke::new(1.0, p.accent);
    w.active.fg_stroke = Stroke::new(1.0, p.text);
    w.active.corner_radius = r;
    w.active.expansion = 0.0;

    w.open.bg_fill = p.hover;
    w.open.weak_bg_fill = p.hover;
    w.open.bg_stroke = Stroke::new(1.0, p.border_strong);
    w.open.fg_stroke = Stroke::new(1.0, p.text);
    w.open.corner_radius = r;

    ctx.set_visuals_of(if dark { egui::Theme::Dark } else { egui::Theme::Light }, v);
    ctx.set_theme(if dark { egui::Theme::Dark } else { egui::Theme::Light });

    ctx.all_styles_mut(|style| {
        // plain labels are not text fields: no I-beam cursor over headings, logo or status bar (code views opt back in)
        style.interaction.selectable_labels = false;
        style.spacing.item_spacing = Vec2::new(6.0, 5.0);
        style.spacing.button_padding = Vec2::new(8.0, 3.0);
        style.spacing.interact_size = Vec2::new(28.0, 22.0);
        style.spacing.indent = 14.0;
        style.spacing.window_margin = Margin::same(10);
        style.spacing.menu_margin = Margin::same(4);
        style.spacing.combo_width = 90.0;
        style.spacing.scroll.floating = true;
        style.spacing.scroll.bar_width = 6.0;
        style.spacing.scroll.floating_width = 4.0;
        style.spacing.scroll.floating_allocated_width = 6.0;
        style.spacing.slider_width = 120.0;
        style.spacing.slider_rail_height = 4.0;
        style.text_styles.insert(TextStyle::Body, FontId::new(13.0, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Button, FontId::new(13.0, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Small, FontId::new(11.0, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Heading, FontId::new(15.0, FontFamily::Name(SEMIBOLD.into())));
        style.text_styles.insert(TextStyle::Monospace, FontId::new(12.0, FontFamily::Monospace));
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

/// A flat icon button; `active` draws it in the accent colour.
pub fn icon_button(ui: &mut Ui, glyph: &str, tip: &str, active: bool) -> Response {
    let p = pal(ui);
    let size = Vec2::splat(24.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        if active {
            ui.painter().rect_filled(rect, 3.0, p.accent.gamma_multiply(0.22));
        } else if hovered {
            ui.painter().rect_filled(rect, 3.0, p.hover);
        }
        let color = if !ui.is_enabled() {
            p.text_faint
        } else if active {
            p.accent
        } else if hovered {
            p.text
        } else {
            p.text_dim
        };
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, glyph, FontId::new(15.0, FontFamily::Name(ICON_FAMILY.into())), color);
    }
    resp.on_hover_text(tip)
}

/// Small icon-only button without a hit box larger than the glyph (for rows).
pub fn tiny_icon(ui: &mut Ui, glyph: &str, tip: &str, color: Color32) -> Response {
    let size = Vec2::splat(18.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let c = if resp.hovered() { pal(ui).text } else { color };
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, glyph, FontId::new(13.0, FontFamily::Name(ICON_FAMILY.into())), c);
    resp.on_hover_text(tip)
}

pub fn text_button(ui: &mut Ui, text: &str, primary: bool) -> Response {
    let p = pal(ui);
    if primary {
        let b = egui::Button::new(RichText::new(text).color(p.accent_text).family(FontFamily::Name(MEDIUM.into()))).fill(p.accent).stroke(Stroke::NONE);
        ui.add(b)
    } else {
        ui.add(egui::Button::new(text))
    }
}

pub fn separator_v(ui: &mut Ui) {
    let p = pal(ui);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(7.0, 20.0), Sense::hover());
    ui.painter().line_segment([rect.center_top() + Vec2::new(0.0, 3.0), rect.center_bottom() - Vec2::new(0.0, 3.0)], Stroke::new(1.0, p.border));
}

/// Pill-shaped switch.
pub fn toggle(ui: &mut Ui, on: &mut bool) -> Response {
    let p = pal(ui);
    let size = Vec2::new(28.0, 16.0);
    let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool_responsive(resp.id, *on);
    let bg = lerp_color(p.bg_input, p.accent, t);
    ui.painter().rect_filled(rect, 8.0, bg);
    ui.painter().rect_stroke(rect, 8.0, Stroke::new(1.0, if *on { p.accent } else { p.border_strong }), egui::StrokeKind::Inside);
    let x = rect.left() + 8.0 + t * 12.0;
    ui.painter().circle_filled(egui::pos2(x, rect.center().y), 5.5, if *on { p.accent_text } else { p.text_dim });
    resp
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

/// Selectable chip (used for states / flags).
pub fn chip(ui: &mut Ui, text: &str, selected: bool) -> Response {
    let p = pal(ui);
    let galley = ui.painter().layout_no_wrap(text.to_string(), FontId::new(12.0, FontFamily::Proportional), p.text);
    let size = Vec2::new(galley.size().x + 14.0, 20.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let (bg, fg, stroke) = if selected {
        (p.accent.gamma_multiply(0.22), p.accent, p.accent.gamma_multiply(0.7))
    } else if resp.hovered() {
        (p.hover, p.text, p.border_strong)
    } else {
        (p.bg_raised, p.text_dim, p.border)
    };
    ui.painter().rect(rect, 10.0, bg, Stroke::new(1.0, stroke), egui::StrokeKind::Inside);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, FontId::new(12.0, FontFamily::Proportional), fg);
    resp
}

/// Selectable chip with an optional property count; marked chips get a subtle accent tint.
pub fn chip_mark(ui: &mut Ui, text: &str, selected: bool, count: usize) -> Response {
    let p = pal(ui);
    let label = if count > 0 { format!("{text} {count}") } else { text.to_string() };
    let galley = ui.painter().layout_no_wrap(label.clone(), FontId::new(12.0, FontFamily::Proportional), p.text);
    let size = Vec2::new(galley.size().x + 14.0, 20.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let marked = count > 0;
    let (bg, fg, stroke) = if selected {
        (p.accent.gamma_multiply(0.22), p.accent, p.accent.gamma_multiply(0.7))
    } else if resp.hovered() {
        (p.hover, p.text, p.border_strong)
    } else if marked {
        (p.accent.gamma_multiply(0.08), p.text, p.accent.gamma_multiply(0.45))
    } else {
        (p.bg_raised, p.text_dim, p.border)
    };
    ui.painter().rect(rect, 10.0, bg, Stroke::new(1.0, stroke), egui::StrokeKind::Inside);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, FontId::new(12.0, FontFamily::Proportional), fg);
    resp
}

/// Section header with collapse arrow. Returns whether the body should be shown.
pub fn section_header(ui: &mut Ui, id: &str, title: &str, default_open: bool, right: impl FnOnce(&mut Ui)) -> bool {
    let p = pal(ui);
    let id = ui.make_persistent_id(id);
    let mut open = ui.data_mut(|d| *d.get_persisted_mut_or(id, default_open));
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, 0.0, p.hover.gamma_multiply(0.5));
    }
    if resp.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_persisted(id, open));
    }
    ui.painter().text(
        rect.left_center() + Vec2::new(10.0, 0.0),
        Align2::LEFT_CENTER,
        if open { crate::icons::CHEVRON_DOWN } else { crate::icons::CHEVRON_RIGHT },
        FontId::new(12.0, FontFamily::Name(ICON_FAMILY.into())),
        p.text_dim,
    );
    ui.painter().text(rect.left_center() + Vec2::new(26.0, 0.0), Align2::LEFT_CENTER, title, FontId::new(12.0, FontFamily::Name(SEMIBOLD.into())), p.text);
    // right side widgets
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(6.0, 0.0))).layout(egui::Layout::right_to_left(egui::Align::Center)));
    right(&mut child);
    ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, p.border));
    open
}

