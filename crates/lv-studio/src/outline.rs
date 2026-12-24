//! The hierarchy ("layers") panel.

use eframe::egui::{self, Align2, FontFamily, FontId, Rect, Sense, Stroke, Ui, Vec2};

use lvs_core::model::{Id, Widget};
use lvs_core::{ops, registry};

use crate::edit;
use crate::icons;
use crate::state::*;
use crate::theme::{self, pal};

pub fn kind_icon(kind: &str) -> &'static str {
    match kind {
        "screen" => icons::APP_WINDOW,
        "container" => icons::SQUARE_DASHED,
        "label" => icons::TYPE,
        "button" => icons::RECTANGLE_HORIZONTAL,
        "image" => icons::IMAGE,
        "line" => icons::WAYPOINTS,
        "switch" => icons::TOGGLE_RIGHT,
        "checkbox" => icons::CIRCLE_CHECK_BIG,
        "slider" => icons::SLIDERS_HORIZONTAL,
        "dropdown" => icons::CHEVRON_DOWN,
        "roller" => icons::LIST_ORDERED,
        "textarea" => icons::TEXT_CURSOR_INPUT,
        "spinbox" => icons::HASH,
        "keyboard" => icons::KEYBOARD,
        "buttonmatrix" => icons::GRID_3X3,
        "arc" => icons::GAUGE,
        "bar" => icons::CHART_BAR,
        "led" => icons::CIRCLE_DOT,
        "spinner" => icons::LOADER,
        "scale" => icons::RULER,
        "chart" => icons::CHART_LINE,
        "table" => icons::TABLE,
        "qrcode" => icons::QR_CODE,
        "calendar" => icons::CALENDAR,
        "list" => icons::LIST_TREE,
        "list_button" => icons::RECTANGLE_HORIZONTAL,
        "list_text" => icons::HEADING_1,
        "tabview" => icons::LAYOUT_TEMPLATE,
        "tab" => icons::LAYERS_2,
        "tileview" => icons::LAYOUT_GRID,
        "tile" => icons::SQUARE,
        "msgbox" => icons::APP_WINDOW_MAC,
        _ => icons::BOX,
    }
}

pub fn show(ui: &mut Ui, cx: &mut Cx) {
    let p = pal(ui);
    // header: search + add screen
    ui.horizontal(|ui| {
        ui.add_space(8.0);
        let w = ui.available_width() - 40.0;
        ui.add_sized([w, 22.0], egui::TextEdit::singleline(&mut cx.ui.tree_filter).hint_text(format!("{}  Filter widgets", icons::SEARCH)));
        if theme::icon_button(ui, icons::PLUS, "New screen", false).clicked() {
            edit::add_screen(cx);
        }
    });
    ui.add_space(2.0);
    let filter = cx.ui.tree_filter.to_lowercase();
    let screens: Vec<Id> = cx.s.project.screens.iter().map(|s| s.id).collect();
    let mut rows = 0;
    egui::ScrollArea::vertical().auto_shrink([false, false]).id_salt("outline-scroll").show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for sid in screens {
            let Some(w) = cx.s.project.find(sid).cloned() else { continue };
            tree_row(ui, cx, &w, 0, &filter, &mut rows);
        }
        ui.add_space(30.0);
    });
    // drag & drop completion
    if cx.ui.tree_drag.is_some() && ui.input(|i| i.pointer.any_released()) {
        if let (Some(src), Some((target, zone))) = (cx.ui.tree_drag, cx.ui.tree_drop) {
            apply_drop(cx, src, target, zone);
        }
        cx.ui.tree_drag = None;
        cx.ui.tree_drop = None;
    }
    let _ = p;
}

fn matches_filter(w: &Widget, filter: &str) -> bool {
    if filter.is_empty() {
        return true;
    }
    if w.name.to_lowercase().contains(filter) || w.kind.contains(filter) {
        return true;
    }
    w.children.iter().any(|c| matches_filter(c, filter))
}

fn tree_row(ui: &mut Ui, cx: &mut Cx, w: &Widget, depth: usize, filter: &str, rows: &mut usize) {
    if !matches_filter(w, filter) {
        return;
    }
    let p = pal(ui);
    *rows += 1;
    let selected = cx.s.selection.contains(&w.id);
    let is_screen = w.kind == "screen";
    let is_current_screen = is_screen && cx.s.current_screen == Some(w.id);
    let has_children = !w.children.is_empty() && w.component.is_none();
    let collapsed = cx.ui.collapsed.contains(&w.id) && filter.is_empty();
    let row_h = 24.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), row_h), Sense::click_and_drag());

    // painting
    let hovered = resp.hovered() || cx.ui.hover == Some(w.id);
    if selected {
        ui.painter().rect_filled(rect, 0.0, p.bg_selected);
    } else if hovered {
        ui.painter().rect_filled(rect, 0.0, theme::Palette::tint(p.bg_hover, 0.7));
    } else if is_screen {
        ui.painter().rect_filled(rect, 0.0, theme::Palette::tint(p.bg_raised, 0.6));
    }
    // the screen on the canvas keeps its accent bar even while one of its widgets is selected
    if selected || is_current_screen {
        ui.painter().rect_filled(Rect::from_min_size(rect.min, Vec2::new(2.0, row_h)), 0.0, p.accent);
    }
    let indent = 8.0 + depth as f32 * 14.0;
    // indent guides
    for d in 1..=depth {
        let x = rect.left() + 8.0 + (d as f32 - 1.0) * 14.0 + 6.0;
        ui.painter().line_segment([egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())], Stroke::new(1.0, theme::Palette::tint(p.border, 0.8)));
    }
    // arrow
    let arrow_rect = Rect::from_min_size(egui::pos2(rect.left() + indent - 2.0, rect.top()), Vec2::new(14.0, rect.height()));
    if has_children {
        ui.painter().text(arrow_rect.center(), Align2::CENTER_CENTER, if collapsed { icons::CHEVRON_RIGHT } else { icons::CHEVRON_DOWN }, FontId::new(11.0, FontFamily::Name(theme::ICON_FAMILY.into())), p.text_faint);
    }
    let icon_x = rect.left() + indent + 16.0;
    let glyph = if w.component.is_some() { icons::COMPONENT } else if w.shared_layer { icons::LAYERS } else { kind_icon(&w.kind) };
    let icon_color = if w.component.is_some() { p.guide } else if selected { p.accent } else if is_screen { p.text } else { p.text_dim };
    ui.painter().text(egui::pos2(icon_x, rect.center().y), Align2::LEFT_CENTER, glyph, FontId::new(13.0, FontFamily::Name(theme::ICON_FAMILY.into())), icon_color);
    // name (or rename editor)
    let name_x = icon_x + 20.0;
    let renaming = cx.ui.rename.as_ref().map(|(id, _)| *id == w.id).unwrap_or(false);
    if renaming {
        let r = Rect::from_min_size(egui::pos2(name_x - 2.0, rect.top() + 1.0), Vec2::new((rect.right() - 54.0 - name_x).max(24.0), rect.height() - 2.0));
        let mut commit = false;
        let mut cancel = false;
        if let Some((_, text)) = cx.ui.rename.as_mut() {
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));
            let te = egui::TextEdit::singleline(text).font(egui::TextStyle::Body).margin(Vec2::new(4.0, 1.0));
            let rr = child.add_sized(r.size(), te);
            if !rr.has_focus() && !rr.lost_focus() {
                rr.request_focus();
            }
            if rr.lost_focus() {
                if child.input(|i| i.key_pressed(egui::Key::Escape)) {
                    cancel = true;
                } else {
                    commit = true;
                }
            }
        }
        if commit {
            let (id, text) = cx.ui.rename.take().unwrap();
            cx.s.label_next_edit("Rename");
            if let Err(e) = ops::rename_widget(&mut cx.s.project, id, &text) {
                cx.toast_err(e);
            }
        } else if cancel {
            cx.ui.rename = None;
        }
    } else {
        let color = if w.editor_hidden { p.text_faint } else if selected || is_current_screen { p.text } else if is_screen { p.text } else { p.text_dim };
        let font = if is_screen { FontId::new(theme::FS_BODY_SMALL, FontFamily::Name(theme::SEMIBOLD.into())) } else { FontId::new(theme::FS_BODY_SMALL, FontFamily::Proportional) };
        let text = if w.component.is_some() { format!("{}  ·  {}", w.name, w.component.as_deref().unwrap_or("")) } else { w.name.clone() };
        // one row, cut with an ellipsis instead of mid-letter when the name does not fit
        let max_w = (rect.right() - 52.0 - name_x).max(8.0);
        let mut job = egui::text::LayoutJob::simple(text, font, color, max_w);
        job.wrap.max_rows = 1;
        job.wrap.break_anywhere = true;
        let galley = ui.painter().layout_job(job);
        ui.painter().galley(egui::pos2(name_x, rect.center().y - galley.size().y / 2.0), galley, color);
    }
    // right-hand toggles: fixed-width cluster, visible on hover/selection (and when active)
    let tog = |x_off: f32| -> Rect { Rect::from_center_size(egui::pos2(rect.right() - x_off, rect.center().y), Vec2::splat(20.0)) };
    let eye_rect = tog(14.0);
    let lock_rect = tog(36.0);
    if !is_screen && (hovered || selected || is_current_screen || w.editor_hidden || w.locked) {
        let eye = ui.interact(eye_rect, resp.id.with("eye"), Sense::click());
        let lock = ui.interact(lock_rect, resp.id.with("lock"), Sense::click());
        if eye.hovered() || lock.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if eye.hovered() {
            ui.painter().rect_filled(eye_rect, theme::R_SM, theme::Palette::tint(p.bg_hover, 0.8));
        }
        if lock.hovered() {
            ui.painter().rect_filled(lock_rect, theme::R_SM, theme::Palette::tint(p.bg_hover, 0.8));
        }
        let eye_color = if w.editor_hidden { p.warn } else if eye.hovered() { p.text } else { p.text_dim };
        ui.painter().text(eye_rect.center(), Align2::CENTER_CENTER, if w.editor_hidden { icons::EYE_OFF } else { icons::EYE }, FontId::new(13.0, FontFamily::Name(theme::ICON_FAMILY.into())), eye_color);
        if eye.clicked() {
            if let Some(m) = cx.s.project.find_mut(w.id) {
                m.editor_hidden = !m.editor_hidden;
            }
        }
        let _ = eye.on_hover_text("Hide in editor (still exported)");
        let lock_color = if w.locked { p.accent } else if lock.hovered() { p.text } else { theme::Palette::tint(p.text_dim, 0.75) };
        ui.painter().text(lock_rect.center(), Align2::CENTER_CENTER, icons::LOCK, FontId::new(13.0, FontFamily::Name(theme::ICON_FAMILY.into())), lock_color);
        if lock.clicked() {
            if let Some(m) = cx.s.project.find_mut(w.id) {
                m.locked = !m.locked;
            }
        }
        let _ = lock.on_hover_text("Lock position");
    }

    // interaction
    let on_toggle = ui.input(|i| i.pointer.interact_pos()).map(|pt| eye_rect.contains(pt) || lock_rect.contains(pt)).unwrap_or(false);
    if resp.clicked() && !on_toggle && !renaming {
        let pos = resp.interact_pointer_pos().unwrap_or(rect.center());
        if has_children && arrow_rect.contains(pos) {
            if collapsed {
                cx.ui.collapsed.remove(&w.id);
            } else {
                cx.ui.collapsed.insert(w.id);
            }
        } else if ui.input(|i| i.modifiers.shift || i.modifiers.command) {
            if cx.s.selection.contains(&w.id) {
                cx.s.selection.retain(|x| *x != w.id);
            } else {
                cx.s.selection.push(w.id);
            }
        } else {
            cx.s.select(w.id);
            cx.ui.inspect_style = None;
            cx.ui.inline_edit = None;
        }
    }
    if resp.double_clicked() && !on_toggle {
        if is_screen {
            cx.s.current_screen = Some(w.id);
            cx.ui.fit_pending = false;
        } else {
            cx.ui.rename = Some((w.id, w.name.clone()));
        }
    }
    if resp.secondary_clicked() && !cx.s.selection.contains(&w.id) {
        cx.s.select(w.id);
    }
    if cx.ui.pending_scroll_to == Some(w.id) {
        resp.scroll_to_me(None);
        cx.ui.pending_scroll_to = None;
    }
    resp.context_menu(|ui| context_menu(ui, cx, w.id));

    // drag & drop reordering
    if resp.drag_started() && !is_screen && !renaming && !on_toggle {
        cx.ui.tree_drag = Some(w.id);
    }
    if let Some(src) = cx.ui.tree_drag {
        if src != w.id && ui.rect_contains_pointer(rect) && !is_descendant(cx, w.id, src) {
            let y = ui.input(|i| i.pointer.hover_pos()).map(|p| p.y).unwrap_or(rect.center().y);
            let t = (y - rect.top()) / rect.height();
            let src_kind = cx.s.project.find(src).map(|s| s.kind.clone()).unwrap_or_default();
            let can_inside = cx.s.project.find(w.id).map(|t| registry::can_contain(&t.kind, &src_kind) && t.component.is_none()).unwrap_or(false);
            let parent_kind = cx.s.project.parent_of(w.id).and_then(|pp| cx.s.project.find(pp)).map(|pp| pp.kind.clone());
            let can_sibling = parent_kind.as_deref().map(|k| registry::can_contain(k, &src_kind)).unwrap_or(false) && !is_screen;
            let zone: i8 = if is_screen {
                0
            } else if t < 0.28 && can_sibling {
                -1
            } else if t > 0.72 && can_sibling {
                1
            } else if can_inside {
                0
            } else if can_sibling {
                if t < 0.5 { -1 } else { 1 }
            } else {
                99
            };
            if zone != 99 && (!is_screen || can_inside) {
                cx.ui.tree_drop = Some((w.id, zone));
                match zone {
                    -1 => {
                        ui.painter().line_segment([rect.left_top(), rect.right_top()], Stroke::new(2.0, p.accent));
                    }
                    1 => {
                        ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(2.0, p.accent));
                    }
                    _ => {
                        ui.painter().rect_stroke(rect.shrink(1.0), 2.0, Stroke::new(1.5, p.accent), egui::StrokeKind::Inside);
                    }
                }
            }
        }
    }

    // palette widgets dropped on a row are added as its child (containers and screens only)
    if w.component.is_none() {
        if let Some(payload) = resp.dnd_hover_payload::<PaletteDrag>() {
            if registry::can_contain(&w.kind, &payload.0) {
                ui.painter().rect_stroke(rect.shrink(1.0), 2.0, Stroke::new(1.5, p.accent), egui::StrokeKind::Inside);
            }
        }
        if let Some(payload) = resp.dnd_release_payload::<PaletteDrag>() {
            if registry::can_contain(&w.kind, &payload.0) {
                cx.acts.push(Action::AddFromPalette { kind: payload.0.clone(), parent: Some(w.id), at: None });
            }
        }
    }

    if has_children && !collapsed {
        for ch in &w.children {
            tree_row(ui, cx, ch, depth + 1, filter, rows);
        }
    }
}

fn is_descendant(cx: &Cx, candidate: Id, ancestor: Id) -> bool {
    cx.s.project.find(ancestor).map(|a| a.find(candidate).is_some()).unwrap_or(false)
}

fn apply_drop(cx: &mut Cx, src: Id, target: Id, zone: i8) {
    cx.s.label_next_edit("Move widget");
    let r = if zone == 0 {
        ops::move_widget(&mut cx.s.project, src, target, None)
    } else {
        let Some(parent) = cx.s.project.parent_of(target) else { return };
        let idx = cx.s.project.find(parent).and_then(|p| p.children.iter().position(|c| c.id == target)).unwrap_or(0);
        ops::move_widget(&mut cx.s.project, src, parent, Some(if zone < 0 { idx } else { idx + 1 }))
    };
    match r {
        Ok(_) => {
            // reset the absolute position: it was relative to another parent
            if let Some(w) = cx.s.project.find_mut(src) {
                if zone == 0 {
                    w.x = 0;
                    w.y = 0;
                }
            }
            cx.s.selection = vec![src];
        }
        Err(e) => cx.toast_err(e),
    }
}

pub fn context_menu(ui: &mut Ui, cx: &mut Cx, id: Id) {
    let Some(w) = cx.s.project.find(id).cloned() else {
        ui.close();
        return;
    };
    let is_screen = w.kind == "screen";
    let cmd = egui::Modifiers::COMMAND;
    let none = egui::Modifiers::NONE;
    if theme::menu_item(ui, Some(icons::PENCIL), "Rename", Some((none, "F2")), true).clicked() {
        cx.ui.rename = Some((id, w.name.clone()));
        ui.close();
    }
    if !is_screen {
        if theme::menu_item(ui, Some(icons::COPY), "Duplicate", Some((cmd, "D")), true).clicked() {
            edit::duplicate_selection(cx);
            ui.close();
        }
        if theme::menu_item(ui, Some(icons::CLIPBOARD_COPY), "Copy", Some((cmd, "C")), true).clicked() {
            cx.acts.push(Action::Copy);
            ui.close();
        }
    }
    if theme::menu_item(ui, Some(icons::CLIPBOARD_PASTE), "Paste", Some((cmd, "V")), cx.ui.clipboard.is_some()).clicked() {
        edit::paste(cx);
        ui.close();
    }
    if is_screen {
        if theme::menu_item(ui, Some(icons::COPY), "Duplicate screen", None, true).clicked() {
            let _ = ops::duplicate_widget(&mut cx.s.project, id);
            ui.close();
        }
    }
    ui.separator();
    if !is_screen {
        if theme::menu_item(ui, Some(icons::BRING_TO_FRONT), "Bring to front", None, true).clicked() {
            edit::bring_front(cx, true);
            ui.close();
        }
        if theme::menu_item(ui, Some(icons::SEND_TO_BACK), "Send to back", None, true).clicked() {
            edit::bring_front(cx, false);
            ui.close();
        }
        if theme::menu_item(ui, Some(icons::SQUARE_DASHED), "Wrap in container", None, true).clicked() {
            edit::wrap_in_container(cx, id);
            ui.close();
        }
        if w.component.is_some() {
            if theme::menu_item(ui, Some(icons::UNLINK), "Detach component", None, true).clicked() {
                cx.s.label_next_edit("Detach component");
                if let Err(e) = ops::detach_component(&mut cx.s.project, id) {
                    cx.toast_err(e);
                }
                ui.close();
            }
        } else if theme::menu_item(ui, Some(icons::COMPONENT), "Make component…", None, true).clicked() {
            cx.acts.push(Action::MakeComponent(id));
            ui.close();
        }
        ui.separator();
        // a widget far off the screen is easier to fetch than to find and drag
        let stray = cx.pv.frame.as_ref().zip(cx.s.current_screen).is_some_and(|(f, screen)| crate::canvas::is_stray(&cx.s.project, &f.info.rects, screen, id));
        if stray && theme::menu_item(ui, Some(icons::FOCUS), "Bring into view", None, !w.locked).clicked() {
            cx.s.label_next_edit("Bring into view");
            if let Some(m) = cx.s.project.find_mut(id) {
                m.align = "center".into();
                (m.x, m.y) = (0, 0);
            }
            ui.close();
        }
        let lock_label = if w.locked { "Unlock" } else { "Lock position" };
        if theme::menu_item(ui, Some(icons::LOCK), lock_label, None, true).clicked() {
            if let Some(m) = cx.s.project.find_mut(id) {
                m.locked = !m.locked;
            }
            ui.close();
        }
        if theme::menu_item(ui, Some(icons::TRASH_2), "Delete", Some((none, "Delete")), true).clicked() {
            edit::delete_selection(cx);
            ui.close();
        }
    } else if edit::can_delete_screen(&cx.s.project, id)
        && theme::menu_item(ui, Some(icons::TRASH_2), "Delete screen", None, true).clicked()
    {
        edit::delete_selection(cx);
        ui.close();
    }
}
