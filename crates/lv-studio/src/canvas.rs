//! The design canvas: shows the LVGL frame and handles selection, moving, resizing and drops.

use eframe::egui::{self, epaint, Align2, Color32, CursorIcon, FontId, Pos2, Rect, Sense, Stroke, Ui, Vec2};

use lvs_core::model::{Dim, Id, Project, Widget};
use lvs_core::ops;
use lvs_core::registry::{self, PropKind};
use lvs_sim::Rect as DRect;

use crate::icons;
use crate::state::*;
use crate::theme::{self, pal};

const HANDLE: f32 = 7.0;
const SNAP_PX: f32 = 5.0;

pub fn anchors(align: &str) -> (f32, f32) {
    // (horizontal, vertical) anchor of the widget inside its parent: 0 = start, 0.5 = middle, 1 = end
    match align {
        "top_left" => (0.0, 0.0),
        "top_mid" => (0.5, 0.0),
        "top_right" => (1.0, 0.0),
        "left_mid" => (0.0, 0.5),
        "center" => (0.5, 0.5),
        "right_mid" => (1.0, 0.5),
        "bottom_left" => (0.0, 1.0),
        "bottom_mid" => (0.5, 1.0),
        "bottom_right" => (1.0, 1.0),
        _ => (0.0, 0.0),
    }
}

fn parent_layout_kind(cx: &Cx, id: Id) -> String {
    cx.s.project.parent_of(id).and_then(|p| cx.s.project.find(p)).map(|p| p.layout.kind.clone()).unwrap_or_else(|| "none".into())
}

fn to_rect(r: &DRect) -> Rect {
    Rect::from_min_size(Pos2::new(r.x as f32, r.y as f32), Vec2::new(r.w as f32, r.h as f32))
}

/// Deepest container (by drawing order) under `pt` that can hold `kind`.
fn drop_target(cx: &Cx, kind: &str, pt: Pos2) -> Option<Id> {
    let frame = cx.pv.frame.as_ref()?;
    for r in frame.info.rects.iter().rev() {
        if r.hidden || !r.clip.contains(pt.x as i32, pt.y as i32) {
            continue;
        }
        if let Some(w) = cx.s.project.find(r.id) {
            if w.component.is_none() && registry::can_contain(&w.kind, kind) {
                return Some(w.id);
            }
        }
    }
    cx.s.current_screen
}

/// A widget that was put somewhere it cannot be seen: wholly outside its parent, which is in view itself. Children a
/// layout or a widget such as a tab view places are left alone (they are out of view because it scrolls).
pub(crate) fn is_stray(project: &Project, rects: &[lvs_sim::WidgetRect], screen: Id, id: Id) -> bool {
    let Some(r) = rects.iter().find(|r| r.id == id && r.out_of_view) else { return false };
    let (Some(w), Some(parent)) = (project.find(r.id), project.parent_of(r.id).and_then(|p| project.find(p))) else { return false };
    let placed_freely = parent.layout.kind == "none" || w.flags.get("floating") == Some(&true);
    let own_choice = registry::widget_def(&w.kind).is_some_and(|d| d.only_in.is_none());
    placed_freely && own_choice && (parent.id == screen || rects.iter().any(|r| r.id == parent.id && !r.hidden))
}

/// The widget a press at `pt` (design coordinates) is meant for. `seen` is what is visibly drawn there. A selected widget
/// is outlined wherever it is, so its whole outline takes hold of it; a stray is taken hold of by its outline too,
/// unless something other than its own surroundings is in front of it.
fn pick(project: &Project, rects: &[lvs_sim::WidgetRect], screen: Id, selection: &[Id], seen: Option<Id>, pt: Pos2) -> Option<Id> {
    let (x, y) = (pt.x.floor() as i32, pt.y.floor() as i32);
    let outlined = |r: &&lvs_sim::WidgetRect| r.rect.contains(x, y) && !r.clip.contains(x, y) && (r.out_of_view || !r.hidden);
    if let Some(r) = rects.iter().rev().filter(outlined).find(|r| r.id != screen && selection.contains(&r.id)) {
        return Some(r.id);
    }
    let around = |id: Id, stray: Id| std::iter::successors(project.parent_of(stray), |h| project.parent_of(*h)).any(|a| a == id);
    let stray = rects.iter().rev().filter(|r| r.rect.contains(x, y)).find(|r| is_stray(project, rects, screen, r.id));
    match stray {
        Some(s) if seen.is_none_or(|v| around(v, s.id)) => Some(s.id),
        _ => seen,
    }
}

/// Whether dragging an existing widget onto `parent` should put it inside. Narrower than what a drop from the
/// palette allows: a button takes a caption or an icon, not whatever happens to be moved across it.
fn nests_on_drag(parent: &str, child: &str) -> bool {
    registry::can_contain(parent, child) && (parent != "button" || matches!(child, "label" | "image"))
}

/// The widget that `items`, dragged to `pt` (design coordinates), would end up in: the deepest one under the pointer
/// that is already their parent or can take them all, else the screen. `None` outside the screen.
fn drag_target(project: &Project, rects: &[lvs_sim::WidgetRect], screen: Id, items: &[Id], pt: Pos2) -> Option<Id> {
    let (x, y) = (pt.x.floor() as i32, pt.y.floor() as i32);
    let dragged = |id: Id| std::iter::successors(Some(id), |h| project.parent_of(*h)).any(|a| items.contains(&a));
    if !rects.iter().any(|r| r.id == screen && r.clip.contains(x, y)) {
        return None;
    }
    let found = rects.iter().rev().filter(|r| !r.hidden && r.clip.contains(x, y) && !dragged(r.id)).find_map(|r| {
        let w = project.find(r.id).filter(|w| w.component.is_none())?;
        let parent_already = items.iter().any(|i| project.parent_of(*i) == Some(w.id));
        let takes_all = items.iter().all(|i| project.find(*i).is_some_and(|c| nests_on_drag(&w.kind, &c.kind)));
        (parent_already || takes_all).then_some(w.id)
    });
    Some(found.unwrap_or(screen))
}

/// Whether releasing here would move any of `items` to another parent.
fn changes_parent(project: &Project, items: &[Id], target: Id) -> bool {
    items.iter().any(|i| project.parent_of(*i) != Some(target))
}

/// Move dragged widgets into `target`, keeping each where it was dropped: `drops` are ids with their top-left corner
/// in design coordinates, `origin` is where the target's content starts.
fn nest_dropped(project: &mut Project, target: Id, drops: &[(Id, (i32, i32))], origin: (i32, i32)) {
    // in tree order, so that widgets moved together keep their z-order
    let mut order = vec![];
    for s in &project.screens {
        s.walk(&mut |w, _| order.push(w.id));
    }
    let mut drops = drops.to_vec();
    drops.sort_by_key(|(id, _)| order.iter().position(|o| o == id));
    for (id, (x, y)) in drops {
        if project.parent_of(id) == Some(target) {
            continue;
        }
        let Some((kind, floating)) = project.find(id).map(|w| (w.kind.clone(), w.flags.get("floating") == Some(&true))) else { continue };
        let Some((into, layout)) = project.find(target).map(|w| (w.kind.clone(), w.layout.kind.clone())) else { return };
        if !nests_on_drag(&into, &kind) || ops::move_widget(project, id, target, None).is_err() {
            continue;
        }
        if let Some(w) = project.find_mut(id) {
            w.align = "top_left".into();
            // a layout places its children itself
            (w.x, w.y) = if layout == "none" || floating { (x - origin.0, y - origin.1) } else { (0, 0) };
        }
    }
}

/// If `pt` (design coordinates) is on the tab bar of tab view `tv`, the tab whose button it is.
fn tab_bar_hit(cx: &Cx, frame: Option<&lvs_sim::Frame>, tv: Id, pt: Pos2) -> Option<Id> {
    let w = cx.s.project.find(tv).filter(|w| w.kind == "tabview")?;
    let r = frame?.rect_of(tv)?.rect;
    let n = w.children.len() as i32;
    if n == 0 {
        return None;
    }
    let size = w.prop_i64("tab_size").unwrap_or(65) as i32;
    let (x, y) = (pt.x.floor() as i32 - r.x, pt.y.floor() as i32 - r.y);
    let idx = match w.prop_str("tab_position").unwrap_or("top") {
        "bottom" if y >= r.h - size => x * n / r.w.max(1),
        "left" if x < size => y * n / r.h.max(1),
        "right" if x >= r.w - size => y * n / r.h.max(1),
        "top" if y < size => x * n / r.w.max(1),
        _ => return None,
    };
    w.children.get(idx.clamp(0, n - 1) as usize).map(|c| c.id)
}

fn draw_texture(painter: &egui::Painter, tex: egui::TextureId, rect: Rect, round: bool) {
    if !round {
        painter.image(tex, rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        return;
    }
    let n = 120;
    let c = rect.center();
    let (rx, ry) = (rect.width() / 2.0, rect.height() / 2.0);
    let mut mesh = epaint::Mesh::with_texture(tex);
    mesh.vertices.push(epaint::Vertex { pos: c, uv: Pos2::new(0.5, 0.5), color: Color32::WHITE });
    for i in 0..=n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        let (s, co) = a.sin_cos();
        mesh.vertices.push(epaint::Vertex { pos: Pos2::new(c.x + co * rx, c.y + s * ry), uv: Pos2::new(0.5 + co * 0.5, 0.5 + s * 0.5), color: Color32::WHITE });
    }
    for i in 0..n {
        mesh.indices.extend_from_slice(&[0, i as u32 + 1, i as u32 + 2]);
    }
    painter.add(epaint::Shape::mesh(mesh));
}

fn nice_step(zoom: f32) -> f32 {
    for s in [1.0f32, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 200.0, 500.0, 1000.0] {
        if s * zoom >= 56.0 {
            return s;
        }
    }
    2000.0
}

fn draw_rulers(painter: &egui::Painter, rect: Rect, origin: Pos2, zoom: f32, pointer: Option<Pos2>, p: &theme::Palette) {
    const R: f32 = 18.0;
    let top = Rect::from_min_size(rect.min, Vec2::new(rect.width(), R));
    let left = Rect::from_min_size(rect.min, Vec2::new(R, rect.height()));
    painter.rect_filled(top, 0.0, p.bg_panel);
    painter.rect_filled(left, 0.0, p.bg_panel);
    painter.line_segment([top.left_bottom(), top.right_bottom()], Stroke::new(1.0, p.border));
    painter.line_segment([left.right_top(), left.right_bottom()], Stroke::new(1.0, p.border));
    let step = nice_step(zoom);
    let font = FontId::new(9.5, egui::FontFamily::Monospace);
    // horizontal
    let first = ((rect.left() - origin.x) / zoom / step).floor() as i32;
    let last = ((rect.right() - origin.x) / zoom / step).ceil() as i32;
    for i in first..=last {
        let x = origin.x + i as f32 * step * zoom;
        if x < rect.left() + R || x > rect.right() {
            continue;
        }
        painter.line_segment([Pos2::new(x, top.bottom() - 6.0), Pos2::new(x, top.bottom())], Stroke::new(1.0, p.text_faint));
        painter.text(Pos2::new(x + 3.0, top.top() + 2.0), Align2::LEFT_TOP, format!("{}", (i as f32 * step) as i32), font.clone(), p.text_faint);
        // minor ticks
        for m in 1..5 {
            let mx = x + step * zoom * m as f32 / 5.0;
            if mx > rect.left() + R && mx < rect.right() {
                painter.line_segment([Pos2::new(mx, top.bottom() - 3.0), Pos2::new(mx, top.bottom())], Stroke::new(1.0, p.border_strong));
            }
        }
    }
    let first = ((rect.top() - origin.y) / zoom / step).floor() as i32;
    let last = ((rect.bottom() - origin.y) / zoom / step).ceil() as i32;
    for i in first..=last {
        let y = origin.y + i as f32 * step * zoom;
        if y < rect.top() + R || y > rect.bottom() {
            continue;
        }
        painter.line_segment([Pos2::new(left.right() - 6.0, y), Pos2::new(left.right(), y)], Stroke::new(1.0, p.text_faint));
        let galley = painter.layout_no_wrap(format!("{}", (i as f32 * step) as i32), font.clone(), p.text_faint);
        let pos = Pos2::new(left.left() + 2.0, y + 3.0 + galley.size().x);
        painter.add(epaint::TextShape::new(pos, galley, p.text_faint).with_angle(-std::f32::consts::FRAC_PI_2));
        for m in 1..5 {
            let my = y + step * zoom * m as f32 / 5.0;
            if my > rect.top() + R && my < rect.bottom() {
                painter.line_segment([Pos2::new(left.right() - 3.0, my), Pos2::new(left.right(), my)], Stroke::new(1.0, p.border_strong));
            }
        }
    }
    if let Some(pt) = pointer {
        if pt.x > rect.left() + R && pt.y > rect.top() + R {
            painter.line_segment([Pos2::new(pt.x, top.top()), Pos2::new(pt.x, top.bottom())], Stroke::new(1.0, p.accent));
            painter.line_segment([Pos2::new(left.left(), pt.y), Pos2::new(left.right(), pt.y)], Stroke::new(1.0, p.accent));
        }
    }
    painter.rect_filled(Rect::from_min_size(rect.min, Vec2::splat(R)), 0.0, p.bg_app);
}

fn handle_positions(r: Rect) -> [(i32, i32, Pos2); 8] {
    let c = r.center();
    [
        (-1, -1, r.left_top()),
        (0, -1, Pos2::new(c.x, r.top())),
        (1, -1, r.right_top()),
        (1, 0, Pos2::new(r.right(), c.y)),
        (1, 1, r.right_bottom()),
        (0, 1, Pos2::new(c.x, r.bottom())),
        (-1, 1, r.left_bottom()),
        (-1, 0, Pos2::new(r.left(), c.y)),
    ]
}

fn cursor_for(hx: i32, hy: i32) -> CursorIcon {
    match (hx, hy) {
        (0, _) => CursorIcon::ResizeVertical,
        (_, 0) => CursorIcon::ResizeHorizontal,
        (-1, -1) | (1, 1) => CursorIcon::ResizeNwSe,
        _ => CursorIcon::ResizeNeSw,
    }
}

pub fn show(ui: &mut Ui, cx: &mut Cx) {
    let p = pal(ui);
    let rect = ui.available_rect_before_wrap();
    let resp = ui.allocate_rect(rect, Sense::click_and_drag());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, p.bg_canvas);
    let pill_rect = view_pill(ui, cx, rect);

    let disp = &cx.s.project.display;
    let (dw, dh) = (disp.width as f32, disp.height as f32);
    let round = disp.round;
    let margin = if cx.set.show_rulers { 18.0 } else { 0.0 };

    // ---- fit --------------------------------------------------------------------------------
    if cx.ui.fit_pending {
        let avail = Vec2::new((rect.width() - margin - 90.0).max(50.0), (rect.height() - margin - 90.0).max(50.0));
        let z = (avail.x / dw).min(avail.y / dh);
        cx.ui.zoom = if z >= 1.0 { (z * 4.0).floor() / 4.0 } else { z.max(0.1) };
        cx.ui.pan = Vec2::new(margin / 2.0, margin / 2.0);
        cx.ui.fit_pending = false;
    }

    // ---- zoom & pan -------------------------------------------------------------------------
    let pointer_now = ui.input(|i| i.pointer.hover_pos());
    let over_pill = pointer_now.map(|pt| pill_rect.contains(pt)).unwrap_or(false);
    let hovered = resp.hovered() && !over_pill;
    let space = ui.input(|i| i.key_down(egui::Key::Space));
    if hovered && !cx.ui.sim_active {
        let (zoom_delta, scroll) = ui.input(|i| (i.zoom_delta(), i.smooth_scroll_delta));
        let pointer = ui.input(|i| i.pointer.hover_pos());
        if zoom_delta != 1.0 {
            if let Some(pt) = pointer {
                let origin_before = rect.center() + cx.ui.pan - Vec2::new(dw, dh) * cx.ui.zoom / 2.0;
                let design = (pt - origin_before) / cx.ui.zoom;
                cx.ui.zoom = (cx.ui.zoom * zoom_delta).clamp(0.1, 16.0);
                // keep the design point under the cursor fixed: origin = center + pan - size*zoom/2
                cx.ui.pan = pt - design * cx.ui.zoom - rect.center() + Vec2::new(dw, dh) * cx.ui.zoom / 2.0;
            }
        } else if scroll != Vec2::ZERO {
            cx.ui.pan += scroll;
        }
    }
    if (resp.dragged_by(egui::PointerButton::Middle) || (space && resp.dragged_by(egui::PointerButton::Primary))) && !cx.ui.sim_active {
        cx.ui.pan += resp.drag_delta();
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    } else if space && hovered {
        ui.ctx().set_cursor_icon(CursorIcon::Grab);
    }

    let zoom = cx.ui.zoom;
    let origin = rect.center() + cx.ui.pan - Vec2::new(dw, dh) * zoom / 2.0;
    let img_rect = Rect::from_min_size(origin, Vec2::new(dw, dh) * zoom);
    let to_scr = |x: f32, y: f32| origin + Vec2::new(x, y) * zoom;
    let to_design = |pos: Pos2| -> Pos2 { Pos2::new((pos.x - origin.x) / zoom, (pos.y - origin.y) / zoom) };

    // ---- device ------------------------------------------------------------------------------
    let shadow = egui::epaint::Shadow { offset: [0, 8], blur: 28, spread: 2, color: Color32::from_black_alpha(if ui.visuals().dark_mode { 150 } else { 60 }) };
    if round {
        painter.circle_filled(img_rect.center(), img_rect.width() / 2.0 + 1.0, p.border_strong);
    } else {
        painter.add(shadow.as_shape(img_rect, 0.0));
        painter.rect_filled(img_rect.expand(1.0), 0.0, p.border_strong);
    }
    let showing_frame = cx.pv.frame.as_ref().map(|f| cx.ui.sim_active || f.info.active_screen == cx.s.current_screen).unwrap_or(false);
    match (&cx.pv.texture, showing_frame || cx.pv.frame.is_some()) {
        (Some(tex), true) => draw_texture(&painter, tex.id(), img_rect, round),
        _ => {
            painter.rect_filled(img_rect, 0.0, p.bg_input);
            painter.text(img_rect.center(), Align2::CENTER_CENTER, if cx.pv.error.is_some() { "Preview unavailable" } else { "Rendering…" }, FontId::proportional(13.0), p.text_faint);
        }
    }
    if let Some(e) = &cx.pv.error {
        let r = Rect::from_center_size(rect.center_bottom() - Vec2::new(0.0, 46.0), Vec2::new((rect.width() - 80.0).min(560.0), 34.0));
        painter.rect(r, 4.0, p.bg_raised, Stroke::new(1.0, p.danger), egui::StrokeKind::Inside);
        painter.text(r.center(), Align2::CENTER_CENTER, format!("{}  {}", icons::TRIANGLE_ALERT, e), FontId::proportional(12.0), p.danger);
    }

    // ---- simulation mode ---------------------------------------------------------------------
    if cx.ui.sim_active {
        simulate(ui, cx, &resp, img_rect, zoom, origin);
        if cx.set.show_rulers {
            draw_rulers(&painter, rect, origin, zoom, None, &p);
        }
        let badge = Rect::from_min_size(rect.min + Vec2::new(margin + 10.0, margin + 10.0), Vec2::new(250.0, 24.0));
        painter.rect(badge, 12.0, p.accent, Stroke::NONE, egui::StrokeKind::Inside);
        painter.text(badge.center(), Align2::CENTER_CENTER, format!("{}  Simulating — Esc to stop", icons::PLAY), FontId::new(12.0, egui::FontFamily::Name(theme::SEMIBOLD.into())), p.accent_text);
        return;
    }

    // ---- grid --------------------------------------------------------------------------------
    if cx.set.show_grid {
        let g = (cx.set.snap.max(4)) as f32;
        let step = g * zoom;
        if step >= 5.0 {
            // The grid sits on the design screen, whose colors have nothing to do with the editor theme.
            // Each line is a dark and a light hairline side by side so it reads on any background.
            let dark = Stroke::new(1.0, Color32::from_black_alpha(46));
            let light = Stroke::new(1.0, Color32::from_white_alpha(46));
            let mut x = 0.0;
            while x <= dw {
                let sx = origin.x + x * zoom;
                painter.line_segment([Pos2::new(sx, img_rect.top()), Pos2::new(sx, img_rect.bottom())], dark);
                painter.line_segment([Pos2::new(sx + 1.0, img_rect.top()), Pos2::new(sx + 1.0, img_rect.bottom())], light);
                x += g;
            }
            let mut y = 0.0;
            while y <= dh {
                let sy = origin.y + y * zoom;
                painter.line_segment([Pos2::new(img_rect.left(), sy), Pos2::new(img_rect.right(), sy)], dark);
                painter.line_segment([Pos2::new(img_rect.left(), sy + 1.0), Pos2::new(img_rect.right(), sy + 1.0)], light);
                y += g;
            }
        }
    }

    let frame = cx.pv.frame.clone().filter(|f| f.info.active_screen == cx.s.current_screen);
    let pointer = ui.input(|i| i.pointer.hover_pos());
    let pointer_in = pointer.filter(|pt| rect.contains(*pt) && !pill_rect.contains(*pt));
    let selection: Vec<Id> = cx.s.selection.clone();
    let current_screen = cx.s.current_screen;

    // ---- empty-screen guidance ----------------------------------------------------------------
    let empty_screen = current_screen.and_then(|id| cx.s.project.find(id)).map(|w| w.children.is_empty()).unwrap_or(false);
    if empty_screen && showing_frame {
        paint_empty_hint(&painter, img_rect, &p);
    }

    // ---- bounds overlay -----------------------------------------------------------------------
    if cx.set.show_bounds {
        if let Some(f) = &frame {
            for r in &f.info.rects {
                if r.hidden || Some(r.id) == current_screen {
                    continue;
                }
                let sr = Rect::from_min_size(to_scr(r.rect.x as f32, r.rect.y as f32), Vec2::new(r.rect.w as f32, r.rect.h as f32) * zoom);
                painter.rect_stroke(sr, 0.0, Stroke::new(1.0, theme::Palette::tint(p.guide, 0.35)), egui::StrokeKind::Inside);
            }
        }
    }

    // ---- widgets that cannot be seen -----------------------------------------------------------
    if let (Some(f), Some(screen), false) = (&frame, current_screen, cx.ui.sim_active) {
        for r in f.info.rects.iter().filter(|r| r.out_of_view && !selection.contains(&r.id)) {
            if !is_stray(&cx.s.project, &f.info.rects, screen, r.id) {
                continue;
            }
            let sr = Rect::from_min_size(to_scr(r.rect.x as f32, r.rect.y as f32), Vec2::new(r.rect.w as f32, r.rect.h as f32) * zoom);
            dashed_rect(&painter, sr, Stroke::new(1.0, p.accent));
            if let Some(w) = cx.s.project.find(r.id) {
                badge(&painter, sr.left_top(), &w.name, "out of view", p.text_dim, p.bg_raised, &p, false);
            }
        }
    }

    // ---- hover + hit tests --------------------------------------------------------------------
    let dragging = cx.ui.drag.is_some();
    let mut over_handle: Option<(i32, i32)> = None;
    let sel_single = if selection.len() == 1 && Some(selection[0]) != current_screen { Some(selection[0]) } else { None };
    let sel_rect_of = |id: Id| -> Option<Rect> { frame.as_ref().and_then(|f| f.rect_of(id)).map(|r| to_rect(&r.rect)) };
    // the widget under a screen position, including ones that are off the screen or outside their parent
    let picker = |project: &Project, selection: &[Id], f: &lvs_sim::Frame, at: Pos2| {
        let d = to_design(at);
        let seen = if img_rect.contains(at) { f.hit_test(d.x.floor() as i32, d.y.floor() as i32) } else { None };
        match current_screen {
            Some(screen) => pick(project, &f.info.rects, screen, selection, seen, d),
            None => seen,
        }
    };
    if let (Some(pt), Some(id)) = (pointer_in, sel_single) {
        if !dragging && !space {
            if let Some(r) = sel_rect_of(id) {
                let sr = Rect::from_min_max(to_scr(r.min.x, r.min.y), to_scr(r.max.x, r.max.y));
                let locked = cx.s.project.find(id).map(|w| w.locked).unwrap_or(false);
                if !locked {
                    for (hx, hy, hp) in handle_positions(sr) {
                        if Rect::from_center_size(hp, Vec2::splat(HANDLE + 5.0)).contains(pt) {
                            over_handle = Some((hx, hy));
                        }
                    }
                }
            }
        }
    }
    if !dragging {
        cx.ui.hover = match (pointer_in, &frame) {
            (Some(pt), Some(f)) if hovered && over_handle.is_none() => picker(&cx.s.project, &selection, f, pt),
            _ => None,
        };
    }
    if let Some((hx, hy)) = over_handle {
        ui.ctx().set_cursor_icon(cursor_for(hx, hy));
    }

    // ---- palette drag preview -------------------------------------------------------------------
    let mut drop_highlight: Option<Id> = None;
    if let Some(payload) = resp.dnd_hover_payload::<PaletteDrag>() {
        if let Some(pt) = pointer_in {
            let d = to_design(pt);
            drop_highlight = drop_target(cx, &payload.0, d);
            let label = registry::preset(&payload.0).map(|p| p.label).or_else(|| registry::widget_def(&payload.0).map(|w| w.label)).unwrap_or("Widget");
            let g = painter.layout_no_wrap(format!("+ {label}"), FontId::proportional(12.0), p.accent_text);
            let r = Rect::from_min_size(pt + Vec2::new(14.0, 10.0), g.size() + Vec2::new(14.0, 8.0));
            painter.rect_filled(r, 4.0, p.accent);
            painter.galley(r.min + Vec2::new(7.0, 4.0), g, p.accent_text);
        }
    }
    if let Some(payload) = resp.dnd_release_payload::<PaletteDrag>() {
        if let Some(pt) = pointer_in {
            let d = to_design(pt);
            let parent = drop_target(cx, &payload.0, d);
            let (ox, oy) = parent
                .and_then(|id| frame.as_ref().and_then(|f| f.rect_of(id)))
                .map(|r| r.origin)
                .unwrap_or((0, 0));
            cx.acts.push(Action::AddFromPalette { kind: payload.0.clone(), parent, at: Some((d.x as i32 - ox, d.y as i32 - oy)) });
        }
    }
    if let Some(id) = drop_highlight {
        if let Some(r) = sel_rect_of(id) {
            let sr = Rect::from_min_max(to_scr(r.min.x, r.min.y), to_scr(r.max.x, r.max.y));
            painter.rect(sr, 0.0, theme::Palette::tint(p.accent, 0.10), Stroke::new(2.0, p.accent), egui::StrokeKind::Inside);
        }
    }

    // ---- interaction ----------------------------------------------------------------------------
    // Selection happens on mouse-down (a quick click never becomes a "drag" in egui).
    let pressed = ui.input(|i| i.pointer.primary_pressed()) && resp.contains_pointer() && !space && !over_pill;
    if pressed {
        if let Some(press) = ui.input(|i| i.pointer.press_origin()) {
            // resize handle?
            let mut started = false;
            if let Some(id) = sel_single {
                if let (Some(r), Some(w)) = (frame.as_ref().and_then(|f| f.rect_of(id)), cx.s.project.find(id)) {
                    let sr = Rect::from_min_max(to_scr(r.rect.x as f32, r.rect.y as f32), to_scr((r.rect.x + r.rect.w) as f32, (r.rect.y + r.rect.h) as f32));
                    if !w.locked {
                        for (hx, hy, hp) in handle_positions(sr) {
                            if Rect::from_center_size(hp, Vec2::splat(HANDLE + 5.0)).contains(press) {
                                let (ax, ay) = anchors(&w.align);
                                cx.ui.drag = Some(Drag::Resize { id, hx, hy, rect: r.rect, x0: w.x, y0: w.y, ax, ay, start: to_design(press) });
                                started = true;
                                break;
                            }
                        }
                    }
                }
            }
            if !started {
                let d = to_design(press);
                let target = frame.as_ref().and_then(|f| picker(&cx.s.project, &cx.s.selection, f, press));
                let shift = ui.input(|i| i.modifiers.shift);
                // a click on a tab button of a tab view selects that tab
                let target = target.map(|t| tab_bar_hit(cx, frame.as_deref(), t, d).unwrap_or(t));
                match target {
                    Some(t) if Some(t) != current_screen => {
                        let mut start_drag = cx.s.project.find(t).map(|w| w.kind != "tab").unwrap_or(true);
                        if shift && cx.s.selection.contains(&t) {
                            cx.s.selection.retain(|s| *s != t);
                            start_drag = false;
                        } else if !cx.s.selection.contains(&t) && !in_multi_selection(&cx.s.project, &cx.s.selection, t) {
                            if shift {
                                cx.s.selection.retain(|s| Some(*s) != current_screen);
                                cx.s.selection.push(t);
                            } else {
                                cx.s.select(t);
                            }
                            cx.ui.inspect_style = None;
                        }
                        if start_drag {
                            let mut items = vec![];
                            for sid in movable_selection(&cx.s.project, &cx.s.selection) {
                                if Some(sid) == current_screen {
                                    continue;
                                }
                                if let (Some(w), Some(r)) = (cx.s.project.find(sid), frame.as_ref().and_then(|f| f.rect_of(sid))) {
                                    if !w.locked {
                                        items.push((sid, w.x, w.y, r.rect));
                                    }
                                }
                            }
                            cx.ui.drag = Some(Drag::Move { items, start: d, moved: false });
                        }
                    }
                    _ => {
                        // empty space (or the bare screen): select the screen, i.e. deselect widgets
                        if !shift {
                            if let Some(cs) = current_screen {
                                cx.s.select(cs);
                                cx.ui.inspect_style = None;
                            }
                        }
                    }
                }
            }
        }
    } else if resp.clicked_by(egui::PointerButton::Primary) && !space && ui.input(|i| !i.modifiers.shift) && cx.s.selection.len() > 1 {
        // plain click on a member of a multi-selection (or on something inside one) narrows the selection to what was hit
        if let (Some(pt), Some(f)) = (pointer_in, &frame) {
            if let Some(t) = picker(&cx.s.project, &cx.s.selection, f, pt) {
                if cx.s.selection.contains(&t) || in_multi_selection(&cx.s.project, &cx.s.selection, t) {
                    cx.s.select(t);
                }
            }
        }
    } else if resp.clicked_by(egui::PointerButton::Secondary) || resp.secondary_clicked() {
        if let (Some(pt), Some(f)) = (pointer_in, &frame) {
            if let Some(t) = picker(&cx.s.project, &cx.s.selection, f, pt) {
                if !cx.s.selection.contains(&t) {
                    cx.s.select(t);
                }
            }
        }
    }

    // dragging
    cx.ui.snap_lines.clear();
    if resp.dragged_by(egui::PointerButton::Primary) && !space {
        if let (Some(drag), Some(pt)) = (cx.ui.drag.clone(), ui.input(|i| i.pointer.interact_pos())) {
            let d = to_design(pt);
            match drag {
                Drag::Move { items, start, .. } => {
                    let snap = cx.set.snap.max(1) as f32;
                    let mut dx = ((d.x - start.x) / snap).round() * snap;
                    let mut dy = ((d.y - start.y) / snap).round() * snap;
                    let mut moved = false;
                    if items.len() == 1 {
                        let (id, _, _, r0) = &items[0];
                        let layout = parent_layout_kind(cx, *id);
                        if layout == "none" {
                            // snapping to parent / sibling edges
                            if let Some(f) = &frame {
                                let parent = cx.s.project.parent_of(*id);
                                let tol = SNAP_PX / zoom;
                                let mut xs: Vec<f32> = vec![];
                                let mut ys: Vec<f32> = vec![];
                                for r in &f.info.rects {
                                    if r.id == *id || r.hidden {
                                        continue;
                                    }
                                    let is_rel = Some(r.id) == parent || cx.s.project.parent_of(r.id) == parent;
                                    if !is_rel {
                                        continue;
                                    }
                                    let rr = r.rect;
                                    xs.extend([rr.x as f32, (rr.x + rr.w) as f32, rr.x as f32 + rr.w as f32 / 2.0]);
                                    ys.extend([rr.y as f32, (rr.y + rr.h) as f32, rr.y as f32 + rr.h as f32 / 2.0]);
                                }
                                let mine_x = [r0.x as f32 + dx, (r0.x + r0.w) as f32 + dx, r0.x as f32 + r0.w as f32 / 2.0 + dx];
                                let mine_y = [r0.y as f32 + dy, (r0.y + r0.h) as f32 + dy, r0.y as f32 + r0.h as f32 / 2.0 + dy];
                                let mut best_x: Option<(f32, f32)> = None;
                                for m in mine_x {
                                    for c in &xs {
                                        let diff = c - m;
                                        if diff.abs() <= tol && best_x.map(|b| diff.abs() < b.0.abs()).unwrap_or(true) {
                                            best_x = Some((diff, *c));
                                        }
                                    }
                                }
                                let mut best_y: Option<(f32, f32)> = None;
                                for m in mine_y {
                                    for c in &ys {
                                        let diff = c - m;
                                        if diff.abs() <= tol && best_y.map(|b| diff.abs() < b.0.abs()).unwrap_or(true) {
                                            best_y = Some((diff, *c));
                                        }
                                    }
                                }
                                if let Some((diff, line)) = best_x {
                                    dx += diff;
                                    cx.ui.snap_lines.push((true, line));
                                }
                                if let Some((diff, line)) = best_y {
                                    dy += diff;
                                    cx.ui.snap_lines.push((false, line));
                                }
                            }
                        } else if layout == "flex" {
                            reorder_flex(cx, *id, &frame, d);
                        }
                    }
                    for (id, x0, y0, _) in &items {
                        if parent_layout_kind(cx, *id) != "none" {
                            continue;
                        }
                        if let Some(w) = cx.s.project.find_mut(*id) {
                            let (nx, ny) = (x0 + dx.round() as i32, y0 + dy.round() as i32);
                            if w.x != nx || w.y != ny {
                                w.x = nx;
                                w.y = ny;
                                moved = true;
                            }
                        }
                    }
                    if moved || dx != 0.0 || dy != 0.0 {
                        if let Some(Drag::Move { moved: m, .. }) = cx.ui.drag.as_mut() {
                            *m = true;
                        }
                    }
                    ui.ctx().set_cursor_icon(CursorIcon::Move);
                }
                Drag::Resize { id, hx, hy, rect: r0, x0, y0, ax, ay, start } => {
                    let snap = cx.set.snap.max(1) as f32;
                    let dx = ((d.x - start.x) / snap).round() * snap;
                    let dy = ((d.y - start.y) / snap).round() * snap;
                    let (mut nw, mut dl) = (r0.w as f32, 0.0f32);
                    if hx == -1 {
                        nw = (r0.w as f32 - dx).max(1.0);
                        dl = r0.w as f32 - nw;
                    } else if hx == 1 {
                        nw = (r0.w as f32 + dx).max(1.0);
                    }
                    let (mut nh, mut dt) = (r0.h as f32, 0.0f32);
                    if hy == -1 {
                        nh = (r0.h as f32 - dy).max(1.0);
                        dt = r0.h as f32 - nh;
                    } else if hy == 1 {
                        nh = (r0.h as f32 + dy).max(1.0);
                    }
                    let in_layout = parent_layout_kind(cx, id) != "none";
                    if let Some(w) = cx.s.project.find_mut(id) {
                        if hx != 0 {
                            w.w = Dim::Px(nw.round() as i32);
                        }
                        if hy != 0 {
                            w.h = Dim::Px(nh.round() as i32);
                        }
                        if !in_layout {
                            w.x = x0 + (dl + ax * (nw - r0.w as f32)).round() as i32;
                            w.y = y0 + (dt + ay * (nh - r0.h as f32)).round() as i32;
                        }
                    }
                    ui.ctx().set_cursor_icon(cursor_for(hx, hy));
                }
            }
        }
    }
    // Dropping a widget on a container puts it inside; Ctrl (Cmd) leaves it where it is in the hierarchy.
    let mut nest_into: Option<(Id, Pos2)> = None;
    if let (Some(Drag::Move { items, start, moved: true }), Some(pt), Some(f), Some(screen)) = (&cx.ui.drag, ui.input(|i| i.pointer.interact_pos()), &frame, current_screen) {
        let d = to_design(pt);
        // a click that wobbles by a few pixels is not a drop
        if ((d - *start) * zoom).length() > 6.0 && !ui.input(|i| i.modifiers.command) {
            let ids: Vec<Id> = items.iter().map(|i| i.0).collect();
            nest_into = drag_target(&cx.s.project, &f.info.rects, screen, &ids, d).filter(|t| changes_parent(&cx.s.project, &ids, *t)).map(|t| (t, pt));
        }
    }
    if resp.drag_stopped() || ui.input(|i| i.pointer.primary_released()) {
        if let (Some(Drag::Move { items, start, .. }), Some((target, pt))) = (&cx.ui.drag, nest_into.take()) {
            let origin = frame.as_ref().and_then(|f| f.rect_of(target)).map(|r| r.origin).unwrap_or((0, 0));
            let moved_by = to_design(pt) - *start;
            let drops: Vec<(Id, (i32, i32))> = items
                .iter()
                .map(|(id, x0, y0, r0)| {
                    // a widget that moved freely has its snapped offset; one held by a layout follows the pointer
                    let (dx, dy) = match cx.s.project.find(*id) {
                        Some(w) if parent_layout_kind(cx, *id) == "none" => (w.x - x0, w.y - y0),
                        _ => (moved_by.x.round() as i32, moved_by.y.round() as i32),
                    };
                    (*id, (r0.x + dx, r0.y + dy))
                })
                .collect();
            nest_dropped(&mut cx.s.project, target, &drops, origin);
        }
        cx.ui.drag = None;
        cx.ui.snap_lines.clear();
    }

    // double click -> inline text edit
    if resp.double_clicked() {
        if let Some(id) = cx.ui.hover.or(sel_single) {
            start_inline_edit(cx, id);
        }
    }

    // ---- overlays ---------------------------------------------------------------------------------
    if let Some((target, pt)) = nest_into {
        if let (Some(r), Some(w)) = (sel_rect_of(target), cx.s.project.find(target)) {
            let sr = Rect::from_min_max(to_scr(r.min.x, r.min.y), to_scr(r.max.x, r.max.y));
            painter.rect(sr, 0.0, theme::Palette::tint(p.accent, 0.10), Stroke::new(2.0, p.accent), egui::StrokeKind::Inside);
            let key = if ui.ctx().os().is_mac() { "⌘" } else { "Ctrl" };
            let g = painter.layout_no_wrap(format!("Into {} · {key} keeps it out", w.name), FontId::proportional(12.0), p.accent_text);
            let tag = Rect::from_min_size(pt + Vec2::new(14.0, 10.0), g.size() + Vec2::new(14.0, 8.0));
            painter.rect_filled(tag, 4.0, p.accent);
            painter.galley(tag.min + Vec2::new(7.0, 4.0), g, p.accent_text);
        }
    }
    if let Some(h) = cx.ui.hover {
        if Some(h) != current_screen && !selection.contains(&h) {
            if let Some(r) = sel_rect_of(h) {
                let sr = Rect::from_min_max(to_scr(r.min.x, r.min.y), to_scr(r.max.x, r.max.y));
                painter.rect_stroke(sr, 0.0, Stroke::new(1.0, theme::Palette::tint(p.accent, 0.75)), egui::StrokeKind::Outside);
                if let Some(w) = cx.s.project.find(h) {
                    let kind_label = registry::widget_def(&w.kind).map(|d| d.label).unwrap_or(w.kind.as_str());
                    badge(&painter, sr.left_top(), &w.name, kind_label, p.text_dim, p.bg_raised, &p, false);
                }
            }
        }
    }
    for id in &selection {
        if Some(*id) == current_screen {
            continue;
        }
        let Some(r) = sel_rect_of(*id) else { continue };
        let sr = Rect::from_min_max(to_scr(r.min.x, r.min.y), to_scr(r.max.x, r.max.y));
        // parent outline
        if sel_single == Some(*id) {
            if let Some(par) = cx.s.project.parent_of(*id) {
                if Some(par) != current_screen {
                    if let Some(pr) = sel_rect_of(par) {
                        let psr = Rect::from_min_max(to_scr(pr.min.x, pr.min.y), to_scr(pr.max.x, pr.max.y));
                        dashed_rect(&painter, psr, Stroke::new(1.0, theme::Palette::tint(p.guide, 0.6)));
                    }
                }
            }
        }
        painter.rect_filled(sr, 0.0, theme::Palette::tint(p.accent, 0.07));
        painter.rect_stroke(sr, 0.0, Stroke::new(1.5, p.accent), egui::StrokeKind::Outside);
        if let Some(w) = cx.s.project.find(*id) {
            badge(&painter, sr.left_top(), &w.name, &format!("{} × {}", r.width() as i32, r.height() as i32), p.accent_text, p.accent, &p, true);
            if w.locked {
                painter.text(sr.right_top() + Vec2::new(-4.0, -12.0), Align2::RIGHT_CENTER, icons::LOCK, FontId::new(12.0, egui::FontFamily::Name(theme::ICON_FAMILY.into())), p.accent);
            }
        }
        if sel_single == Some(*id) && !cx.s.project.find(*id).map(|w| w.locked).unwrap_or(false) {
            for (_, _, hp) in handle_positions(sr) {
                let hr = Rect::from_center_size(hp, Vec2::splat(HANDLE));
                painter.rect(hr, 1.5, Color32::WHITE, Stroke::new(1.5, p.accent), egui::StrokeKind::Inside);
            }
        }
    }
    // snap guides
    for (vertical, v) in &cx.ui.snap_lines {
        if *vertical {
            let x = origin.x + v * zoom;
            painter.line_segment([Pos2::new(x, img_rect.top()), Pos2::new(x, img_rect.bottom())], Stroke::new(1.0, p.guide));
        } else {
            let y = origin.y + v * zoom;
            painter.line_segment([Pos2::new(img_rect.left(), y), Pos2::new(img_rect.right(), y)], Stroke::new(1.0, p.guide));
        }
    }

    // rulers on top of everything
    if cx.set.show_rulers {
        draw_rulers(&painter, rect, origin, zoom, pointer_in, &p);
    }

    // context menu
    resp.context_menu(|ui| {
        if let Some(id) = cx.s.selection.first().copied() {
            crate::outline::context_menu(ui, cx, id);
        }
    });

    // inline editor
    inline_editor(ui, cx, &frame, origin, zoom);
}

/// The compact floating view toolbar at the bottom-centre of the canvas: zoom, fit, rulers, grid,
/// widget bounds and snap. Bound directly to `cx.ui.zoom` / `cx.set.show_*` so the View menu and
/// the pill always agree. Returns the screen rect it covers (the canvas ignores clicks there).
fn view_pill(ui: &mut Ui, cx: &mut Cx, canvas_rect: egui::Rect) -> egui::Rect {
    let p = pal(ui);
    let ctx = ui.ctx().clone();
    let pos = canvas_rect.center_bottom() + Vec2::new(0.0, -theme::S4);
    let resp = egui::Area::new(egui::Id::new("canvas-view-pill"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos)
        .pivot(Align2::CENTER_BOTTOM)
        .show(&ctx, |ui| {
            egui::Frame::new()
                .fill(p.bg_overlay)
                .stroke(Stroke::new(1.0, p.border_strong))
                .corner_radius(theme::R_LG)
                .shadow(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(70) })
                .inner_margin(egui::Margin::symmetric(theme::S3 as i8, theme::S2 as i8))
                .show(ui, |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.spacing_mut().item_spacing.x = theme::S1;
                        let zoom_out_tip = format!("Zoom out ({})", theme::shortcut_label(ui.ctx(), egui::Modifiers::COMMAND, "-"));
                        if theme::icon_button(ui, icons::ZOOM_OUT, &zoom_out_tip, false).clicked() {
                            cx.acts.push(Action::ZoomOut);
                        }
                        let ms_tip = if cx.pv.pending {
                            "LVGL is rendering… · click to fit to window".to_string()
                        } else {
                            format!("LVGL rendered in {:.1} ms · click to fit to window", cx.pv.last_ms)
                        };
                        if theme::button(ui, &format!("{:.0}%", cx.ui.zoom * 100.0), None, theme::Kind::Ghost).on_hover_text(ms_tip).clicked() {
                            cx.acts.push(Action::ZoomFit);
                        }
                        let zoom_in_tip = format!("Zoom in ({})", theme::shortcut_label(ui.ctx(), egui::Modifiers::COMMAND, "="));
                        if theme::icon_button(ui, icons::ZOOM_IN, &zoom_in_tip, false).clicked() {
                            cx.acts.push(Action::ZoomIn);
                        }
                        let fit_tip = format!("Fit to window ({})", theme::shortcut_label(ui.ctx(), egui::Modifiers::COMMAND, "0"));
                        if theme::icon_button(ui, icons::SCAN, &fit_tip, false).clicked() {
                            cx.acts.push(Action::ZoomFit);
                        }
                        theme::separator_v(ui);
                        if theme::icon_button(ui, icons::RULER, "Rulers", cx.set.show_rulers).clicked() {
                            cx.set.show_rulers = !cx.set.show_rulers;
                        }
                        if theme::icon_button(ui, icons::GRID_3X3, "Grid", cx.set.show_grid).clicked() {
                            cx.set.show_grid = !cx.set.show_grid;
                        }
                        if theme::icon_button(ui, icons::SQUARE_DASHED, "Show widget bounds", cx.set.show_bounds).clicked() {
                            cx.set.show_bounds = !cx.set.show_bounds;
                        }
                        theme::separator_v(ui);
                        ui.label(theme::caption(ui, "Snap"));
                        egui::ComboBox::from_id_salt("snap")
                            .width(50.0)
                            .selected_text(if cx.set.snap <= 1 { "off".to_string() } else { format!("{} px", cx.set.snap) })
                            .show_ui(ui, |ui| {
                                for s in [1u32, 2, 4, 5, 8, 10, 16] {
                                    ui.selectable_value(&mut cx.set.snap, s, if s == 1 { "off".to_string() } else { format!("{s} px") });
                                }
                            });
                    });
                });
        });
    resp.response.rect.expand(4.0)
}

fn reorder_flex(cx: &mut Cx, id: Id, frame: &Option<std::sync::Arc<lvs_sim::Frame>>, d: Pos2) {
    let Some(f) = frame else { return };
    let Some(parent) = cx.s.project.parent_of(id) else { return };
    let Some(par) = cx.s.project.find(parent) else { return };
    let column = par.layout.flow.starts_with("column");
    let siblings: Vec<Id> = par.children.iter().map(|c| c.id).collect();
    let Some(my_idx) = siblings.iter().position(|s| *s == id) else { return };
    // find the sibling whose centre the pointer has crossed
    for (i, sid) in siblings.iter().enumerate() {
        if *sid == id {
            continue;
        }
        let Some(r) = f.rect_of(*sid) else { continue };
        let center = if column { r.rect.y as f32 + r.rect.h as f32 / 2.0 } else { r.rect.x as f32 + r.rect.w as f32 / 2.0 };
        let p = if column { d.y } else { d.x };
        let inside = r.rect.contains(d.x as i32, d.y as i32);
        if inside && ((i > my_idx && p > center) || (i < my_idx && p < center)) {
            let _ = lvs_core::ops::move_widget(&mut cx.s.project, id, parent, Some(if i > my_idx { i + 1 } else { i }));
            return;
        }
    }
}

/// Non-interactive helper painted over an empty screen: explains how to add the first widget.
fn paint_empty_hint(painter: &egui::Painter, img_rect: Rect, p: &theme::Palette) {
    if img_rect.width() < 96.0 || img_rect.height() < 64.0 {
        return;
    }
    let wrap = (img_rect.width() - 48.0).clamp(80.0, 320.0);
    let text = painter.layout(
        "Drag a widget from the left onto the screen, or click one to add it".to_string(),
        FontId::proportional(theme::FS_BODY_SMALL),
        p.text_dim,
        wrap,
    );
    let icon = painter.layout_no_wrap(
        icons::MOUSE_POINTER.to_string(),
        FontId::new(20.0, egui::FontFamily::Name(theme::ICON_FAMILY.into())),
        p.text_faint,
    );
    let content_w = text.size().x.max(icon.size().x);
    let size = Vec2::new(content_w + 32.0, icon.size().y + 8.0 + text.size().y + 24.0);
    if size.x > img_rect.width() - 8.0 || size.y > img_rect.height() - 8.0 {
        return;
    }
    let card = Rect::from_center_size(img_rect.center(), size);
    let shadow = egui::epaint::Shadow { offset: [0, 3], blur: 14, spread: 0, color: Color32::from_black_alpha(60) };
    painter.add(shadow.as_shape(card, theme::R_MD));
    painter.rect(card, theme::R_MD, p.bg_overlay, Stroke::new(1.0, p.border_strong), egui::StrokeKind::Inside);
    let icon_pos = egui::pos2(card.center().x - icon.size().x / 2.0, card.top() + 12.0);
    let text_pos = egui::pos2(card.center().x - text.size().x / 2.0, icon_pos.y + icon.size().y + 6.0);
    painter.galley(icon_pos, icon, p.text_faint);
    painter.galley(text_pos, text, p.text_dim);
}

#[allow(clippy::too_many_arguments)]
fn badge(painter: &egui::Painter, anchor: Pos2, left: &str, right: &str, fg: Color32, bg: Color32, p: &theme::Palette, strong: bool) {
    let text = format!("{left}  {right}");
    let g = painter.layout_no_wrap(text, FontId::new(10.5, egui::FontFamily::Name(theme::MEDIUM.into())), fg);
    let size = g.size() + Vec2::new(10.0, 4.0);
    let r = Rect::from_min_size(anchor - Vec2::new(0.0, size.y + 2.0), size);
    painter.rect(r, 2.0, bg, if strong { Stroke::NONE } else { Stroke::new(1.0, p.border_strong) }, egui::StrokeKind::Inside);
    painter.galley(r.min + Vec2::new(5.0, 2.0), g, fg);
}

fn dashed_rect(painter: &egui::Painter, r: Rect, stroke: Stroke) {
    let pts = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
    for w in pts.windows(2) {
        painter.extend(epaint::Shape::dashed_line(&[w[0], w[1]], stroke, 5.0, 4.0));
    }
}

// ---------------------------------------------------------------------------------------------
// Inline text editing
// ---------------------------------------------------------------------------------------------

fn text_prop_of(w: &Widget) -> Option<&'static str> {
    match w.kind.as_str() {
        "label" | "checkbox" | "list_button" | "list_text" | "msgbox" => Some("text"),
        "tab" => Some("title"),
        _ => None,
    }
}

fn start_inline_edit(cx: &mut Cx, id: Id) {
    let Some(w) = cx.s.project.find(id) else { return };
    // buttons: edit their first label
    let target = if w.kind == "button" { w.children.iter().find(|c| c.kind == "label").map(|c| c.id) } else { Some(id) };
    let Some(tid) = target else { return };
    let Some(tw) = cx.s.project.find(tid) else { return };
    if let Some(prop) = text_prop_of(tw) {
        let text = lvs_core::palette::symbols_to_tokens(tw.prop_str(prop).unwrap_or(""));
        cx.s.select(tid);
        cx.ui.inline_edit = Some(InlineEdit { id: tid, prop: prop.into(), text, first: true });
    }
}

/// Inline edits are single-line for props that are not `PropKind::Multiline` (checkbox, tab,
/// list item, …), for labels that only scroll/clip on one line, and for a button's caption label.
fn inline_multiline(project: &Project, w: &Widget, prop: &str) -> bool {
    let Some(pd) = registry::widget_def(&w.kind).and_then(|d| d.prop(prop)) else { return false };
    if !matches!(pd.kind, PropKind::Multiline) {
        return false;
    }
    match w.kind.as_str() {
        "label" => {
            let in_button = project.parent_of(w.id).and_then(|p| project.find(p)).map(|p| p.kind == "button").unwrap_or(false);
            if in_button {
                false
            } else {
                w.props.get("long_mode").and_then(|v| v.as_str()).unwrap_or("wrap") == "wrap"
            }
        }
        "textarea" => !w.props.get("one_line").and_then(|v| v.as_bool()).unwrap_or(false),
        _ => true,
    }
}

fn inline_editor(ui: &mut Ui, cx: &mut Cx, frame: &Option<std::sync::Arc<lvs_sim::Frame>>, origin: Pos2, zoom: f32) {
    let Some((edit_id, edit_prop)) = cx.ui.inline_edit.as_ref().map(|e| (e.id, e.prop.clone())) else { return };
    let multiline = cx.s.project.find(edit_id).map(|w| inline_multiline(&cx.s.project, w, &edit_prop)).unwrap_or(true);
    let Some(ed) = cx.ui.inline_edit.as_mut() else { return };
    let Some(r) = frame.as_ref().and_then(|f| f.rect_of(ed.id)) else {
        cx.ui.inline_edit = None;
        return;
    };
    let sr = Rect::from_min_size(origin + Vec2::new(r.rect.x as f32, r.rect.y as f32) * zoom, Vec2::new(r.rect.w as f32, r.rect.h as f32) * zoom);
    let pos = sr.left_top() - Vec2::new(4.0, 4.0);
    let mut commit = false;
    let mut cancel = false;
    let id = egui::Id::new("inline-edit");
    egui::Area::new(id).order(egui::Order::Foreground).fixed_pos(pos).show(ui.ctx(), |ui| {
        egui::Frame::popup(ui.style()).inner_margin(egui::Margin::same(4)).show(ui, |ui| {
            let width = (sr.width() + 40.0).max(160.0);
            let te = if multiline {
                egui::TextEdit::multiline(&mut ed.text).desired_width(width).desired_rows(1)
            } else {
                egui::TextEdit::singleline(&mut ed.text).desired_width(width)
            };
            let resp = ui.add(te);
            if ed.first {
                resp.request_focus();
                ed.first = false;
            }
            let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
            let enter = !multiline && (resp.lost_focus() || resp.has_focus()) && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if (resp.lost_focus() || enter) && !esc {
                commit = true;
            }
            if esc {
                cancel = true;
            }
            let hint = if multiline { "Enter = newline · click away to apply · Esc cancels" } else { "Enter = apply · Esc = cancel" };
            ui.label(theme::caption(ui, hint));
        });
    });
    if cancel {
        cx.ui.inline_edit = None;
    } else if commit {
        let (id, prop, text) = (ed.id, ed.prop.clone(), lvs_core::palette::tokens_to_symbols(&ed.text));
        if let Some(w) = cx.s.project.find_mut(id) {
            w.props.insert(prop, serde_json::json!(text));
        }
        cx.ui.inline_edit = None;
    }
}

// ---------------------------------------------------------------------------------------------
// Simulation input
// ---------------------------------------------------------------------------------------------

fn simulate(ui: &mut Ui, cx: &mut Cx, resp: &egui::Response, img_rect: Rect, zoom: f32, origin: Pos2) {
    let pos = ui.input(|i| i.pointer.hover_pos().or(i.pointer.latest_pos()));
    let down = ui.input(|i| i.pointer.primary_down());
    if let Some(pt) = pos {
        let inside = img_rect.contains(pt) || down;
        if inside && (resp.hovered() || down) {
            let d = (pt - origin) / zoom;
            cx.pv.sim.pointer(d.x.floor() as i32, d.y.floor() as i32, down && resp.is_pointer_button_down_on());
            ui.ctx().set_cursor_icon(CursorIcon::Default);
        }
    }
    if resp.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta);
        if scroll.y != 0.0 {
            cx.pv.sim.wheel(if scroll.y > 0.0 { -1 } else { 1 });
        }
        let events = ui.input(|i| i.events.clone());
        for e in events {
            match e {
                egui::Event::Text(t) => {
                    for ch in t.chars() {
                        cx.pv.sim.key(ch as u32);
                    }
                }
                egui::Event::Key { key, pressed: true, .. } => {
                    let k = match key {
                        egui::Key::Backspace => Some(8),
                        egui::Key::Enter => Some(10),
                        egui::Key::ArrowUp => Some(17),
                        egui::Key::ArrowDown => Some(18),
                        egui::Key::ArrowRight => Some(19),
                        egui::Key::ArrowLeft => Some(20),
                        egui::Key::Delete => Some(127),
                        egui::Key::Home => Some(2),
                        egui::Key::End => Some(3),
                        egui::Key::Tab => Some(9),
                        _ => None,
                    };
                    if let Some(k) = k {
                        cx.pv.sim.key(k);
                    }
                }
                _ => {}
            }
        }
    }
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
}

/// With several widgets selected, a press on something *inside* one of them (a label in a selected
/// button, say) must not collapse the selection to that child: the whole selection is dragged.
fn in_multi_selection(project: &Project, selection: &[Id], hit: Id) -> bool {
    selection.len() > 1 && std::iter::successors(project.parent_of(hit), |h| project.parent_of(*h)).any(|a| selection.contains(&a))
}

/// The selected widgets that a drag moves: a widget whose ancestor is selected as well already
/// moves with it, moving it again would double its offset.
fn movable_selection(project: &Project, selection: &[Id]) -> Vec<Id> {
    selection.iter().copied().filter(|id| !std::iter::successors(project.parent_of(*id), |h| project.parent_of(*h)).any(|a| selection.contains(&a))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use lvs_core::{ops, templates};

    #[test]
    fn dragging_a_multi_selection_keeps_it_and_does_not_double_move() {
        let mut p = templates::blank("t", 480, 320);
        let screen = p.screens[0].id;
        let a = ops::add_widget(&mut p, screen, "container", None).unwrap();
        let child = ops::add_widget(&mut p, a, "label", None).unwrap();
        let b = ops::add_widget(&mut p, screen, "button", None).unwrap();
        let other = ops::add_widget(&mut p, screen, "button", None).unwrap();
        // two widgets selected; a press on the label inside the first keeps both
        assert!(in_multi_selection(&p, &[a, b], child));
        // a single selection drills down as before, and unrelated widgets are not "inside"
        assert!(!in_multi_selection(&p, &[a], child));
        assert!(!in_multi_selection(&p, &[a, b], other));
        // a container and its own child selected together: only the container is moved
        assert_eq!(movable_selection(&p, &[a, child, b]), vec![a, b]);
        assert_eq!(movable_selection(&p, &[child, other]), vec![child, other]);
    }

    fn rect(id: Id, x: i32, y: i32, w: i32, h: i32) -> lvs_sim::WidgetRect {
        let rect = lvs_sim::Rect { x, y, w, h };
        lvs_sim::WidgetRect { id, rect, clip: rect, hidden: false, out_of_view: false, origin: (x, y) }
    }

    /// A rect the runtime does not draw because it is outside a parent.
    fn lost(id: Id, x: i32, y: i32, w: i32, h: i32) -> lvs_sim::WidgetRect {
        lvs_sim::WidgetRect { clip: lvs_sim::Rect::default(), hidden: true, out_of_view: true, ..rect(id, x, y, w, h) }
    }

    #[test]
    fn widgets_outside_the_screen_or_their_parent_can_still_be_picked() {
        let mut p = templates::blank("t", 480, 320);
        let screen = p.screens[0].id;
        let bx = ops::add_widget(&mut p, screen, "container", None).unwrap();
        let inside = ops::add_widget(&mut p, bx, "label", None).unwrap();
        let outside = ops::add_widget(&mut p, bx, "label", None).unwrap();
        let off = ops::add_widget(&mut p, screen, "button", None).unwrap();
        let other = ops::add_widget(&mut p, screen, "button", None).unwrap();
        let rects = [rect(screen, 0, 0, 480, 320), rect(bx, 20, 20, 200, 200), rect(inside, 40, 40, 40, 20), lost(outside, 300, 40, 40, 20), lost(off, 600, 40, 80, 40), rect(other, 290, 30, 80, 40)];
        assert!(is_stray(&p, &rects, screen, outside) && is_stray(&p, &rects, screen, off));
        assert!(!is_stray(&p, &rects, screen, inside));
        let at = |p: &Project, sel: &[Id], seen: Option<Id>, x: f32, y: f32| pick(p, &rects, screen, sel, seen, Pos2::new(x, y));
        // off the screen nothing is drawn, the outline is all there is to take hold of
        assert_eq!(at(&p, &[], None, 610.0, 50.0), Some(off));
        // outside its container, with only the screen behind it
        assert_eq!(at(&p, &[], Some(screen), 302.0, 62.0), Some(screen), "not on it");
        assert_eq!(at(&p, &[], Some(screen), 302.0, 42.0), Some(outside));
        // something else in front of it wins, until the stray is the one selected
        assert_eq!(at(&p, &[], Some(other), 310.0, 45.0), Some(other));
        assert_eq!(at(&p, &[outside], Some(other), 310.0, 45.0), Some(outside));

        // a layout's overflow is scrolled out of view, not lost
        p.find_mut(bx).unwrap().layout.kind = "flex".into();
        assert!(!is_stray(&p, &rects, screen, outside));
    }

    #[test]
    fn a_widget_dropped_on_a_container_goes_inside_where_it_was_dropped() {
        let mut p = templates::blank("t", 480, 320);
        let screen = p.screens[0].id;
        let bx = ops::add_widget(&mut p, screen, "container", None).unwrap();
        let button = ops::add_widget(&mut p, screen, "button", None).unwrap();
        let label = ops::add_widget(&mut p, screen, "label", None).unwrap();
        let switch = ops::add_widget(&mut p, screen, "switch", None).unwrap();
        let rects = [rect(screen, 0, 0, 480, 320), rect(bx, 20, 20, 200, 200), rect(button, 300, 20, 100, 40), rect(label, 50, 50, 40, 20), rect(switch, 60, 100, 40, 20)];
        let at = |p: &Project, items: &[Id], x: f32, y: f32| drag_target(p, &rects, screen, items, Pos2::new(x, y));
        // over the box; the dragged widget itself is under the pointer too and is looked through
        assert_eq!(at(&p, &[label], 60.0, 60.0), Some(bx));
        // a button takes a label but not a switch, and the screen takes anything
        assert_eq!(at(&p, &[label], 320.0, 30.0), Some(button));
        assert_eq!(at(&p, &[switch], 320.0, 30.0), Some(screen));
        assert_eq!(at(&p, &[label], 450.0, 300.0), Some(screen));
        assert_eq!(at(&p, &[label], 900.0, 900.0), None);
        // a container cannot go into itself
        assert_eq!(at(&p, &[bx], 60.0, 60.0), Some(screen));
        assert!(!changes_parent(&p, &[bx], screen));

        nest_dropped(&mut p, bx, &[(switch, (60, 100)), (label, (50, 50))], (34, 34));
        let children: Vec<Id> = p.find(bx).unwrap().children.iter().map(|c| c.id).collect();
        assert_eq!(children, vec![label, switch], "z-order is kept");
        let w = p.find(label).unwrap();
        assert_eq!((w.x, w.y, w.align.as_str()), (16, 16, "top_left"));
        // moving within its parent is not a change, even into one that would not be picked for it
        assert_eq!(at(&p, &[switch], 100.0, 150.0), Some(bx));
        // and back out to the screen
        assert_eq!(at(&p, &[label], 450.0, 300.0), Some(screen));
        nest_dropped(&mut p, screen, &[(label, (400, 280))], (0, 0));
        assert_eq!(p.parent_of(label), Some(screen));
        assert_eq!((p.find(label).unwrap().x, p.find(label).unwrap().y), (400, 280));

        // a layout places its children itself
        p.find_mut(bx).unwrap().layout.kind = "flex".into();
        nest_dropped(&mut p, bx, &[(label, (50, 50))], (34, 34));
        assert_eq!((p.find(label).unwrap().x, p.find(label).unwrap().y), (0, 0));
    }
}
