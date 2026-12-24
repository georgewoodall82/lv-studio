//! Document editing commands shared by menus, shortcuts and context menus.

use serde_json::json;

use lvs_core::model::{Dim, Id, Project, Widget};
use lvs_core::{ops, registry};

use crate::state::*;

pub fn selected_roots(cx: &Cx) -> Vec<Id> {
    // drop selected widgets whose ancestor is also selected
    let p = &cx.s.project;
    cx.s.selection
        .iter()
        .copied()
        .filter(|id| {
            let path = p.path_to(*id);
            !path.iter().take(path.len().saturating_sub(1)).any(|a| cx.s.selection.contains(a))
        })
        .collect()
}

pub fn delete_selection(cx: &mut Cx) {
    let ids = selected_roots(cx);
    if ids.is_empty() {
        return;
    }
    cx.s.label_next_edit("Delete");
    let mut next_sel = None;
    for id in &ids {
        if cx.s.project.screen(*id).is_some() && !can_delete_screen(&cx.s.project, *id) {
            cx.toast_err("A project needs at least one screen");
            continue;
        }
        let parent = cx.s.project.parent_of(*id);
        match ops::remove_widget(&mut cx.s.project, *id) {
            Err(e) => cx.toast_err(e),
            Ok(removed) => {
                // a whole screen going is easy to miss: the Delete key does it when the screen itself is selected
                if removed.kind == "screen" {
                    cx.toast(format!("Deleted screen “{}” · Undo brings it back", removed.name));
                }
                next_sel = next_sel.or(parent);
            }
        }
    }
    cx.s.selection.clear();
    if let Some(p) = next_sel {
        if cx.s.project.find(p).is_some() {
            cx.s.selection = vec![p];
        }
    }
    fix_current_screen(cx);
}

fn fix_current_screen(cx: &mut Cx) {
    let ok = cx.s.current_screen.map(|c| cx.s.project.screen(c).is_some()).unwrap_or(false);
    if !ok {
        cx.s.current_screen = cx.s.project.screens.first().map(|s| s.id);
        cx.ui.fit_pending = false;
    }
}

pub fn duplicate_selection(cx: &mut Cx) {
    let ids = selected_roots(cx);
    let mut new = vec![];
    cx.s.label_next_edit("Duplicate");
    for id in ids {
        match ops::duplicate_widget(&mut cx.s.project, id) {
            Ok(n) => new.push(n),
            Err(e) => cx.toast_err(e),
        }
    }
    if !new.is_empty() {
        cx.s.selection = new;
    }
}

/// Put the selected widgets on the editor's clipboard. False when there was nothing to copy.
pub fn copy_selection(cx: &mut Cx) -> bool {
    let ids = selected_roots(cx);
    let items: Vec<Widget> = ids.iter().filter_map(|i| cx.s.project.find(*i)).filter(|w| w.kind != "screen").cloned().collect();
    if items.is_empty() {
        return false;
    }
    cx.ui.clipboard = serde_json::to_string(&items).ok();
    cx.toast(format!("Copied {} widget{}", items.len(), if items.len() == 1 { "" } else { "s" }));
    true
}

/// Take widgets from text pasted from the system clipboard (copied here or in another window). Anything else is
/// not ours to paste.
pub fn accept_clipboard(cx: &mut Cx, text: &str) -> bool {
    let ours = parse_clipboard(text).is_some();
    if ours {
        cx.ui.clipboard = Some(text.to_string());
    }
    ours
}

fn parse_clipboard(text: &str) -> Option<Vec<Widget>> {
    serde_json::from_str::<Vec<Widget>>(text).ok().filter(|w| !w.is_empty() && w.iter().all(|w| w.kind != "screen"))
}

/// Where pasted widgets go: into the selected widget when it can hold them, else next to it, else on the screen.
/// A widget that was itself copied gets its copy next to it: pasting straight after copying a button must not put
/// the new button inside the old one.
fn paste_target(p: &Project, selected: Option<Id>, screen: Option<Id>, items: &[Widget]) -> Option<Id> {
    let Some(t) = selected.or(screen) else { return None };
    let copied = items.iter().any(|i| i.id == t);
    let holds = p.find(t).is_some_and(|w| w.component.is_none() && items.iter().all(|i| registry::can_contain(&w.kind, &i.kind)));
    if holds && !copied {
        Some(t)
    } else {
        p.parent_of(t).or(screen)
    }
}

pub fn paste(cx: &mut Cx) {
    let Some(text) = cx.ui.clipboard.clone() else { return };
    let Some(items) = parse_clipboard(&text) else { return };
    let Some(parent) = paste_target(&cx.s.project, cx.s.selection.first().copied(), cx.s.current_screen, &items) else { return };
    cx.s.label_next_edit("Paste");
    let mut new = vec![];
    for w in items {
        let mut copy = ops::fresh_copy(&mut cx.s.project, &w);
        copy.x += 12;
        copy.y += 12;
        let id = copy.id;
        match ops::insert_widget(&mut cx.s.project, parent, copy, None) {
            Ok(_) => new.push(id),
            Err(e) => cx.toast_err(e),
        }
    }
    if !new.is_empty() {
        cx.s.selection = new;
    }
}

/// Copy, then delete what was copied. A selected screen cannot be copied, so it is never cut away.
pub fn cut_selection(cx: &mut Cx) -> bool {
    let taken = copy_selection(cx);
    if taken {
        cx.s.selection.retain(|id| cx.s.project.screen(*id).is_none());
        delete_selection(cx);
    }
    taken
}

pub fn bring_front(cx: &mut Cx, front: bool) {
    for id in z_order(&cx.s.project, selected_roots(cx), front) {
        let _ = ops::reorder(&mut cx.s.project, id, if front { 10_000 } else { -10_000 });
    }
}

/// The order to move widgets one by one to an end of their parent so they keep their order among themselves:
/// bottom-most first when bringing to the front, top-most first when sending to the back.
fn z_order(p: &Project, mut ids: Vec<Id>, front: bool) -> Vec<Id> {
    let index = |id: Id| p.parent_of(id).and_then(|parent| p.find(parent)).and_then(|w| w.children.iter().position(|c| c.id == id));
    ids.sort_by_key(|id| index(*id));
    if !front {
        ids.reverse();
    }
    ids
}

/// The first of `prefix1`, `prefix2`, … that is not taken (counting the existing items would repeat a name
/// after one was deleted).
pub fn free_name(prefix: &str, taken: impl Fn(&str) -> bool) -> String {
    (1..).map(|n| format!("{prefix}{n}")).find(|n| !taken(n)).unwrap_or_default()
}

pub fn wrap_in_container(cx: &mut Cx, id: Id) {
    let Some(w) = cx.s.project.find(id).cloned() else { return };
    if w.kind == "screen" {
        return;
    }
    let Some(parent) = cx.s.project.parent_of(id) else { return };
    if !registry::can_contain(&cx.s.project.find(parent).map(|p| p.kind.clone()).unwrap_or_default(), "container") {
        cx.toast_err("This widget cannot be wrapped here");
        return;
    }
    cx.s.label_next_edit("Wrap in container");
    let idx = cx.s.project.find(parent).unwrap().children.iter().position(|c| c.id == id).unwrap_or(0);
    let Ok(cid) = ops::add_widget(&mut cx.s.project, parent, "container", Some(idx)) else { return };
    let (x, y, wd, ht, align) = (w.x, w.y, w.w, w.h, w.align.clone());
    {
        let c = cx.s.project.find_mut(cid).unwrap();
        c.x = x;
        c.y = y;
        c.w = if matches!(wd, Dim::Content) { Dim::Px(100) } else { wd };
        c.h = if matches!(ht, Dim::Content) { Dim::Px(60) } else { ht };
        c.align = align;
        c.styles.insert("main".into(), [("bg_opa".to_string(), json!(0)), ("border_width".to_string(), json!(0)), ("pad_top".to_string(), json!(0)), ("pad_bottom".to_string(), json!(0)), ("pad_left".to_string(), json!(0)), ("pad_right".to_string(), json!(0))].into_iter().collect());
    }
    if ops::move_widget(&mut cx.s.project, id, cid, None).is_ok() {
        let m = cx.s.project.find_mut(id).unwrap();
        m.x = 0;
        m.y = 0;
        m.align = "top_left".into();
        cx.s.selection = vec![cid];
    }
}

pub fn add_from_palette(cx: &mut Cx, kind: &str, parent: Option<Id>, at: Option<(i32, i32)>) {
    let parent = parent.or_else(|| {
        // selected container, else its parent, else screen
        let sel = cx.s.selection.first().copied()?;
        let w = cx.s.project.find(sel)?;
        if registry::can_contain(&w.kind, kind) {
            Some(sel)
        } else {
            cx.s.project.parent_of(sel)
        }
    });
    let Some(parent) = parent.or(cx.s.current_screen) else {
        cx.toast_err("Add a screen first");
        return;
    };
    cx.s.label_next_edit(&format!("Add {kind}"));
    let preset = registry::preset(kind);
    let id = if cx.s.project.component(kind).is_some() {
        ops::instantiate_component(&mut cx.s.project, parent, kind, None)
    } else {
        ops::add_widget(&mut cx.s.project, parent, registry::base_kind(kind), None)
    };
    if let (Ok(wid), Some(pr)) = (&id, preset) {
        if let Err(err) = ops::apply_preset(&mut cx.s.project, *wid, pr.id) {
            cx.toast_err(err);
        }
    }
    match id {
        Ok(id) => {
            let layout = cx.s.project.find(parent).map(|p| p.layout.kind.clone()).unwrap_or_default();
            let parent_px = cx.s.project.find(parent).map(|p| {
                let d = &cx.s.project.display;
                (if let Dim::Px(v) = p.w { v } else { d.width as i32 }, if let Dim::Px(v) = p.h { v } else { d.height as i32 })
            }).unwrap_or((cx.s.project.display.width as i32, cx.s.project.display.height as i32));
            if let Some(w) = cx.s.project.find_mut(id) {
                if layout == "none" {
                    if let Some((x, y)) = at {
                        let (mut nw, mut nh) = registry::nominal_size(registry::base_kind(kind));
                        if registry::base_kind(kind) == "keyboard" {
                            // LVGL sizes a keyboard 100% x 50% of its parent
                            let (pw, ph) = parent_px;
                            nw = pw;
                            nh = ph / 2;
                        }
                        let wpx = if let Dim::Px(v) = w.w { v } else { nw };
                        let hpx = if let Dim::Px(v) = w.h { v } else { nh };
                        // dropped by position: top-left coordinates (keyboards / message boxes default to bottom / centre)
                        w.align = "top_left".into();
                        let snap = cx.set.snap.max(1) as i32;
                        w.x = ((x - wpx / 2) / snap) * snap;
                        w.y = ((y - hpx / 2) / snap) * snap;
                    } else if let Some(p) = cx.s.project.find(parent) {
                        let _ = p;
                    }
                }
            }
            // text widgets that need a label child look better with one
            if registry::base_kind(kind) == "button" {
                if let Ok(l) = ops::add_widget(&mut cx.s.project, id, "label", None) {
                    if let Some(lw) = cx.s.project.find_mut(l) {
                        lw.props.insert("text".into(), json!("Button"));
                        lw.align = "center".into();
                    }
                }
            }
            cx.s.selection = vec![id];
            cx.ui.pending_scroll_to = Some(id);
        }
        Err(e) => cx.toast_err(e),
    }
}

pub fn add_screen(cx: &mut Cx) {
    cx.s.label_next_edit("Add screen");
    match ops::add_screen(&mut cx.s.project, Some("screen")) {
        Ok(id) => {
            cx.s.selection = vec![id];
            cx.s.current_screen = Some(id);
        }
        Err(e) => cx.toast_err(e),
    }
}

/// Show the shared layer (navigation and status bars drawn on every screen), adding it first when there is none.
pub fn shared_layer(cx: &mut Cx) {
    let id = match cx.s.project.shared_layer() {
        Some(s) => s.id,
        None => {
            cx.s.label_next_edit("Add shared layer");
            match ops::add_shared_layer(&mut cx.s.project) {
                Ok(id) => {
                    cx.toast("Added the shared layer: what you put here shows on every screen");
                    id
                }
                Err(e) => return cx.toast_err(e),
            }
        }
    };
    cx.s.selection = vec![id];
    cx.s.current_screen = Some(id);
}

/// A project keeps at least one screen that can be loaded; the shared layer can always go.
pub fn can_delete_screen(p: &lvs_core::Project, id: lvs_core::Id) -> bool {
    p.shared_layer().is_some_and(|s| s.id == id) || p.pages().count() > 1
}

pub fn nudge(cx: &mut Cx, dx: i32, dy: i32) {
    cx.s.label_next_edit("Nudge");
    for id in selected_roots(cx) {
        let layout = cx.s.project.parent_of(id).and_then(|p| cx.s.project.find(p)).map(|p| p.layout.kind.clone()).unwrap_or_default();
        if layout != "none" {
            continue;
        }
        if let Some(w) = cx.s.project.find_mut(id) {
            if w.kind != "screen" && !w.locked {
                w.x += dx;
                w.y += dy;
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum AlignOp {
    Left,
    CenterH,
    Right,
    Top,
    CenterV,
    Bottom,
    DistributeH,
    DistributeV,
}

/// Align / distribute the selected widgets using the rectangles reported by LVGL.
pub fn align_selection(cx: &mut Cx, op: AlignOp) {
    let Some(frame) = cx.pv.frame.clone() else { return };
    let ids = selected_roots(cx);
    // all widgets must share one non-layouted parent
    let parent = cx.s.project.parent_of(ids.first().copied().unwrap_or(0));
    if ids.len() < 2 || ids.iter().any(|i| cx.s.project.parent_of(*i) != parent) {
        cx.toast_err("Select widgets that share the same parent");
        return;
    }
    if parent.and_then(|p| cx.s.project.find(p)).map(|p| p.layout.kind != "none").unwrap_or(false) {
        cx.toast_err("The parent's layout controls the positions");
        return;
    }
    let mut items: Vec<(Id, lvs_sim::Rect)> = ids.iter().filter_map(|i| frame.rect_of(*i).map(|r| (*i, r.rect))).collect();
    if items.len() < 2 {
        return;
    }
    cx.s.label_next_edit("Align");
    let min_x = items.iter().map(|(_, r)| r.x).min().unwrap();
    let max_r = items.iter().map(|(_, r)| r.x + r.w).max().unwrap();
    let min_y = items.iter().map(|(_, r)| r.y).min().unwrap();
    let max_b = items.iter().map(|(_, r)| r.y + r.h).max().unwrap();
    let mut shifts: Vec<(Id, i32, i32)> = vec![];
    match op {
        AlignOp::Left => items.iter().for_each(|(i, r)| shifts.push((*i, min_x - r.x, 0))),
        AlignOp::Right => items.iter().for_each(|(i, r)| shifts.push((*i, max_r - (r.x + r.w), 0))),
        AlignOp::CenterH => items.iter().for_each(|(i, r)| shifts.push((*i, (min_x + max_r) / 2 - (r.x + r.w / 2), 0))),
        AlignOp::Top => items.iter().for_each(|(i, r)| shifts.push((*i, 0, min_y - r.y))),
        AlignOp::Bottom => items.iter().for_each(|(i, r)| shifts.push((*i, 0, max_b - (r.y + r.h)))),
        AlignOp::CenterV => items.iter().for_each(|(i, r)| shifts.push((*i, 0, (min_y + max_b) / 2 - (r.y + r.h / 2)))),
        AlignOp::DistributeH => {
            items.sort_by_key(|(_, r)| r.x);
            let total: i32 = items.iter().map(|(_, r)| r.w).sum();
            let gap = ((max_r - min_x) - total) as f32 / (items.len() - 1) as f32;
            let mut x = min_x as f32;
            for (i, r) in &items {
                shifts.push((*i, x.round() as i32 - r.x, 0));
                x += r.w as f32 + gap;
            }
        }
        AlignOp::DistributeV => {
            items.sort_by_key(|(_, r)| r.y);
            let total: i32 = items.iter().map(|(_, r)| r.h).sum();
            let gap = ((max_b - min_y) - total) as f32 / (items.len() - 1) as f32;
            let mut y = min_y as f32;
            for (i, r) in &items {
                shifts.push((*i, 0, y.round() as i32 - r.y));
                y += r.h as f32 + gap;
            }
        }
    }
    for (id, dx, dy) in shifts {
        if let Some(w) = cx.s.project.find_mut(id) {
            w.x += dx;
            w.y += dy;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lvs_core::templates;

    #[test]
    fn moving_several_widgets_to_an_end_keeps_their_order() {
        let mut p = templates::blank("t", 320, 240);
        let s = p.screens[0].id;
        let ids: Vec<Id> = (0..4).map(|_| ops::add_widget(&mut p, s, "label", None).unwrap()).collect();
        for (front, expected) in [(false, [ids[1], ids[3], ids[0], ids[2]]), (true, [ids[0], ids[2], ids[1], ids[3]])] {
            let mut p = p.clone();
            // picked in the "wrong" order on purpose
            for id in z_order(&p, vec![ids[3], ids[1]], front) {
                ops::reorder(&mut p, id, if front { 10_000 } else { -10_000 }).unwrap();
            }
            assert_eq!(p.screens[0].children.iter().map(|c| c.id).collect::<Vec<_>>(), expected, "front: {front}");
        }
    }

    #[test]
    fn pasting_over_the_copied_widget_puts_the_copy_beside_it() {
        let mut p = templates::blank("t", 320, 240);
        let s = p.screens[0].id;
        let button = ops::add_widget(&mut p, s, "button", None).unwrap();
        let other = ops::add_widget(&mut p, s, "button", None).unwrap();
        let items = vec![p.find(button).unwrap().clone()];
        assert_eq!(paste_target(&p, Some(button), Some(s), &items), Some(s));
        assert_eq!(paste_target(&p, Some(other), Some(s), &items), Some(other));
        assert_eq!(paste_target(&p, None, Some(s), &items), Some(s));
    }

    #[test]
    fn free_names_skip_the_ones_in_use() {
        assert_eq!(free_name("style", |n| matches!(n, "style1" | "style3")), "style2");
    }

    #[test]
    fn only_copied_widgets_are_pasted() {
        let mut p = templates::blank("t", 320, 240);
        let s = p.screens[0].id;
        ops::add_widget(&mut p, s, "label", None).unwrap();
        let widgets = serde_json::to_string(&p.screens[0].children).unwrap();
        assert!(parse_clipboard(&widgets).is_some());
        assert!(parse_clipboard(&serde_json::to_string(&p.screens).unwrap()).is_none());
        assert!(parse_clipboard("hello").is_none());
        assert!(parse_clipboard("[]").is_none());
    }
}
