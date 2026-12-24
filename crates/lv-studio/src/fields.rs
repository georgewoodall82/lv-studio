//! Reusable property editors, driven by the registry's `PropKind`.

use eframe::egui::{self, color_picker::Alpha, Align, Color32, DragValue, FontFamily, FontId, Layout, Response, RichText, Sense, Stroke, TextEdit, Ui, Vec2};
use serde_json::{json, Value};

use lvs_core::model::Project;
use lvs_core::palette::{self, parse_color};
use lvs_core::registry::{self, PropKind};

use crate::glyphfont::{GlyphChoice, GlyphFont};
use crate::symbols;
use crate::icons;
use crate::theme::{self, pal};

/// Turn any hashable salt into an egui `Id`.
pub fn sid(salt: &impl std::hash::Hash) -> egui::Id {
    use std::hash::Hasher;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    salt.hash(&mut h);
    egui::Id::new(h.finish())
}

pub const LABEL_W: f32 = theme::LABEL_W;

#[derive(Default, Clone)]
pub struct Refs {
    pub screens: Vec<String>,
    pub widgets: Vec<String>,
    pub variables: Vec<(String, String)>,
    pub images: Vec<String>,
    pub fonts: Vec<String>,
    pub glyphs: Vec<GlyphChoice>,
    pub animations: Vec<String>,
    pub styles: Vec<String>,
}

impl Refs {
    pub fn from_project(p: &Project, dir: Option<&std::path::Path>) -> Refs {
        let mut widgets = vec![];
        for s in &p.screens {
            s.walk(&mut |w, _| widgets.push(w.name.clone()));
        }
        Refs {
            screens: p.screens.iter().map(|s| s.name.clone()).collect(),
            widgets,
            variables: p.variables.iter().map(|v| (v.name.clone(), v.kind.clone())).collect(),
            images: p.assets.iter().filter(|a| a.kind == "image").map(|a| a.name.clone()).collect(),
            fonts: p.assets.iter().filter(|a| a.kind == "font").map(|a| a.name.clone()).collect(),
            glyphs: glyph_choices(p, dir),
            animations: p.animations.iter().map(|a| a.name.clone()).collect(),
            styles: p.styles.iter().map(|s| s.name.clone()).collect(),
        }
    }
}

/// The named glyphs of the font assets, one per name (the first definition wins, as in the export).
fn glyph_choices(p: &Project, dir: Option<&std::path::Path>) -> Vec<GlyphChoice> {
    let mut map = p.glyph_map();
    let mut out = vec![];
    for a in p.assets.iter().filter(|a| a.kind == "font") {
        for g in &a.glyphs {
            if let Some(ch) = map.remove(&g.name) {
                out.push(GlyphChoice { name: g.name.clone(), ch, font: lvs_core::assets::resolve_path(dir, &a.path) });
            }
        }
    }
    out
}

/// Label on the left, editor on the right (one label column and row height for every form).
pub fn row<R>(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = theme::S3;
        ui.spacing_mut().interact_size.y = theme::H_MD;
        let p = pal(ui);
        ui.allocate_ui_with_layout(Vec2::new(LABEL_W, theme::H_MD), Layout::left_to_right(Align::Center), |ui| {
            ui.set_min_size(Vec2::new(LABEL_W, theme::H_MD));
            let font = FontId::new(theme::FS_BODY_SMALL, FontFamily::Proportional);
            let measured = ui.painter().layout_no_wrap(label.to_string(), font, p.text_dim).size().x;
            let r = ui.add(egui::Label::new(theme::body_small(label).color(p.text_dim)).truncate());
            if measured > LABEL_W {
                let _ = r.on_hover_text(label);
            }
        });
        add(ui)
    })
    .inner
}

/// A form row with a wrapping caption hint below the editor.
pub fn row_hint<R>(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui) -> R, help: &str) -> R {
    let r = row(ui, label, add);
    if !help.is_empty() {
        let text = theme::caption(ui, help);
        hint_at(ui, text, LABEL_W + theme::S3);
    }
    r
}

fn fill_width(ui: &Ui) -> f32 {
    (ui.available_width() - 2.0).max(40.0)
}

/// `LV_RADIUS_CIRCLE`, the top of the radius range.
pub const RADIUS_CIRCLE: i64 = 0x7fff;

pub fn radius_text(n: f64) -> String {
    if n >= RADIUS_CIRCLE as f64 {
        "Circle".into()
    } else {
        format!("{n}")
    }
}

pub fn int_edit(ui: &mut Ui, v: &mut i64, min: i64, max: i64) -> bool {
    let w = fill_width(ui);
    let mut val = *v;
    let mut drag = DragValue::new(&mut val).range(min..=max).speed(if max - min > 1000 { 1.0 } else { 0.5 });
    if (min, max) == (0, RADIUS_CIRCLE) {
        drag = drag.custom_formatter(|n, _| radius_text(n));
    }
    let r = ui.add_sized([w, theme::H_MD], drag);
    if r.changed() {
        *v = val;
        true
    } else {
        false
    }
}

pub fn float_edit(ui: &mut Ui, v: &mut f64, min: f64, max: f64) -> bool {
    let w = fill_width(ui);
    ui.add_sized([w, theme::H_MD], DragValue::new(v).range(min..=max).speed(0.5).max_decimals(2)).changed()
}

pub fn enum_combo(ui: &mut Ui, id: impl std::hash::Hash, enum_name: &str, value: &mut String) -> bool {
    let Some(def) = registry::enum_def(enum_name) else { return false };
    let mut changed = false;
    let w = fill_width(ui);
    egui::ComboBox::from_id_salt(sid(&id)).width(w - 4.0).truncate().selected_text(def.label(value)).show_ui(ui, |ui| {
        for (v, label) in def.items {
            if ui.selectable_label(value == v, *label).clicked() {
                *value = v.to_string();
                changed = true;
            }
        }
    });
    changed
}

pub fn name_combo(ui: &mut Ui, id: impl std::hash::Hash, names: &[String], value: &mut String, allow_empty: bool) -> bool {
    let mut changed = false;
    let w = fill_width(ui);
    let shown = if value.is_empty() { "—".to_string() } else { value.clone() };
    egui::ComboBox::from_id_salt(sid(&id)).width(w - 4.0).truncate().selected_text(shown).show_ui(ui, |ui| {
        if allow_empty && ui.selectable_label(value.is_empty(), "—").clicked() {
            value.clear();
            changed = true;
        }
        for n in names {
            if ui.selectable_label(value == n, n).clicked() {
                *value = n.clone();
                changed = true;
            }
        }
    });
    changed
}

pub fn flags_edit(ui: &mut Ui, enum_name: &str, value: &mut Vec<String>) -> bool {
    let Some(def) = registry::enum_def(enum_name) else { return false };
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        for (v, label) in def.items {
            let on = value.iter().any(|x| x == v);
            if theme::chip(ui, label, on).clicked() {
                if on {
                    value.retain(|x| x != v);
                } else {
                    value.push(v.to_string());
                }
                changed = true;
            }
        }
    });
    changed
}

/// What the list under a text field offers.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Mode {
    /// The named glyphs of the project's fonts, while `\N` is being typed.
    #[default]
    Glyphs,
    /// LVGL's built-in symbols, while `{` is being typed.
    Symbols,
    /// Both, from the button beside the field.
    All,
}

fn is_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

/// The `\N`, `\N{par` or `{par` just before `cursor` (a character index): what it asks for, where it starts and the
/// part of the name typed.
fn query(text: &str, cursor: usize) -> Option<(Mode, usize, String)> {
    let chars: Vec<char> = text.chars().take(cursor).collect();
    // `\\N` is a literal backslash followed by an N
    let escapes = |at: usize| chars.len() >= at + 2 && chars[at] == '\\' && chars[at + 1] == 'N' && chars[..at].iter().rev().take_while(|c| **c == '\\').count() % 2 == 0;
    if cursor >= 2 && chars.len() == cursor && escapes(cursor - 2) {
        return Some((Mode::Glyphs, cursor - 2, String::new()));
    }
    let typed = chars.iter().rev().take_while(|c| is_name_char(**c)).count();
    let name: String = chars[chars.len() - typed..].iter().collect();
    let brace = (chars.len() - typed).checked_sub(1).filter(|&at| chars[at] == '{')?;
    if brace >= 2 && chars[brace - 2] == '\\' && chars[brace - 1] == 'N' {
        return escapes(brace - 2).then_some((Mode::Glyphs, brace - 2, name));
    }
    Some((Mode::Symbols, brace, name))
}

/// Replace `start..cursor`, and the rest of a `{name}` the cursor was inside, with `token`; returns the new text and
/// cursor.
fn insert_token(text: &str, start: usize, cursor: usize, token: &str) -> (String, usize) {
    let mut out: String = text.chars().take(start).collect();
    out.push_str(token);
    let mut rest: String = text.chars().skip(cursor).collect();
    if text.chars().skip(start).take(cursor - start).any(|c| c == '{') {
        if let Some(tail) = rest.trim_start_matches(is_name_char).strip_prefix('}') {
            rest = tail.to_string();
        }
    }
    out.push_str(&rest);
    (out, start + token.chars().count())
}

#[derive(Clone)]
enum Picture<'a> {
    Glyph(&'a GlyphChoice),
    Symbol(usize),
}

/// One line of the list: its name, what choosing it writes, and its picture.
struct Entry<'a> {
    name: &'a str,
    token: String,
    picture: Picture<'a>,
}

fn entries<'a>(mode: Mode, typed: &str, glyphs: &'a [GlyphChoice]) -> Vec<Entry<'a>> {
    let typed = typed.to_lowercase();
    let mut out = vec![];
    if mode != Mode::Symbols {
        let found = glyphs.iter().filter(|g| g.name.to_lowercase().contains(&typed));
        out.extend(found.map(|g| Entry { name: &g.name, token: format!("\\N{{{}}}", g.name), picture: Picture::Glyph(g) }));
    }
    if mode != Mode::Glyphs {
        let found = palette::SYMBOLS.iter().enumerate().filter(|(_, (n, _))| n.contains(&typed));
        out.extend(found.map(|(i, (n, _))| Entry { name: n, token: format!("{{{n}}}"), picture: Picture::Symbol(i) }));
    }
    out
}

#[derive(Clone, Default)]
struct Picker {
    mode: Mode,
    start: usize,
    cursor: usize,
    name: String,
    selected: usize,
    hovered: bool,
}

/// A text field that offers glyphs and symbols: as `\N` or `{` is typed, or from the button beside it.
pub fn text_edit(ui: &mut Ui, salt: impl std::hash::Hash, v: &mut String, multiline: bool, glyphs: &[GlyphChoice]) -> bool {
    let mut shown = palette::symbols_to_tokens(v);
    let w = (fill_width(ui) - theme::TINY_ICON_HIT - ui.spacing().item_spacing.x).max(40.0);
    let id = sid(&salt).with("text-edit");
    let picker_id = id.with("picker");
    let mut picker: Option<Picker> = ui.ctx().data(|d| d.get_temp(picker_id));

    // the list takes the arrows and Enter before the text field sees them
    let mut chosen: Option<String> = None;
    let mut moved = false;
    if let Some(pk) = picker.as_mut().filter(|_| ui.ctx().memory(|m| m.has_focus(id))) {
        let found = entries(pk.mode, &pk.name, glyphs);
        if !found.is_empty() {
            ui.input_mut(|i| {
                if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown) {
                    pk.selected = (pk.selected + 1) % found.len();
                    moved = true;
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp) {
                    pk.selected = (pk.selected + found.len() - 1) % found.len();
                    moved = true;
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::Enter) {
                    chosen = found.get(pk.selected).map(|e| e.token.clone());
                }
            });
        }
    }

    let (r, button) = ui
        .horizontal_top(|ui| {
            let edit = if multiline { TextEdit::multiline(&mut shown).desired_rows(3).font(egui::TextStyle::Body) } else { TextEdit::singleline(&mut shown) };
            let r = ui.add_sized([w, if multiline { 54.0 } else { theme::H_MD }], edit.id(id));
            let color = pal(ui).text_dim;
            let button = theme::tiny_icon(ui, icons::SPARKLES, "Insert a symbol or glyph (or type { or \\N)", color);
            (r, button)
        })
        .inner;
    let mut changed = r.changed();
    let cursor_now = |ctx: &egui::Context| TextEdit::load_state(ctx, id).and_then(|s| s.cursor.char_range()).map(|c| c.primary.index.0);

    // where the cursor is now decides whether the list is open
    if r.has_focus() {
        picker = cursor_now(ui.ctx()).and_then(|cursor| {
            let (mode, start, name) = query(&shown, cursor)?;
            let selected = picker.as_ref().filter(|p| p.start == start && p.name == name).map_or(0, |p| p.selected);
            Some(Picker { mode, start, cursor, name, selected, hovered: false })
        });
    } else if !picker.as_ref().is_some_and(|p| p.mode == Mode::All || p.hovered) {
        // a click in the list takes the focus away: keep it open while the pointer is on it
        picker = None;
    }
    if button.clicked() {
        if picker.as_ref().is_some_and(|p| p.mode == Mode::All) {
            picker = None;
        } else {
            // at the place the cursor was left, else the end
            let length = shown.chars().count();
            let at = cursor_now(ui.ctx()).unwrap_or(length).min(length);
            picker = Some(Picker { mode: Mode::All, start: at, cursor: at, ..Default::default() });
            ui.ctx().memory_mut(|m| m.surrender_focus(id));
        }
    }

    // a `{` that starts no symbol name is just a brace
    if picker.as_ref().is_some_and(|p| p.mode == Mode::Symbols && entries(p.mode, &p.name, glyphs).is_empty()) {
        picker = None;
    }

    let mut close = false;
    if let Some(pk) = picker.as_mut() {
        let found = entries(pk.mode, &pk.name, glyphs);
        let list = egui::Popup::from_response(&r).id(picker_id.with("popup")).open(true).close_behavior(egui::PopupCloseBehavior::IgnoreClicks).show(|ui| {
            ui.set_min_width(w);
            if pk.mode == Mode::Glyphs && found.is_empty() {
                let text = if glyphs.is_empty() { "No named glyphs yet: add them to a font in Assets, or type { for built-in symbols" } else { "No glyph with that name" };
                ui.label(theme::muted(ui, text));
            }
            egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                let mut symbols_headed = false;
                for (n, e) in found.iter().enumerate() {
                    if matches!(e.picture, Picture::Symbol(_)) && !symbols_headed {
                        ui.label(theme::muted(ui, "Symbols (Montserrat fonts)"));
                        symbols_headed = true;
                    }
                    ui.horizontal(|ui| {
                        let color = pal(ui).text;
                        match e.picture {
                            Picture::Symbol(i) => symbols::show(ui, i, 18.0, color),
                            Picture::Glyph(g) => match GlyphFont::load(ui.ctx(), &g.font) {
                                Some(f) => {
                                    f.show(ui, g.ch, 18.0, color);
                                }
                                None => {
                                    ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                                }
                            },
                        }
                        let line = ui.selectable_label(n == pk.selected && pk.mode != Mode::All, e.name);
                        if moved && n == pk.selected {
                            line.scroll_to_me(None);
                        }
                        if line.clicked() {
                            chosen = Some(e.token.clone());
                        }
                    });
                }
            });
        });
        let pointer = ui.input(|i| i.pointer.latest_pos());
        pk.hovered = list.is_some_and(|l| pointer.is_some_and(|p| l.response.rect.contains(p)));
        // the list opened by the button stays until a press elsewhere or Escape
        if pk.mode == Mode::All {
            let elsewhere = ui.input(|i| i.pointer.any_pressed()) && !pk.hovered && !pointer.is_some_and(|p| button.rect.contains(p));
            close = elsewhere || ui.input(|i| i.key_pressed(egui::Key::Escape));
        }
    }

    if let (Some(token), Some(pk)) = (chosen, picker.as_ref()) {
        let (text, cursor) = insert_token(&shown, pk.start, pk.cursor, &token);
        shown = text;
        changed = true;
        let mut state = TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
        state.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(cursor))));
        TextEdit::store_state(ui.ctx(), id, state);
        ui.ctx().memory_mut(|m| m.request_focus(id));
        close = true;
    }
    ui.ctx().data_mut(|d| match picker.filter(|_| !close) {
        Some(pk) => {
            d.insert_temp(picker_id, pk);
        }
        None => d.remove::<Picker>(picker_id),
    });

    if changed {
        *v = palette::tokens_to_symbols(&shown);
    }
    changed
}

/// A single-line rename field with a persistent draft, kept per `key` in egui's temp data so
/// typing survives frames. While unfocused the draft follows `current`; Escape restores it;
/// Enter or losing focus runs `commit` with the draft (the validated rename op). If `commit`
/// rejects the name, the draft is restored to `current` and the error is returned for the caller
/// to show. `add` draws the text field using the draft and the stable edit id.
/// Returns `None` when nothing was committed, or the commit result (`Ok(new_name)` / `Err(error)`).
pub fn rename_edit(
    ui: &mut Ui,
    key: impl std::hash::Hash,
    current: &str,
    commit: impl FnOnce(&str) -> Result<String, String>,
    add: impl FnOnce(&mut Ui, &mut String, egui::Id) -> Response,
) -> Option<Result<String, String>> {
    let draft_id = sid(&key).with("rename-draft");
    let edit_id = sid(&key).with("rename-edit");
    let focused = ui.ctx().memory(|m| m.has_focus(edit_id));
    let mut draft: String = ui.ctx().data(|d| d.get_temp::<String>(draft_id)).unwrap_or_else(|| current.to_string());
    if !focused && draft != current {
        draft = current.to_string();
    }
    let r = add(ui, &mut draft, edit_id);
    let mut outcome = None;
    if focused && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        draft = current.to_string();
        r.surrender_focus();
    } else {
        let enter = focused && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if (r.lost_focus() || enter) && draft != current {
            if enter {
                r.surrender_focus();
            }
            match commit(&draft) {
                Ok(now) => {
                    draft = now.clone();
                    outcome = Some(Ok(now));
                }
                Err(e) => {
                    draft = current.to_string();
                    outcome = Some(Err(e));
                }
            }
        }
    }
    ui.ctx().data_mut(|d| d.insert_temp(draft_id, draft));
    outcome
}

/// Commit a valid hex draft, returning its canonical `#RRGGBB` form.
fn commit_hex_draft(draft: &str, hex: &mut String) -> Option<String> {
    let [r, g, b] = palette::parse_hex_rgb(draft)?;
    let c = ((r as u32) << 16) | ((g as u32) << 8) | b as u32;
    let canonical = palette::color_to_hex(c);
    *hex = canonical.clone();
    Some(canonical)
}

/// Shared behaviour of the row and popup hex fields: commit valid drafts as they are typed,
/// cancel on Escape, and normalize (or drop an incomplete draft) when the field loses focus.
fn hex_edit_response(ui: &Ui, r: &Response, buf: &mut String, hex: &mut String, changed: &mut bool) {
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) && r.has_focus() {
        *buf = palette::color_to_hex(parse_color(hex).unwrap_or(0));
        r.surrender_focus();
        return;
    }
    if r.changed() && commit_hex_draft(buf, hex).is_some() {
        *changed = true;
    }
    if r.lost_focus() {
        *buf = palette::color_to_hex(parse_color(hex).unwrap_or(0));
    }
}

/// Color swatch with a live editable hex field and a Material palette / picker popup.
pub fn color_edit(ui: &mut Ui, id: impl std::hash::Hash + Copy, hex: &mut String) -> bool {
    let p = pal(ui);
    let mut changed = false;
    let mut rgb = parse_color(hex).unwrap_or(0);
    let mut col = Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8);
    let edit_id = sid(&id).with("hex-edit");
    let row_id = edit_id.with("row");
    let popup_id = edit_id.with("popup");
    // One draft for both fields; only clobber it when neither is being edited and `hex` changed elsewhere.
    let editing = ui.ctx().memory(|m| m.has_focus(row_id) || m.has_focus(popup_id));
    let mut buf: String = ui.data(|d| d.get_temp::<String>(edit_id)).unwrap_or_default();
    let buf_rgb = palette::parse_hex_rgb(&buf).map(|[r, g, b]| ((r as u32) << 16) | ((g as u32) << 8) | b as u32);
    if !editing && buf_rgb != Some(rgb) {
        buf = palette::color_to_hex(rgb);
    }

    let w = fill_width(ui);
    let focused = ui.ctx().memory(|m| m.has_focus(row_id));
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 22.0), Sense::hover());
    ui.painter().rect(rect, 3.0, p.bg_input, Stroke::new(1.0, if focused { p.focus } else if resp.hovered() { p.border_strong } else { p.border }), egui::StrokeKind::Inside);
    let sw = egui::Rect::from_min_size(rect.min + Vec2::new(3.0, 3.0), Vec2::new(24.0, 16.0));
    let sw_resp = ui.interact(sw, sid(&id).with("swatch"), Sense::click());
    ui.painter().rect(sw, 2.0, col, Stroke::new(1.0, Color32::from_black_alpha(80)), egui::StrokeKind::Inside);
    let hex_rect = egui::Rect::from_min_size(rect.min + Vec2::new(32.0, 1.0), Vec2::new((rect.width() - 34.0).max(20.0), 20.0));
    let r = ui.put(
        hex_rect,
        TextEdit::singleline(&mut buf)
            .id(row_id)
            .desired_width(hex_rect.width())
            .font(egui::TextStyle::Monospace)
            .frame(egui::Frame::NONE)
            .vertical_align(egui::Align::Center)
            .margin(egui::Margin::symmetric(4, 0)),
    );
    hex_edit_response(ui, &r, &mut buf, &mut *hex, &mut changed);
    rgb = parse_color(hex).unwrap_or(0);
    col = Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8);

    let popup = egui::Popup::from_toggle_button_response(&sw_resp).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).id(sid(&id).with("popup"));
    popup.show(|ui| {
        ui.set_width(236.0);
        ui.spacing_mut().item_spacing = Vec2::new(2.0, 2.0);
        // Material palette, main shades on top, expandable shades below
        ui.label(theme::muted(ui, "LVGL palette"));
        for shade in [5usize, 2, 8] {
            ui.horizontal(|ui| {
                for (_, shades) in palette::PALETTE {
                    let c = shades[shade];
                    let (r, rr) = ui.allocate_exact_size(Vec2::new(11.0, 11.0), Sense::click());
                    ui.painter().rect_filled(r, 2.0, Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8));
                    if rr.clicked() {
                        *hex = palette::color_to_hex(c);
                        buf = hex.clone();
                        col = Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8);
                        changed = true;
                    }
                    rr.on_hover_text(palette::color_to_hex(c));
                }
            });
        }
        ui.add_space(4.0);
        // quick neutrals
        ui.horizontal(|ui| {
            for c in [0x000000u32, 0x1A1A1A, 0x333333, 0x666666, 0x999999, 0xCCCCCC, 0xEEEEEE, 0xFFFFFF] {
                let (r, rr) = ui.allocate_exact_size(Vec2::new(24.0, 14.0), Sense::click());
                ui.painter().rect(r, 2.0, Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8), Stroke::new(1.0, Color32::from_gray(80)), egui::StrokeKind::Inside);
                if rr.clicked() {
                    *hex = palette::color_to_hex(c);
                    buf = hex.clone();
                    col = Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8);
                    changed = true;
                }
            }
        });
        ui.add_space(6.0);
        let mut c32 = col;
        if egui::color_picker::color_picker_color32(ui, &mut c32, Alpha::Opaque) {
            let c = ((c32.r() as u32) << 16) | ((c32.g() as u32) << 8) | c32.b() as u32;
            *hex = palette::color_to_hex(c);
            buf = hex.clone();
            changed = true;
        }
        ui.horizontal(|ui| {
            ui.label(theme::muted(ui, "Hex"));
            let r = ui.add(TextEdit::singleline(&mut buf).id(popup_id).desired_width(90.0).font(egui::TextStyle::Monospace));
            hex_edit_response(ui, &r, &mut buf, &mut *hex, &mut changed);
        });
    });
    ui.data_mut(|d| d.insert_temp(edit_id, buf));
    changed
}

pub fn font_edit(ui: &mut Ui, id: impl std::hash::Hash, value: &mut String, refs: &Refs) -> bool {
    let mut changed = false;
    let w = fill_width(ui);
    let is_ttf = value.starts_with("ttf:");
    let shown = if is_ttf { value.replacen("ttf:", "", 1).replace(':', " · ") + " px" } else { value.replace('_', " ") };
    egui::ComboBox::from_id_salt(sid(&id)).width(w - 4.0).truncate().selected_text(shown).show_ui(ui, |ui| {
        for f in registry::BUILTIN_FONTS {
            if ui.selectable_label(value == f, f.replace('_', " ")).clicked() {
                *value = f.to_string();
                changed = true;
            }
        }
        for a in &refs.fonts {
            for px in [12, 14, 16, 18, 20, 24, 28, 32, 40, 48, 64] {
                let k = format!("ttf:{a}:{px}");
                if ui.selectable_label(*value == k, format!("{a} · {px} px")).clicked() {
                    *value = k;
                    changed = true;
                }
            }
        }
    });
    changed
}

pub fn image_edit(ui: &mut Ui, id: impl std::hash::Hash, value: &mut String, refs: &Refs) -> bool {
    let mut changed = false;
    let w = fill_width(ui);
    let is_symbol = value.chars().next().map(|c| c as u32 >= 0xE000).unwrap_or(false);
    let shown = if value.is_empty() { "None".to_string() } else if is_symbol { palette::symbols_to_tokens(value) } else { value.clone() };
    egui::ComboBox::from_id_salt(sid(&id)).width(w - 4.0).truncate().selected_text(shown).show_ui(ui, |ui| {
        if ui.selectable_label(value.is_empty(), "None").clicked() {
            value.clear();
            changed = true;
        }
        for n in &refs.images {
            if ui.selectable_label(value == n, n).clicked() {
                *value = n.clone();
                changed = true;
            }
        }
        ui.separator();
        ui.label(theme::muted(ui, "Symbols"));
        egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
            for (name, cp) in palette::SYMBOLS {
                let g = char::from_u32(*cp).unwrap().to_string();
                if ui.selectable_label(*value == g, format!("{{{name}}}")).clicked() {
                    *value = g;
                    changed = true;
                }
            }
        });
    });
    changed
}

/// Editor for a property value of the given kind. `salt` must be unique per property.
pub fn edit_kind(ui: &mut Ui, salt: impl std::hash::Hash + Copy, kind: &PropKind, value: &mut Value, refs: &Refs) -> bool {
    let mut changed = false;
    match kind {
        PropKind::Int { min, max } => {
            let mut n = value.as_i64().or_else(|| value.as_f64().map(|f| f.round() as i64)).unwrap_or(0);
            if int_edit(ui, &mut n, *min, *max) {
                *value = json!(n);
                changed = true;
            }
        }
        PropKind::Float { min, max } => {
            let mut n = value.as_f64().unwrap_or(0.0);
            if float_edit(ui, &mut n, *min, *max) {
                *value = json!(n);
                changed = true;
            }
        }
        PropKind::Bool => {
            let mut b = value.as_bool().unwrap_or(false);
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                if theme::toggle(ui, &mut b).changed() {
                    *value = json!(b);
                    changed = true;
                }
            });
        }
        PropKind::Text | PropKind::Multiline => {
            let mut s = value.as_str().unwrap_or("").to_string();
            if text_edit(ui, salt, &mut s, matches!(kind, PropKind::Multiline), &refs.glyphs) {
                *value = json!(s);
                changed = true;
            }
        }
        PropKind::Color => {
            let mut s = value.as_str().unwrap_or("#000000").to_string();
            if color_edit(ui, salt, &mut s) {
                *value = json!(s);
                changed = true;
            }
        }
        PropKind::Enum(e) => {
            let mut s = value.as_str().unwrap_or("").to_string();
            if enum_combo(ui, salt, e, &mut s) {
                *value = json!(s);
                changed = true;
            }
        }
        PropKind::Flags(e) => {
            let mut v: Vec<String> = value.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            if flags_edit(ui, e, &mut v) {
                *value = json!(v);
                changed = true;
            }
        }
        PropKind::Image => {
            let mut s = value.as_str().unwrap_or("").to_string();
            if image_edit(ui, salt, &mut s, refs) {
                *value = json!(s);
                changed = true;
            }
        }
        PropKind::Font => {
            let mut s = value.as_str().unwrap_or("montserrat_14").to_string();
            if font_edit(ui, salt, &mut s, refs) {
                *value = json!(s);
                changed = true;
            }
        }
        PropKind::Screen => {
            let mut s = value.as_str().unwrap_or("").to_string();
            if name_combo(ui, salt, &refs.screens, &mut s, false) {
                *value = json!(s);
                changed = true;
            }
        }
        PropKind::Widget => {
            let mut s = value.as_str().unwrap_or("").to_string();
            if name_combo(ui, salt, &refs.widgets, &mut s, true) {
                *value = json!(s);
                changed = true;
            }
        }
        PropKind::Variable => {
            let mut s = value.as_str().unwrap_or("").to_string();
            let names: Vec<String> = refs.variables.iter().map(|(n, _)| n.clone()).collect();
            if name_combo(ui, salt, &names, &mut s, false) {
                *value = json!(s);
                changed = true;
            }
        }
        PropKind::Animation => {
            let mut s = value.as_str().unwrap_or("").to_string();
            if name_combo(ui, salt, &refs.animations, &mut s, false) {
                *value = json!(s);
                changed = true;
            }
        }
        PropKind::Json => {
            changed |= json_edit(ui, salt, value);
        }
    }
    changed
}

fn json_edit(ui: &mut Ui, salt: impl std::hash::Hash + Copy, value: &mut Value) -> bool {
    let mut text = serde_json::to_string(value).unwrap_or_default();
    let id = ui.id().with(sid(&salt)).with("json");
    let mut changed = false;
    let w = fill_width(ui);
    // keep the raw text while the user types something that is not valid yet
    let mut buf: String = ui.data_mut(|d| d.get_temp::<String>(id)).unwrap_or_else(|| text.clone());
    if let Ok(parsed) = serde_json::from_str::<Value>(&buf) {
        if parsed == *value {
            // in sync
        } else {
            buf = text.clone();
        }
    }
    let r = ui.add_sized([w, 54.0], TextEdit::multiline(&mut buf).font(egui::TextStyle::Monospace).desired_rows(3));
    if r.changed() {
        if let Ok(parsed) = serde_json::from_str::<Value>(&buf) {
            *value = parsed;
            changed = true;
            text = buf.clone();
        }
    }
    let _ = text;
    ui.data_mut(|d| d.insert_temp(id, buf));
    changed
}

/// A caption-styled wrapping hint (text_dim, 11.5).
pub fn hint_text(ui: &mut Ui, text: impl Into<String>) {
    let t = theme::caption(ui, text);
    hint(ui, t);
}

/// An indented, wrapping explanation line. (A label inside `ui.horizontal` never wraps, so long hint
/// texts overflow and get clipped by the panel.)
pub fn hint(ui: &mut Ui, text: RichText) {
    hint_at(ui, text, theme::S4);
}

fn hint_at(ui: &mut Ui, text: RichText, left: f32) {
    egui::Frame::NONE.inner_margin(egui::Margin { left: left.round().clamp(0.0, 127.0) as i8, right: theme::S4 as i8, top: 0, bottom: 0 }).show(ui, |ui| {
        ui.add(egui::Label::new(text).wrap());
    });
}

pub fn warn_label(ui: &mut Ui, s: &str) -> Response {
    let p = pal(ui);
    ui.add(
        egui::Label::new(RichText::new(format!("{}  {}", icons::TRIANGLE_ALERT, s)).color(p.warn).size(theme::FS_BODY_SMALL))
            .wrap(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries_before_the_cursor() {
        let q = |t: &str| query(t, t.chars().count());
        assert_eq!(q(r"a \N"), Some((Mode::Glyphs, 2, String::new())));
        assert_eq!(q(r"\N{la"), Some((Mode::Glyphs, 0, "la".into())));
        assert_eq!(q(r"\N{lamp} \N{"), Some((Mode::Glyphs, 9, String::new())));
        assert_eq!(q("a {"), Some((Mode::Symbols, 2, String::new())));
        assert_eq!(q("{plus} {wi"), Some((Mode::Symbols, 7, "wi".into())));
        for no in ["N", "plus", "{plus}", r"\n", r"\N{lamp}", r"\N ", r"\Nx", r"\\N", r"\\N{", "{ x"] {
            assert_eq!(q(no), None, "{no}");
        }
        assert_eq!(insert_token(r"x \N{la} y", 2, 7, r"\N{lamp}"), (r"x \N{lamp} y".to_string(), 10));
        assert_eq!(insert_token(r"\N", 0, 2, r"\N{lamp}"), (r"\N{lamp}".to_string(), 8));
        assert_eq!(insert_token("{plus} a", 0, 3, "{minus}"), ("{minus} a".to_string(), 7));
        assert_eq!(insert_token("ab}", 1, 1, "{ok}"), ("a{ok}b}".to_string(), 5));
        // the braces of a glyph named like an LVGL symbol are not a `{home}` token
        assert_eq!(palette::tokens_to_symbols(r"\N{home}"), r"\N{home}");
    }

    /// Typing `{plu`, then Enter, writes the plus symbol.
    #[test]
    fn enter_picks_a_symbol() {
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx);
        let mut v = String::new();
        let mut frame = |events: Vec<egui::Event>, focus: bool| {
            let mut out = ctx.run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
                if focus {
                    ui.ctx().memory_mut(|m| m.request_focus(sid(&"t").with("text-edit")));
                }
                text_edit(ui, "t", &mut v, true, &[]);
            });
            out.textures_delta.clear();
        };
        let key = |key| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE };
        frame(vec![], true);
        frame(vec![], false);
        frame(vec![egui::Event::Text("{plu".into())], false);
        frame(vec![], false);
        frame(vec![key(egui::Key::Enter)], false);
        assert_eq!(v, "\u{f067}");
    }

    /// Typing `\N`, then Enter, puts the first glyph into the text.
    #[test]
    fn enter_picks_a_glyph() {
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx);
        let glyphs = vec![GlyphChoice { name: "lamp".into(), ch: '\u{e1c1}', font: "missing.ttf".into() }];
        let mut v = String::new();
        let mut frame = |events: Vec<egui::Event>, focus: bool| {
            let input = egui::RawInput { events, ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| {
                if focus {
                    ui.ctx().memory_mut(|m| m.request_focus(sid(&"t").with("text-edit")));
                }
                text_edit(ui, "t", &mut v, true, &glyphs);
            });
            out.textures_delta.clear();
        };
        let key = |key| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE };
        frame(vec![], true);
        frame(vec![], false);
        frame(vec![egui::Event::Text("\\N".into())], false);
        frame(vec![], false);
        frame(vec![key(egui::Key::Enter)], false);
        assert_eq!(v, "\\N{lamp}");
    }
}
