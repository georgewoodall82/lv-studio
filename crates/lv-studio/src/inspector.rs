//! The right-hand property inspector.

use std::collections::BTreeMap;

use eframe::egui::{self, Align, Align2, FontFamily, FontId, Layout, Sense, Stroke, Ui, Vec2};
use serde_json::{json, Value};

use lvs_core::model::*;
use lvs_core::registry::{self, PropKind};
use lvs_core::ops;

use crate::edit;
use crate::fields::{self, Refs};
use crate::icons;
use crate::outline::kind_icon;
use crate::state::*;
use crate::theme::{self, pal};

pub fn show(ui: &mut Ui, cx: &mut Cx) {
    let refs = Refs::from_project(&cx.s.project);
    if let Some(name) = cx.ui.inspect_style.clone() {
        if cx.s.project.style(&name).is_some() {
            shared_style_editor(ui, cx, &name, &refs);
            return;
        }
        cx.ui.inspect_style = None;
    }
    let Some(id) = cx.s.selection.first().copied().filter(|id| cx.s.project.find(*id).is_some()) else {
        empty_state(ui, cx);
        return;
    };
    let Some(w) = cx.s.project.find(id).cloned() else { return };
    let p = pal(ui);

    // ---- header -----------------------------------------------------------------------------
    let multi = cx.s.selection.len() > 1;
    egui::Frame::NONE.fill(p.bg_panel).inner_margin(egui::Margin { left: 10, right: 10, top: 8, bottom: 6 }).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(theme::icon_text(if w.component.is_some() { icons::COMPONENT } else { kind_icon(&w.kind) }, 17.0).color(p.accent));
            if multi {
                ui.label(theme::title(format!("{} widgets selected", cx.s.selection.len())));
            } else {
                let res = fields::rename_edit(
                    ui,
                    ("inspector-widget-name", id),
                    &w.name,
                    |name| {
                        ops::rename_widget(&mut cx.s.project, id, name)?;
                        let now = cx.s.project.find(id).map(|w| w.name.clone()).ok_or("the widget disappeared")?;
                        cx.s.label_next_edit("Rename");
                        Ok(now)
                    },
                    |ui, draft, edit_id| {
                        ui.add(
                            egui::TextEdit::singleline(draft)
                                .id(edit_id)
                                .font(egui::FontId::new(theme::FS_TITLE, FontFamily::Name(theme::SEMIBOLD.into())))
                                .desired_width(ui.available_width() - 4.0)
                                .frame(egui::Frame::NONE),
                        )
                    },
                );
                if let Some(Err(e)) = res {
                    cx.toast_err(e);
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            let def = registry::widget_def(&w.kind);
            let kind_label = def.map(|d| d.label).unwrap_or("?");
            if multi {
                ui.label(theme::caption(ui, format!("Properties below edit {}", w.name)));
            } else {
                let parent = cx.s.project.parent_of(id).and_then(|p| cx.s.project.find(p)).map(|p| p.name.clone());
                let text = match parent {
                    Some(parent) => format!("{kind_label} · {parent}"),
                    None => kind_label.to_string(),
                };
                ui.label(theme::caption(ui, text));
            }
        });
    });

    if multi {
        ui.horizontal(|ui| {
            ui.add_space(theme::S4);
            ui.label(theme::caption(ui, "Align"));
            ui.spacing_mut().item_spacing.x = 1.0;
            for (op, glyph, tip) in [
                (edit::AlignOp::Left, icons::ALIGN_START_HORIZONTAL, "Align left edges"),
                (edit::AlignOp::CenterH, icons::ALIGN_CENTER_HORIZONTAL, "Center horizontally"),
                (edit::AlignOp::Right, icons::ALIGN_END_HORIZONTAL, "Align right edges"),
                (edit::AlignOp::Top, icons::ALIGN_START_VERTICAL, "Align tops"),
                (edit::AlignOp::CenterV, icons::ALIGN_CENTER_VERTICAL, "Center vertically"),
                (edit::AlignOp::Bottom, icons::ALIGN_END_VERTICAL, "Align bottoms"),
                (edit::AlignOp::DistributeH, icons::ALIGN_HORIZONTAL_DISTRIBUTE, "Distribute horizontally"),
                (edit::AlignOp::DistributeV, icons::ALIGN_VERTICAL_DISTRIBUTE, "Distribute vertically"),
            ] {
                if theme::icon_button(ui, glyph, tip, false).clicked() {
                    edit::align_selection(cx, op);
                }
            }
        });
    }

    // ---- tabs -------------------------------------------------------------------------------
    let tabs: [(RightTab, &str, Option<&str>); 3] = [
        (RightTab::Design, "Properties", None),
        (RightTab::Style, "Appearance", None),
        (RightTab::Events, "Interactions", None),
    ];
    theme::tabs(ui, "inspector-tabs", &tabs, &mut cx.ui.right_tab);

    egui::ScrollArea::vertical().auto_shrink([false, false]).id_salt(("inspector", cx.ui.right_tab as u8)).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        let intro = match cx.ui.right_tab {
            RightTab::Design => "Position, size and this widget's own properties.",
            RightTab::Style => "Colors, borders, spacing and text styling. Hover a property to see what it does.",
            RightTab::Events => "What happens when the widget is clicked, changed or scrolled.",
        };
        egui::Frame::NONE.inner_margin(egui::Margin { left: 10, right: 10, top: 8, bottom: 4 }).show(ui, |ui| {
            ui.add(egui::Label::new(theme::caption(ui, intro)).wrap());
        });
        match cx.ui.right_tab {
            RightTab::Design => design_tab(ui, cx, id, &refs),
            RightTab::Style => style_tab(ui, cx, id, &refs),
            RightTab::Events => events_tab(ui, cx, id, &refs),
        }
        ui.add_space(40.0);
    });
}

fn empty_state(ui: &mut Ui, cx: &mut Cx) {
    ui.add_space(60.0);
    theme::empty_state(ui, icons::MOUSE_POINTER, "Nothing selected", "Click a widget on the canvas or in the hierarchy", |ui| {
        if let Some(cs) = cx.s.current_screen {
            if theme::button(ui, "Select screen", None, theme::Kind::Secondary).clicked() {
                cx.s.select(cs);
            }
        }
    });
}

// ---------------------------------------------------------------------------------------------
// Design tab
// ---------------------------------------------------------------------------------------------

fn dim_edit(ui: &mut Ui, id: impl std::hash::Hash + Copy, d: &mut Dim, content_label: &str) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let mode = match d {
            Dim::Px(_) => 0,
            Dim::Pct(_) => 1,
            Dim::Content => 2,
        };
        let mut new_mode = mode;
        // `ComboBox::width` is only a minimum: the button grows to fit its text and the arrow, so give
        // it room for the longest label ("content") or the row overflows the panel.
        let combo_w = 84.0;
        let num_w = (ui.available_width() - combo_w - ui.spacing().item_spacing.x).max(30.0);
        match d {
            Dim::Px(v) => {
                if ui.add_sized([num_w, 22.0], egui::DragValue::new(v).range(0..=8192)).changed() {
                    changed = true;
                }
            }
            Dim::Pct(v) => {
                if ui.add_sized([num_w, 22.0], egui::DragValue::new(v).range(0..=1000).suffix("%")).changed() {
                    changed = true;
                }
            }
            Dim::Content => {
                ui.add_sized([num_w, 22.0], egui::Label::new(theme::caption(ui, content_label)));
            }
        }
        egui::ComboBox::from_id_salt(fields::sid(&id)).width(combo_w).truncate().selected_text(["px", "%", content_label][mode]).show_ui(ui, |ui| {
            ui.selectable_value(&mut new_mode, 0, "px");
            ui.selectable_value(&mut new_mode, 1, "%");
            ui.selectable_value(&mut new_mode, 2, content_label);
        });
        if new_mode != mode {
            *d = match new_mode {
                0 => Dim::Px(100),
                1 => Dim::Pct(100),
                _ => Dim::Content,
            };
            changed = true;
        }
    });
    changed
}

fn align_picker(ui: &mut Ui, align: &mut String) -> bool {
    let p = pal(ui);
    let mut changed = false;
    let cells = [["top_left", "top_mid", "top_right"], ["left_mid", "center", "right_mid"], ["bottom_left", "bottom_mid", "bottom_right"]];
    let size = 15.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(size * 3.0 + 8.0, size * 3.0 + 8.0), Sense::hover());
    ui.painter().rect(rect, 3.0, p.bg_input, Stroke::new(1.0, p.border), egui::StrokeKind::Inside);
    for (r, row) in cells.iter().enumerate() {
        for (c, name) in row.iter().enumerate() {
            let cell = egui::Rect::from_min_size(rect.min + Vec2::new(4.0 + c as f32 * size, 4.0 + r as f32 * size), Vec2::splat(size));
            let resp = ui.interact(cell, ui.id().with(("align", r, c)), Sense::click());
            let on = align == name;
            let ctr = cell.center();
            if on {
                ui.painter().rect_filled(cell.shrink(2.5), 2.0, p.accent);
            } else {
                ui.painter().circle_filled(ctr, if resp.hovered() { 3.0 } else { 1.8 }, if resp.hovered() { p.text } else { p.text_faint });
            }
            if resp.clicked() {
                *align = name.to_string();
                changed = true;
            }
            resp.on_hover_text(format!(
                "{}\nClick: snap to this anchor · Shift-click: keep position",
                registry::enum_def("align").map(|e| e.label(name)).unwrap_or("")
            ));
        }
    }
    changed
}

// ---------------------------------------------------------------------------------------------
// Essentials / quick style (shared by Appearance and Properties)
// ---------------------------------------------------------------------------------------------

const ESS_ROW_H: f32 = 32.0;

/// Human spelling of a style selector for the UI (`main:pressed` -> `Main · Pressed`).
fn friendly_selector(sel: &str) -> String {
    let (part, states) = ops::parse_selector(sel);
    let part_label = registry::PARTS.iter().find(|(k, _)| *k == part).map(|(_, l)| *l).unwrap_or(part.as_str());
    if states.is_empty() {
        return part_label.to_string();
    }
    let def = registry::enum_def("state");
    let names: Vec<&str> = states
        .iter()
        .map(|s| def.and_then(|d| d.items.iter().find(|(v, _)| *v == s.as_str()).map(|(_, l)| *l)).unwrap_or(s.as_str()))
        .collect();
    format!("{part_label} · {}", names.join(" + "))
}

/// Values a widget inherits from shared styles for one selector (in reference order, last wins).
fn inherited_blocks(cx: &Cx, w: &Widget, selector: &str) -> Vec<(String, Props)> {
    w.style_refs
        .iter()
        .flat_map(|r| {
            cx.s.project
                .style(&r.style)
                .map(|sd| {
                    sd.resolved_blocks(&r.selector)
                        .into_iter()
                        .filter(|b| b.selector == selector)
                        .map(|b| (r.style.clone(), b.props.clone()))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        })
        .collect()
}

fn style_i64(v: &Value) -> Option<i64> {
    v.as_i64().or_else(|| v.as_f64().map(|f| f.round() as i64))
}

/// Label column used by the Essentials rows: the field label plus a grey/italic placeholder
/// ("Default" or "Inherited") when the value is not set locally.
fn essentials_label_col(ui: &mut Ui, label: &str, status: Option<(&str, String)>, p: theme::Palette) {
    ui.allocate_ui_with_layout(Vec2::new(fields::LABEL_W, ESS_ROW_H), Layout::top_down(Align::Min), |ui| {
        ui.set_min_size(Vec2::new(fields::LABEL_W, ESS_ROW_H));
        ui.spacing_mut().item_spacing.y = 0.0;
        let r = ui.add(egui::Label::new(theme::body_small(label)).truncate());
        let _ = r.on_hover_text(label);
        if let Some((text, tip)) = status {
            let r = ui.add(
                egui::Label::new(egui::RichText::new(text).color(p.text_faint).italics().size(theme::FS_CAPTION)).truncate(),
            );
            let _ = r.on_hover_text(tip);
        }
    });
}

fn essentials_color_row(ui: &mut Ui, id: Id, surface: &'static str, label: &str, key: &str, props: &mut Props, inherited: &[(String, Props)]) {
    let p = pal(ui);
    let local = props.get(key).and_then(|v| v.as_str()).map(str::to_string);
    let set = props.contains_key(key);
    let inh = inherited.iter().rev().find_map(|(n, sp)| sp.get(key).map(|v| (n.clone(), v.clone())));
    let default_hex = registry::style_prop(key)
        .map(|d| d.default_value())
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_else(|| "#000000".into());
    let mut hex = local
        .or_else(|| inh.as_ref().and_then(|(_, v)| v.as_str().map(str::to_string)))
        .unwrap_or(default_hex);
    let status = if set {
        None
    } else if let Some((sname, _)) = &inh {
        Some(("Inherited", format!("Inherited from shared style “{sname}” — edit to override")))
    } else {
        Some(("Default", "Not set on this widget — edit to set it".to_string()))
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = theme::S2;
        essentials_label_col(ui, label, status, p);
        let editor_w = (ui.available_width() - theme::TINY_ICON_HIT - theme::S2).max(56.0);
        let changed = ui
            .allocate_ui_with_layout(Vec2::new(editor_w, ESS_ROW_H), Layout::left_to_right(Align::Center), |ui| {
                fields::color_edit(ui, (surface, id, key), &mut hex)
            })
            .inner;
        if changed {
            props.insert(key.to_string(), json!(hex.clone()));
        }
        if set {
            let tip = match &inh {
                Some((sname, _)) => format!("Reset to the value from shared style “{sname}”"),
                None => "Reset to default".to_string(),
            };
            if theme::tiny_icon(ui, icons::X, &tip, p.text_faint).clicked() {
                props.remove(key);
            }
        } else {
            ui.add_space(theme::TINY_ICON_HIT);
        }
    });
}

fn essentials_int_row(ui: &mut Ui, label: &str, keys: &[&str], min: i64, max: i64, props: &mut Props, inherited: &[(String, Props)]) {
    let p = pal(ui);
    let set = keys.iter().any(|k| props.contains_key(*k));
    let local = keys.iter().find_map(|k| props.get(*k).and_then(style_i64));
    let inh = inherited
        .iter()
        .rev()
        .find_map(|(n, sp)| keys.iter().find_map(|k| sp.get(*k).and_then(style_i64).map(|v| (n.clone(), v))));
    let default_val = registry::style_prop(keys[0]).map(|d| d.default_value()).and_then(|v| style_i64(&v)).unwrap_or(0);
    let mut n = local.or_else(|| inh.as_ref().map(|(_, v)| *v)).unwrap_or(default_val);
    let status = if set {
        None
    } else if let Some((sname, _)) = &inh {
        Some(("Inherited", format!("Inherited from shared style “{sname}” — edit to override")))
    } else {
        Some(("Default", "Not set on this widget — edit to set it".to_string()))
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = theme::S2;
        essentials_label_col(ui, label, status, p);
        let editor_w = (ui.available_width() - theme::TINY_ICON_HIT - theme::S2).max(56.0);
        let changed = ui
            .allocate_ui_with_layout(Vec2::new(editor_w, ESS_ROW_H), Layout::left_to_right(Align::Center), |ui| {
                if !set {
                    ui.visuals_mut().widgets.inactive.fg_stroke.color = p.text_faint;
                }
                let w = (ui.available_width() - 4.0).max(40.0);
                ui.add_sized([w, theme::H_SM], egui::DragValue::new(&mut n).range(min..=max)).changed()
            })
            .inner;
        if changed {
            for k in keys {
                props.insert((*k).to_string(), json!(n));
            }
        }
        if set {
            let tip = match &inh {
                Some((sname, _)) => format!("Reset to the value from shared style “{sname}”"),
                None => "Reset to default".to_string(),
            };
            if theme::tiny_icon(ui, icons::X, &tip, p.text_faint).clicked() {
                for k in keys {
                    props.remove(*k);
                }
            }
        } else {
            ui.add_space(theme::TINY_ICON_HIT);
        }
    });
}

/// The "Essentials" card: always-visible background, text, radius and padding editors writing to
/// this widget's local `main` style block.
fn essentials_card(ui: &mut Ui, id: Id, surface: &'static str, w: &mut Widget, inherited: &[(String, Props)]) {
    let p = pal(ui);
    egui::Frame::new()
        .fill(p.bg_raised)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(theme::R_MD)
        .inner_margin(egui::Margin::same(theme::S4 as i8))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.vertical(|ui| {
                ui.label(theme::heading("Essentials"));
                ui.add_space(2.0);
                let mut props = w.styles.get("main").cloned().unwrap_or_default();
                let before = props.clone();
                essentials_color_row(ui, id, surface, "Background color", "bg_color", &mut props, inherited);
                essentials_color_row(ui, id, surface, "Text color", "text_color", &mut props, inherited);
                essentials_int_row(ui, "Corner radius", &["radius"], 0, 32767, &mut props, inherited);
                essentials_int_row(ui, "Padding", &["pad_left", "pad_right", "pad_top", "pad_bottom"], -2000, 2000, &mut props, inherited);
                if props != before {
                    if props.is_empty() {
                        w.styles.remove("main");
                    } else {
                        w.styles.insert("main".into(), props);
                    }
                }
            });
        });
}

fn design_tab(ui: &mut Ui, cx: &mut Cx, id: Id, refs: &Refs) {
    let Some(mut w) = cx.s.project.find(id).cloned() else { return };
    let orig = w.clone();
    let inherited_main = inherited_blocks(cx, &w, "main");
    let def = registry::widget_def(&w.kind);
    let parent_layout = cx.s.project.parent_of(id).and_then(|p| cx.s.project.find(p)).map(|p| p.layout.clone());
    let parent_managed = parent_layout.as_ref().map(|l| l.kind != "none").unwrap_or(false);
    let is_screen = w.kind == "screen";
    let mut anchor_clicked = false;
    let editable_here = cx.s.project.screens.iter().any(|s| s.find(id).is_some());

    if let Some(comp) = &w.component {
        let p = pal(ui);
        egui::Frame::NONE.fill(theme::Palette::tint(p.guide, 0.12)).stroke(Stroke::new(1.0, theme::Palette::tint(p.guide, 0.5))).corner_radius(theme::R_MD).inner_margin(egui::Margin::same(theme::S4 as i8)).show(ui, |ui| {
            ui.label(RichText_(format!("{}  Instance of component “{}”", icons::COMPONENT, comp)).color(p.guide));
            ui.add(egui::Label::new(theme::caption(ui, "Edit the component definition to change every instance.")).wrap());
            if ui.button("Detach from component").clicked() {
                cx.s.label_next_edit("Detach component");
                if let Err(e) = ops::detach_component(&mut cx.s.project, id) {
                    cx.toast_err(e);
                }
            }
        });
        ui.add_space(theme::S2);
    }

    // ---- geometry ---------------------------------------------------------------------------
    if !is_screen {
        if theme::section_header(ui, "sec-geom", "Position & size", true, |_| {}) {
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.add_space(theme::S4);
                ui.vertical(|ui| {
                    if parent_managed {
                        let kind = parent_layout.as_ref().map(|l| l.kind.clone()).unwrap_or_default();
                        ui.add(egui::Label::new(theme::caption(ui, format!("Position is controlled by the parent's {kind} layout"))).wrap());
                    } else {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(theme::caption(ui, "Align"));
                                anchor_clicked = align_picker(ui, &mut w.align);
                            });
                            ui.add_space(theme::S3);
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = theme::S1 + 1.0;
                                ui.label(theme::caption(ui, "Offset"));
                                ui.horizontal(|ui| {
                                    ui.label(theme::caption(ui, "X"));
                                    ui.add_sized([ui.available_width() - 14.0, theme::H_MD], egui::DragValue::new(&mut w.x).range(-8192..=8192));
                                });
                                ui.horizontal(|ui| {
                                    ui.label(theme::caption(ui, "Y"));
                                    ui.add_sized([ui.available_width() - 14.0, theme::H_MD], egui::DragValue::new(&mut w.y).range(-8192..=8192));
                                });
                            });
                        });
                        fields::row(ui, "Align (all)", |ui| {
                            fields::enum_combo(ui, ("align-all", id), "align", &mut w.align);
                        });
                    }
                    let content_label = if matches!(w.kind.as_str(), "container" | "button") { "content" } else { "auto" };
                    fields::row(ui, "Width", |ui| dim_edit(ui, ("w", id), &mut w.w, content_label));
                    fields::row(ui, "Height", |ui| dim_edit(ui, ("h", id), &mut w.h, content_label));
                });
            });
            ui.add_space(4.0);
        }
    } else {
        // screens only offer layout + their own properties
    }

    // ---- widget properties -------------------------------------------------------------------
    if let (Some(def), true) = (def, w.component.is_none()) {
        if !def.props.is_empty() {
            let title = def.label.to_string();
            if theme::section_header(ui, &format!("sec-props-{}", def.kind), &title, true, |_| {}) {
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    ui.add_space(theme::S4);
                    ui.vertical(|ui| {
                        for pd in &def.props {
                            if !registry::prop_visible(&w.kind, pd.key, &w.props) {
                                continue;
                            }
                            let mut val = w.props.get(pd.key).cloned().unwrap_or_else(|| pd.default_value());
                            if matches!(pd.kind, PropKind::Json) {
                                let kind_s = w.kind.clone();
                                json_prop_editor(ui, &kind_s, pd, &mut val, &mut w, refs);
                                continue;
                            }
                            // widgets referenced by name: hide the widget itself
                            let changed = fields::row_hint(ui, pd.label, |ui| fields::edit_kind(ui, (id, pd.key), &pd.kind, &mut val, refs), pd.help);
                            if changed {
                                w.props.insert(pd.key.to_string(), val);
                            }
                        }
                    });
                });
                ui.add_space(4.0);
            }
        }
    }

    // ---- containers with fixed child kinds (list, tab view, tile view) ----------------------------
    if let Some(kinds) = def.and_then(|d| d.child_kinds) {
        if theme::section_header(ui, "sec-children", "Contents", true, |_| {}) {
            ui.horizontal_wrapped(|ui| {
                ui.add_space(theme::S4);
                for k in kinds {
                    let label = registry::widget_def(k).map(|d| d.label).unwrap_or(k);
                    if ui.button(format!("{}  Add {}", icons::PLUS, label.to_lowercase())).clicked() {
                        cx.acts.push(Action::AddFromPalette { kind: k.to_string(), parent: Some(id), at: None });
                    }
                }
            });
            ui.add_space(4.0);
        }
    }

    // ---- layout of children ---------------------------------------------------------------------
    if def.map(|d| d.container).unwrap_or(false) && w.component.is_none() && editable_here {
        if theme::section_header(ui, "sec-layout", "Layout", true, |_| {}) {
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.add_space(theme::S4);
                ui.vertical(|ui| {
                    layout_editor(ui, cx, id, &mut w);
                    if w.kind == "container" {
                        ui.add_space(4.0);
                        if ui
                            .small_button(format!("{}  Make transparent", icons::SQUARE_DASHED))
                            .on_hover_text("Turn this container into an invisible layout box: no background, border, padding, radius or scrolling")
                            .clicked()
                        {
                            cx.acts.push(Action::MakeTransparent(id));
                        }
                    }
                });
            });
            ui.add_space(4.0);
        }
    }
    if let Some(pl) = &parent_layout {
        if pl.kind == "flex" || pl.kind == "grid" {
            if theme::section_header(ui, "sec-cell", if pl.kind == "flex" { "Flex item" } else { "Grid cell" }, true, |_| {}) {
                ui.horizontal(|ui| {
                    ui.add_space(theme::S4);
                    ui.vertical(|ui| {
                        if pl.kind == "flex" {
                            fields::row_hint(
                                ui,
                                "Grow",
                                |ui| {
                                    let mut g = w.cell.grow as i64;
                                    if fields::int_edit(ui, &mut g, 0, 255) {
                                        w.cell.grow = g as u8;
                                    }
                                },
                                "0 = natural size, 1+ = share free space",
                            );
                        } else {
                            let c = &mut w.cell;
                            let (mut col, mut row_, mut cs, mut rs) = (c.col as i64, c.row as i64, c.col_span as i64, c.row_span as i64);
                            fields::row(ui, "Column", |ui| {
                                if fields::int_edit(ui, &mut col, 0, 50) {
                                    c.col = col as i32;
                                }
                            });
                            fields::row(ui, "Row", |ui| {
                                if fields::int_edit(ui, &mut row_, 0, 50) {
                                    c.row = row_ as i32;
                                }
                            });
                            fields::row(ui, "Column span", |ui| {
                                if fields::int_edit(ui, &mut cs, 1, 50) {
                                    c.col_span = cs as i32;
                                }
                            });
                            fields::row(ui, "Row span", |ui| {
                                if fields::int_edit(ui, &mut rs, 1, 50) {
                                    c.row_span = rs as i32;
                                }
                            });
                            fields::row(ui, "Align X", |ui| fields::enum_combo(ui, ("gx", id), "grid_align", &mut c.x_align));
                            fields::row(ui, "Align Y", |ui| fields::enum_combo(ui, ("gy", id), "grid_align", &mut c.y_align));
                        }
                    });
                });
                ui.add_space(4.0);
            }
        }
    }

    // ---- flags & states ----------------------------------------------------------------------
    if !is_screen || true {
        if theme::section_header(ui, "sec-flags", "Behavior", false, |_| {}) {
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.add_space(theme::S4);
                ui.vertical(|ui| {
                    ui.label(theme::caption(ui, "Initial state"));
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                        let states: Vec<&str> = def.map(|d| d.states.to_vec()).unwrap_or_default();
                        let states = if states.is_empty() { vec!["disabled"] } else { states };
                        for s in states {
                            let on = w.states.iter().any(|x| x == s);
                            if theme::chip(ui, s, on).clicked() {
                                if on {
                                    w.states.retain(|x| x != s);
                                } else {
                                    w.states.push(s.to_string());
                                }
                            }
                        }
                    });
                    ui.add_space(4.0);
                    ui.label(theme::caption(ui, "Flags"));
                    if let Some(fd) = registry::enum_def("flag") {
                        for (flag, label) in fd.items {
                            let default_on = flag_default(&w.kind, flag);
                            let cur = w.flags.get(*flag).copied().unwrap_or(default_on);
                            let mut on = cur;
                            ui.horizontal(|ui| {
                                if theme::toggle(ui, &mut on).changed() {
                                    if on == default_on {
                                        w.flags.remove(*flag);
                                    } else {
                                        w.flags.insert(flag.to_string(), on);
                                    }
                                }
                                let modified = w.flags.contains_key(*flag);
                                ui.label(if modified { theme::body_small_medium(*label) } else { theme::body_small(*label).color(pal(ui).text_dim) });
                                if modified {
                                    if theme::tiny_icon(ui, icons::X, "Modified from default — click to reset", pal(ui).text_faint).clicked() {
                                        w.flags.remove(*flag);
                                    }
                                }
                            });
                        }
                    }
                });
            });
            ui.add_space(4.0);
        }
    }

    // ---- quick style ------------------------------------------------------------------------
    if theme::section_header(ui, "sec-quick-style", "Quick style", true, |_| {}) {
        ui.add_space(2.0);
        egui::Frame::NONE.inner_margin(egui::Margin { left: 10, right: 10, top: 0, bottom: 4 }).show(ui, |ui| {
            essentials_card(ui, id, "quick-style", &mut w, &inherited_main);
        });
        ui.add_space(4.0);
    }

    // Changing the anchor: snap the widget to that anchor of its parent (offset 0,0).
    // Holding Shift keeps the widget where it is on screen and recomputes the offset instead.
    if !is_screen && !parent_managed && (w.align != orig.align || anchor_clicked) {
        let keep = ui.input(|i| i.modifiers.shift);
        let rects = cx.pv.frame.as_ref().and_then(|f| {
            let me = f.rect_of(id)?.rect;
            let par = cx.s.project.parent_of(id).and_then(|p| f.rect_of(p)).map(|r| r.rect)?;
            Some((me, par))
        });
        match (keep, rects) {
            (true, Some((me, par))) => {
                let (ax, ay) = crate::canvas::anchors(&w.align);
                w.x = ((me.x - par.x) as f32 - ax * (par.w - me.w) as f32).round() as i32;
                w.y = ((me.y - par.y) as f32 - ay * (par.h - me.h) as f32).round() as i32;
            }
            _ => {
                w.x = 0;
                w.y = 0;
            }
        }
    }

    if w != orig {
        if let Some(m) = cx.s.project.find_mut(id) {
            *m = w;
        }
    }
}

#[allow(non_snake_case)]
fn RichText_(s: String) -> egui::RichText {
    egui::RichText::new(s).size(theme::FS_BODY_SMALL)
}

pub fn flag_default(kind: &str, flag: &str) -> bool {
    let def = registry::widget_def(kind);
    if def.map(|d| d.flags_off.contains(&flag)).unwrap_or(false) {
        return false;
    }
    if def.map(|d| d.flags_on.contains(&flag)).unwrap_or(false) {
        return true;
    }
    registry::BASE_FLAGS_ON.contains(&flag)
}

fn layout_editor(ui: &mut Ui, cx: &mut Cx, id: Id, w: &mut Widget) {
    let l = &mut w.layout;
    const KINDS: [&str; 3] = ["none", "flex", "grid"];
    let mut idx = KINDS.iter().position(|k| *k == l.kind).unwrap_or(0);
    if theme::segmented(ui, ("layout-kind", id), &[(0usize, "None"), (1, "Flex"), (2, "Grid")], &mut idx) {
        let kind = KINDS[idx].to_string();
        if kind != l.kind {
            l.kind = kind.clone();
            if kind == "grid" && l.cols.is_empty() {
                l.cols = vec!["1fr".into(), "1fr".into()];
                l.rows = vec!["content".into(), "content".into()];
            }
        }
    }
    match l.kind.as_str() {
        "flex" => {
            fields::row(ui, "Direction", |ui| fields::enum_combo(ui, ("flow", id), "flex_flow", &mut l.flow));
            fields::row(ui, "Main axis", |ui| fields::enum_combo(ui, ("main", id), "flex_align", &mut l.main));
            fields::row(ui, "Cross axis", |ui| fields::enum_combo(ui, ("cross", id), "flex_cross", &mut l.cross));
            fields::row(ui, "Track cross", |ui| fields::enum_combo(ui, ("track", id), "flex_track", &mut l.track));
            gap_fields(ui, cx, id, w);
        }
        "grid" => {
            let join = |v: &Vec<String>| v.join(", ");
            let parse = |s: &str| -> Vec<String> { s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect() };
            let mut cols = join(&l.cols);
            let mut rows = join(&l.rows);
            fields::row(ui, "Columns", |ui| {
                if ui.add_sized([ui.available_width() - 4.0, 22.0], egui::TextEdit::singleline(&mut cols).hint_text("1fr, 100, content")).changed() {
                    l.cols = parse(&cols);
                }
            });
            fields::row(ui, "Rows", |ui| {
                if ui.add_sized([ui.available_width() - 4.0, 22.0], egui::TextEdit::singleline(&mut rows).hint_text("content, 1fr")).changed() {
                    l.rows = parse(&rows);
                }
            });
            fields::hint_text(ui, "Tracks: pixels (100), fractions (1fr, 2fr) or content");
            fields::row(ui, "Grid align X", |ui| fields::enum_combo(ui, ("gax", id), "grid_align", &mut l.grid_col_align));
            fields::row(ui, "Grid align Y", |ui| fields::enum_combo(ui, ("gay", id), "grid_align", &mut l.grid_row_align));
            gap_fields(ui, cx, id, w);
        }
        _ => {
            fields::hint_text(ui, "Children are placed by their own position");
        }
    }
}

fn gap_fields(ui: &mut Ui, _cx: &mut Cx, _id: Id, w: &mut Widget) {
    for (key, label) in [("pad_row", "Row gap"), ("pad_column", "Column gap")] {
        let cur = w.styles.get("main").and_then(|m| m.get(key)).and_then(|v| v.as_i64());
        let mut n = cur.unwrap_or(0);
        let changed = fields::row(ui, label, |ui| fields::int_edit(ui, &mut n, 0, 1000));
        if changed {
            w.styles.entry("main".into()).or_default().insert(key.to_string(), json!(n));
        }
    }
}

fn json_prop_editor(ui: &mut Ui, kind: &str, pd: &registry::PropDef, val: &mut Value, w: &mut Widget, refs: &Refs) {
    let id = w.id;
    let mut changed = false;
    match (kind, pd.key) {
        ("chart", "series") => {
            let mut series: Vec<Value> = val.as_array().cloned().unwrap_or_default();
            let mut remove = None;
            for (i, s) in series.iter_mut().enumerate() {
                let p = pal(ui);
                egui::Frame::NONE.fill(p.bg_raised).corner_radius(4).inner_margin(egui::Margin::same(6)).stroke(Stroke::new(1.0, p.border)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let mut col = s.get("color").and_then(|c| c.as_str()).unwrap_or("#2196F3").to_string();
                        ui.allocate_ui(Vec2::new(90.0, 22.0), |ui| {
                            if fields::color_edit(ui, (id, "ser", i), &mut col) {
                                s["color"] = json!(col);
                                changed = true;
                            }
                        });
                        ui.label(theme::muted(ui, format!("Series {}", i + 1)));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if theme::tiny_icon(ui, icons::X, "Remove series", p.text_faint).clicked() {
                                remove = Some(i);
                            }
                        });
                    });
                    let mut text = s.get("values").and_then(|v| v.as_array()).map(|a| a.iter().map(|x| x.as_i64().map(|n| n.to_string()).unwrap_or_default()).collect::<Vec<_>>().join(", ")).unwrap_or_default();
                    let r = ui.add_sized([ui.available_width(), 22.0], egui::TextEdit::singleline(&mut text).hint_text("10, 40, 25, …"));
                    if r.changed() {
                        let vals: Vec<Value> = text.split(',').filter_map(|x| x.trim().parse::<i64>().ok()).map(|n| json!(n)).collect();
                        s["values"] = json!(vals);
                        changed = true;
                    }
                });
            }
            if let Some(i) = remove {
                series.remove(i);
                changed = true;
            }
            if ui.button(format!("{}  Add series", icons::PLUS)).clicked() {
                series.push(json!({"name": format!("Series {}", series.len() + 1), "color": "#F44336", "values": [20, 30, 50, 40, 60, 55, 70, 65, 80, 75]}));
                changed = true;
            }
            if changed {
                *val = json!(series);
            }
        }
        ("table", "cells") => {
            let rows = w.props.get("rows").and_then(|v| v.as_i64()).unwrap_or(4).clamp(1, 30) as usize;
            let cols = w.props.get("cols").and_then(|v| v.as_i64()).unwrap_or(3).clamp(1, 10) as usize;
            let mut cells: Vec<Vec<String>> = val.as_array().map(|a| a.iter().map(|r| r.as_array().map(|r| r.iter().map(|c| c.as_str().unwrap_or("").to_string()).collect()).unwrap_or_default()).collect()).unwrap_or_default();
            cells.resize(rows, vec![]);
            egui::Grid::new(("table-cells", id)).spacing([3.0, 3.0]).show(ui, |ui| {
                for r in 0..rows {
                    cells[r].resize(cols, String::new());
                    for c in 0..cols {
                        let cw = ((ui.available_width() - 6.0 * cols as f32) / cols as f32).clamp(40.0, 120.0);
                        if ui.add_sized([cw, 22.0], egui::TextEdit::singleline(&mut cells[r][c])).changed() {
                            changed = true;
                        }
                    }
                    ui.end_row();
                }
            });
            if changed {
                *val = json!(cells);
            }
        }
        ("line", "points") => {
            let mut pts: Vec<(i64, i64)> = val.as_array().map(|a| a.iter().filter_map(|p| Some((p.get(0)?.as_i64()?, p.get(1)?.as_i64()?))).collect()).unwrap_or_default();
            let mut remove = None;
            for (i, (x, y)) in pts.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(theme::caption(ui, format!("{}", i + 1)));
                    let w = ((ui.available_width() - 50.0) / 2.0).max(24.0);
                    changed |= ui.add_sized([w, 22.0], egui::DragValue::new(x).prefix("x ")).changed();
                    changed |= ui.add_sized([w, 22.0], egui::DragValue::new(y).prefix("y ")).changed();
                    if theme::tiny_icon(ui, icons::X, "Remove point", pal(ui).text_faint).clicked() {
                        remove = Some(i);
                    }
                });
            }
            if let Some(i) = remove {
                if pts.len() > 2 {
                    pts.remove(i);
                    changed = true;
                }
            }
            if ui.button(format!("{}  Add point", icons::PLUS)).clicked() {
                let last = pts.last().copied().unwrap_or((0, 0));
                pts.push((last.0 + 30, last.1));
                changed = true;
            }
            if changed {
                *val = json!(pts.iter().map(|(x, y)| json!([x, y])).collect::<Vec<_>>());
            }
        }
        _ => {
            changed = fields::row(ui, pd.label, |ui| fields::edit_kind(ui, (id, pd.key), &pd.kind, val, refs));
        }
    }
    if changed {
        w.props.insert(pd.key.to_string(), val.clone());
    }
}

// ---------------------------------------------------------------------------------------------
// Style tab
// ---------------------------------------------------------------------------------------------

fn selector_counts(styles: &BTreeMap<String, Props>) -> BTreeMap<String, usize> {
    styles.iter().map(|(k, v)| (k.clone(), v.len())).collect()
}

fn part_prop_count(counts: &BTreeMap<String, usize>, part: &str) -> usize {
    counts.iter().filter(|(sel, _)| ops::parse_selector(sel).0 == part).map(|(_, n)| *n).sum()
}

fn style_selector_chips(
    ui: &mut Ui,
    parts: &[&str],
    part: &mut String,
    states: &mut Vec<String>,
    counts: &BTreeMap<String, usize>,
    state_label: &str,
) {
    ui.label(theme::caption(ui, "Part"));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        for p in parts {
            let label = registry::PARTS.iter().find(|(k, _)| k == p).map(|(_, l)| *l).unwrap_or(p);
            let n = part_prop_count(counts, p);
            if theme::chip_mark(ui, label, part == p, n).clicked() {
                *part = p.to_string();
            }
        }
    });
    ui.add_space(2.0);
    ui.add(egui::Label::new(theme::caption(ui, state_label)).wrap());
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        let default_sel = part.clone();
        let n = counts.get(&default_sel).copied().unwrap_or(0);
        if theme::chip_mark(ui, "default", states.is_empty(), n).clicked() {
            states.clear();
        }
        if let Some(def) = registry::enum_def("state") {
            for &(s, label) in def.items {
                if s == "default" {
                    continue;
                }
                let on = states.iter().any(|x| x == s);
                let sel = ops::make_selector(part, &[s.to_string()]);
                let n = counts.get(&sel).copied().unwrap_or(0);
                if theme::chip_mark(ui, label, on, n).clicked() {
                    if on {
                        states.retain(|x| x != s);
                    } else {
                        states.push(s.to_string());
                    }
                }
            }
        }
    });
}

/// Compact block rows: click selects a selector, the X requests its removal.
fn style_block_rows(ui: &mut Ui, blocks: &[(String, usize)], current: &str, empty_label: &str) -> (Option<String>, Option<String>) {
    if blocks.is_empty() {
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.add_space(theme::S4);
            ui.label(theme::caption(ui, empty_label));
        });
        return (None, None);
    }
    let p = pal(ui);
    let mut select = None;
    let mut remove = None;
    ui.vertical(|ui| {
        for (sel, count) in blocks {
            ui.horizontal(|ui| {
                ui.add_space(theme::S4);
                ui.spacing_mut().item_spacing.x = 4.0;
                let selected = sel == current;
                let label = format!("{}  ·  {} prop{}", friendly_selector(sel), count, if *count == 1 { "" } else { "s" });
                let text = if selected { theme::body_small_medium(label) } else { theme::body_small(label).color(p.text_dim) };
                if ui.add(egui::Label::new(text).sense(Sense::click())).on_hover_text(format!("Selector: {sel}")).clicked() {
                    select = Some(sel.clone());
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if theme::tiny_icon(ui, icons::X, "Remove this block", p.text_faint).clicked() {
                        remove = Some(sel.clone());
                    }
                });
            });
        }
    });
    (select, remove)
}

fn style_tab(ui: &mut Ui, cx: &mut Cx, id: Id, refs: &Refs) {
    let Some(mut w) = cx.s.project.find(id).cloned() else { return };
    let orig = w.clone();
    if cx.ui.style_widget != Some(id) {
        cx.ui.style_widget = Some(id);
        cx.ui.style_part = "main".into();
        cx.ui.style_states.clear();
    }
    let def = registry::widget_def(&w.kind);
    let parts: Vec<&str> = def.map(|d| d.parts.to_vec()).unwrap_or_else(|| vec!["main"]);
    if !parts.contains(&cx.ui.style_part.as_str()) {
        cx.ui.style_part = "main".into();
    }
    let p = pal(ui);
    let counts = selector_counts(&w.styles);
    // Shared styles referenced by this widget whose local blocks still shadow them.
    let override_warnings: Vec<(String, Vec<String>)> = w
        .style_refs
        .iter()
        .filter_map(|r| {
            let sd = cx.s.project.style(&r.style)?;
            let covered = ops::style_covered_selectors(sd, &r.selector).ok()?;
            let local: Vec<String> = w.styles.keys().filter(|sel| covered.contains(*sel)).cloned().collect();
            (!local.is_empty()).then_some((r.style.clone(), local))
        })
        .collect();
    let inherited_main = inherited_blocks(cx, &w, "main");

    // ---- essentials card ---------------------------------------------------------------------
    egui::Frame::NONE.inner_margin(egui::Margin { left: 10, right: 10, top: 4, bottom: 4 }).show(ui, |ui| {
        essentials_card(ui, id, "appearance", &mut w, &inherited_main);
    });

    let selector = ops::make_selector(&cx.ui.style_part, &cx.ui.style_states);

    // ---- shared-style override warnings ------------------------------------------------------
    let mut use_shared: Option<Vec<String>> = None;
    if !override_warnings.is_empty() {
        egui::Frame::NONE.inner_margin(egui::Margin { left: 10, right: 10, top: 0, bottom: 4 }).show(ui, |ui| {
            for (sname, local) in &override_warnings {
                ui.horizontal_wrapped(|ui| {
                    fields::warn_label(ui, &format!("Overrides shared style `{sname}`"));
                    if ui.small_button("Use shared style").on_hover_text(format!("Remove local {} so `{sname}` shows through", local.join(", "))).clicked() {
                        use_shared = Some(local.clone());
                    }
                });
            }
        });
    }
    if let Some(sels) = use_shared {
        ops::clear_style_overrides(&mut w, &sels);
    }

    // ---- local properties --------------------------------------------------------------------
    let mut props = w.styles.get(&selector).cloned().unwrap_or_default();
    let before = props.clone();
    ui.horizontal(|ui| {
        ui.add_space(theme::S4);
        let title = if selector == "main" {
            "Style properties".to_string()
        } else {
            format!("Style properties · {}", friendly_selector(&selector))
        };
        ui.label(theme::heading(title));
        if !props.is_empty() {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.small_button("Reset").on_hover_text("Remove all local properties for this part/state").clicked() {
                    props.clear();
                }
                ui.add_space(8.0);
            });
        }
    });
    if props.is_empty() {
        let hint = if selector == "main" {
            "No local overrides yet — use Essentials above or click a property below to add it.".to_string()
        } else {
            format!("No local overrides for {} yet — click a property below to add it.", friendly_selector(&selector))
        };
        fields::hint_text(ui, hint);
    }
    // shared styles applied to this very selector: their values are what the local ones override
    let inherited = inherited_blocks(cx, &w, &selector);
    style_props_editor(ui, (id, selector.clone()), &mut props, refs, &w.kind, Some(&cx.ui.style_part.clone()), &inherited);
    if props != before {
        if props.is_empty() {
            w.styles.remove(&selector);
        } else {
            w.styles.insert(selector.clone(), props);
        }
    }

    // Flush the local edits before shared-style actions read/update the project.
    if w != orig {
        if let Some(m) = cx.s.project.find_mut(id) {
            *m = w.clone();
        }
    }
    let mut baseline = w.clone();

    // ---- shared styles -----------------------------------------------------------------------
    let mut add_ref = false;
    let open = theme::section_header(ui, "sec-shared", "Shared styles", true, |ui| {
        if theme::icon_button(ui, icons::PLUS, "Create a shared style from this widget's local style", false).clicked() {
            add_ref = true;
        }
    });
    if add_ref {
        let name = format!("style{}", cx.s.project.styles.len() + 1);
        match ops::style_from_widget(&mut cx.s.project, id, &name) {
            Ok(name) => {
                if let Some(latest) = cx.s.project.find(id) {
                    w = latest.clone();
                }
                baseline = w.clone();
                cx.ui.toast_style(&name);
            }
            Err(e) => cx.toast_err(e),
        }
    }
    let mut apply_shared: Option<String> = None;
    if open {
        ui.horizontal(|ui| {
            ui.add_space(theme::S4);
            ui.vertical(|ui| {
                let mut remove = None;
                for (i, r) in w.style_refs.iter().enumerate() {
                    ui.horizontal(|ui| {
                        let exists = cx.s.project.style(&r.style).is_some();
                        let label = format!("{}  {}", icons::PALETTE, r.style);
                        if ui.add(egui::Label::new(if exists { theme::medium(label) } else { egui::RichText::new(label).color(p.danger) }).sense(Sense::click())).on_hover_text("Edit this shared style").clicked() {
                            cx.ui.inspect_style = Some(r.style.clone());
                        }
                        ui.label(theme::caption(ui, friendly_selector(&r.selector)));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if theme::tiny_icon(ui, icons::X, "Remove", p.text_faint).clicked() {
                                remove = Some(i);
                            }
                        });
                    });
                }
                if let Some(i) = remove {
                    w.style_refs.remove(i);
                }
                let available: Vec<String> = refs.styles.iter().filter(|s| !w.style_refs.iter().any(|r| &r.style == *s && r.selector == selector)).cloned().collect();
                if !available.is_empty() {
                    ui.menu_button(format!("{}  Apply style to {}", icons::PLUS, friendly_selector(&selector)), |ui| {
                        for s in &available {
                            if ui.button(s).clicked() {
                                apply_shared = Some(s.clone());
                                ui.close();
                            }
                        }
                    });
                } else if refs.styles.is_empty() {
                    ui.label(theme::caption(ui, "Create shared styles in the Styles tab"));
                }
            });
        });
        ui.add_space(4.0);
    }
    if w != baseline {
        if let Some(m) = cx.s.project.find_mut(id) {
            *m = w.clone();
        }
        baseline = w.clone();
    }
    if let Some(style) = apply_shared {
        match ops::apply_style(&mut cx.s.project, id, &style, &selector) {
            Ok(removed) => {
                if let Some(latest) = cx.s.project.find(id) {
                    w = latest.clone();
                }
                if removed.is_empty() {
                    cx.toast(format!("Applied {style}"));
                } else {
                    cx.toast(format!(
                        "Applied {style} · removed {} local override{}: {}",
                        removed.len(),
                        if removed.len() == 1 { "" } else { "s" },
                        removed.join(", ")
                    ));
                }
            }
            Err(e) => cx.toast_err(e),
        }
    }

    // ---- advanced: parts & states ------------------------------------------------------------
    let advanced_default = w.styles.keys().any(|k| k != "main")
        || w.style_refs.iter().any(|r| r.selector != "main")
        || cx.ui.style_part != "main"
        || !cx.ui.style_states.is_empty();
    let advanced_open = theme::section_header(ui, &format!("sec-style-advanced-{id}"), "Advanced: parts & states", advanced_default, |_| {});
    if advanced_open {
        egui::Frame::NONE.inner_margin(egui::Margin { left: 10, right: 10, top: 2, bottom: 2 }).show(ui, |ui| {
            ui.add(egui::Label::new(theme::heading("State & part")).wrap());
            style_selector_chips(
                ui,
                &parts,
                &mut cx.ui.style_part,
                &mut cx.ui.style_states,
                &counts,
                "State",
            );
            fields::hint_text(ui, "Pick a part or state to style it separately. Combine states to target e.g. pressed + checked; Default is the base look.");
            if !w.styles.is_empty() {
                let mut keys: Vec<String> = w.styles.keys().cloned().collect();
                keys.sort_by_key(|s| (s.contains(':'), s.clone()));
                let blocks: Vec<(String, usize)> = keys.iter().map(|k| (k.clone(), w.styles[k].len())).collect();
                ui.add_space(4.0);
                ui.label(theme::caption(ui, "Style blocks on this widget"));
                let (select, remove) = style_block_rows(ui, &blocks, &selector, "");
                if let Some(sel) = select {
                    let (part, states) = ops::parse_selector(&sel);
                    cx.ui.style_part = part;
                    cx.ui.style_states = states;
                }
                if let Some(sel) = remove {
                    w.styles.remove(&sel);
                }
            }
        });
        ui.add_space(4.0);
    }

    if w != baseline {
        if let Some(m) = cx.s.project.find_mut(id) {
            *m = w;
        }
    }
}

trait ToastStyle {
    fn toast_style(&mut self, name: &str);
}
impl ToastStyle for UiState {
    fn toast_style(&mut self, name: &str) {
        self.inspect_style = Some(name.to_string());
    }
}

/// Which style groups make sense for a widget kind / part.
fn group_relevant(group: &str, kind: &str, part: Option<&str>) -> bool {
    if kind.is_empty() {
        return true;
    }
    match group {
        "Arc" => matches!(kind, "arc" | "spinner" | "scale" | "chart" | "led") || matches!(part, Some("indicator") | Some("knob")),
        "Line" => matches!(kind, "line" | "chart" | "scale" | "table" | "calendar" | "arc" | "spinner"),
        "Image" => matches!(kind, "image" | "list_button" | "button" | "imagebutton"),
        "Text" => !matches!(kind, "arc" | "spinner" | "line" | "led" | "qrcode" | "image" | "bar" | "slider" | "switch") || part == Some("items") || part == Some("main") || part == Some("selected"),
        _ => true,
    }
}

/// Shared by the local style editor and the shared style editor.
/// A style value as short text for hints.
fn value_hint(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Array(a) => a.iter().map(value_hint).collect::<Vec<_>>().join(", "),
        Value::Bool(b) => (if *b { "on" } else { "off" }).into(),
        other => other.to_string(),
    }
}

/// Shared by the local style editor and the shared style editor. `inherited` lists the shared
/// styles applied to the same selector (in order, the last one wins) so the editor can show
/// which of them a local value overrides.
pub fn style_props_editor(ui: &mut Ui, salt: impl std::hash::Hash, props: &mut Props, refs: &Refs, kind: &str, part: Option<&str>, inherited: &[(String, Props)]) {
    let p = pal(ui);
    let salt = fields::sid(&salt);
    for group in registry::STYLE_GROUPS {
        if !group_relevant(group, kind, part) {
            continue;
        }
        let defs: Vec<&registry::StylePropDef> = registry::style_props().iter().filter(|s| s.group == *group).collect();
        let set_count = defs.iter().filter(|d| props.contains_key(d.key)).count();
        let title = if set_count > 0 { format!("{group}  ·  {set_count}") } else { group.to_string() };
        let hid = format!("sty-{}", group);
        let key = ui.make_persistent_id((&hid, "open"));
        let first_time = ui.data_mut(|d| d.get_persisted::<bool>(key)).is_none();
        if first_time {
            ui.data_mut(|d| d.insert_persisted(key, matches!(*group, "Background" | "Text" | "Border" | "Padding")));
        }
        if !theme::section_header(ui, &hid, &title, matches!(*group, "Background" | "Text" | "Border" | "Padding"), |_| {}) {
            continue;
        }
        ui.add_space(2.0);
        for d in defs {
            let row = ui.horizontal(|ui| {
                ui.add_space(theme::S4);
                let set = props.contains_key(d.key);
                let row_h = theme::TINY_ICON_HIT;
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.allocate_ui_with_layout(Vec2::new(fields::LABEL_W - 4.0, row_h), Layout::left_to_right(Align::Center), |ui| {
                    ui.set_min_size(Vec2::new(fields::LABEL_W - 4.0, row_h));
                    let text = if set { theme::body_small_medium(d.label) } else { theme::body_small(d.label).color(p.text_dim) };
                    ui.add(egui::Label::new(text).truncate()).on_hover_text(d.label);
                });
                let shared = inherited.iter().rev().find_map(|(n, sp)| sp.get(d.key).map(|v| (n.as_str(), v)));
                if set {
                    let mut v = props.get(d.key).cloned().unwrap_or(Value::Null);
                    let w_edit = ui.available_width() - (theme::TINY_ICON_HIT + 4.0) - if shared.is_some() { theme::TINY_ICON_HIT + 4.0 } else { 0.0 };
                    let changed = ui
                        .allocate_ui_with_layout(Vec2::new(w_edit, row_h), Layout::left_to_right(Align::Center), |ui| {
                            // radius gets a quick "circle" button
                            fields::edit_kind(ui, (salt, d.key), &d.kind, &mut v, refs)
                        })
                        .inner;
                    if changed {
                        props.insert(d.key.to_string(), normalize(d, v));
                    }
                    if let Some((sname, sval)) = shared {
                        let tip = format!("Overrides shared style “{sname}” ({}).\nClick to remove the local value and use the shared one.", value_hint(sval));
                        if theme::tiny_icon(ui, icons::LAYERS_2, &tip, p.warn).clicked() {
                            props.remove(d.key);
                        }
                    }
                    if theme::tiny_icon(ui, icons::X, "Remove property", p.text_faint).clicked() {
                        props.remove(d.key);
                    }
                } else {
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width() - (theme::TINY_ICON_HIT + 4.0), row_h), Sense::click());
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        ui.painter().rect(rect, 3.0, p.bg_raised, Stroke::new(1.0, p.border), egui::StrokeKind::Inside);
                    }
                    if let Some((sname, sval)) = shared {
                        // not set locally, but a shared style provides it
                        let g = ui.painter().layout_no_wrap(format!("{}: {}", sname, value_hint(sval)), FontId::proportional(theme::FS_CAPTION), p.guide);
                        let pos = rect.left_center() + Vec2::new(6.0, -g.size().y / 2.0);
                        let clip = egui::Rect::from_min_max(rect.min, egui::pos2((rect.right() - 38.0).max(rect.left()), rect.bottom()));
                        ui.painter().with_clip_rect(clip).galley(pos, g, p.guide);
                    } else {
                        ui.painter().text(rect.left_center() + Vec2::new(6.0, 0.0), Align2::LEFT_CENTER, "—", FontId::proportional(theme::FS_BODY_SMALL), p.text_faint);
                    }
                    let set_color = if resp.hovered() { p.text } else { p.text_faint };
                    ui.painter().text(
                        rect.right_center() - Vec2::new(6.0, 0.0),
                        Align2::RIGHT_CENTER,
                        "+ Set",
                        FontId::proportional(theme::FS_CAPTION),
                        set_color,
                    );
                    if resp.clicked() {
                        props.insert(d.key.to_string(), d.default_value());
                    }
                }
            });
            let rect = row.response.rect;
            if ui.is_rect_visible(rect) && ui.rect_contains_pointer(rect) {
                ui.painter().rect_filled(rect, theme::R_SM, theme::Palette::tint(p.bg_hover, 0.35));
            }
        }
        ui.add_space(4.0);
    }
}

fn normalize(d: &registry::StylePropDef, v: Value) -> Value {
    match &d.kind {
        PropKind::Int { min, max } => json!(v.as_i64().unwrap_or(0).clamp(*min, *max)),
        _ => v,
    }
}

fn shared_style_editor(ui: &mut Ui, cx: &mut Cx, name: &str, refs: &Refs) {
    if cx.ui.shared_style_name.as_deref() != Some(name) {
        cx.ui.shared_style_name = Some(name.to_string());
        cx.ui.shared_style_part = "main".into();
        cx.ui.shared_style_states.clear();
    }
    let p = pal(ui);
    let shared_selector = ops::make_selector(&cx.ui.shared_style_part, &cx.ui.shared_style_states);
    egui::Frame::NONE.inner_margin(egui::Margin { left: 10, right: 10, top: 8, bottom: 6 }).show(ui, |ui| {
        ui.horizontal(|ui| {
            if theme::icon_button(ui, icons::ARROW_LEFT, "Back to the selection", false).clicked() {
                cx.ui.inspect_style = None;
            }
            ui.label(theme::icon_text(icons::PALETTE, 16.0).color(p.accent));
            let res = fields::rename_edit(
                ui,
                ("shared-style-name", name),
                name,
                |nm| {
                    let new = ops::rename_style(&mut cx.s.project, name, nm)?;
                    cx.s.label_next_edit("Rename style");
                    cx.ui.inspect_style = Some(new.clone());
                    Ok(new)
                },
                |ui, draft, edit_id| {
                    ui.add(
                        egui::TextEdit::singleline(draft)
                            .id(edit_id)
                            .font(FontId::new(14.0, FontFamily::Name(theme::SEMIBOLD.into())))
                            .desired_width(ui.available_width() - 30.0)
                            .frame(egui::Frame::NONE),
                    )
                },
            );
            if let Some(Err(e)) = res {
                cx.toast_err(e);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if theme::icon_button(ui, icons::TRASH_2, "Delete this style", false).clicked() {
                    crate::library::delete_style(cx, name);
                }
            });
        });
        ui.label(theme::caption(ui, "Shared style · changes apply to every widget that uses it"));
        fields::hint_text(ui, "A shared style can style several part/state blocks — default is the base, other states are applied with it wherever the style is used.");
        if !cx.s.selection.is_empty() {
            if ui
                .button(format!("{}  Apply to selection", icons::PLUS))
                .on_hover_text(format!("Apply `{name}` to the selected widget(s) with selector `{shared_selector}`"))
                .clicked()
            {
                crate::library::apply_style_to_selection(cx, name, &shared_selector);
            }
        }
    });
    let Some(idx) = cx.s.project.styles.iter().position(|s| s.name == name) else { return };
    let orig = cx.s.project.styles[idx].clone();
    let mut style = orig.clone();
    let all_parts: Vec<&str> = registry::PARTS.iter().map(|(k, _)| *k).collect();
    let mut remove_block = None;
    egui::Frame::NONE.inner_margin(egui::Margin { left: 10, right: 10, top: 4, bottom: 2 }).show(ui, |ui| {
        let counts: BTreeMap<String, usize> = style.block_selectors().into_iter().filter_map(|sel| style.block(&sel).map(|p| (sel, p.len()))).collect();
        ui.add(egui::Label::new(theme::heading("State & part")).wrap());
        style_selector_chips(
            ui,
            &all_parts,
            &mut cx.ui.shared_style_part,
            &mut cx.ui.shared_style_states,
            &counts,
            "State",
        );
        ui.add_space(2.0);
        ui.label(theme::caption(ui, "Style blocks"));
        let blocks: Vec<(String, usize)> = style
            .block_selectors()
            .into_iter()
            .map(|sel| {
                let n = style.block(&sel).map(|p| p.len()).unwrap_or(0);
                (sel, n)
            })
            .collect();
        let (select, remove) = style_block_rows(ui, &blocks, &shared_selector, "No blocks yet");
        if let Some(sel) = select {
            let (part, states) = ops::parse_selector(&sel);
            cx.ui.shared_style_part = part;
            cx.ui.shared_style_states = states;
        }
        remove_block = remove;
    });
    let shared_selector = ops::make_selector(&cx.ui.shared_style_part, &cx.ui.shared_style_states);
    if let Some(sel) = remove_block {
        style.set_block(&sel, Props::new());
    }
    let mut props = style.block(&shared_selector).cloned().unwrap_or_default();
    let before = props.clone();
    egui::ScrollArea::vertical().auto_shrink([false, false]).id_salt("shared-style-scroll").show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.add_space(theme::S4);
            ui.label(theme::heading(format!("Style properties · {}", friendly_selector(&shared_selector))));
            if !props.is_empty() {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.small_button("Reset").on_hover_text("Remove all properties in this block").clicked() {
                        props.clear();
                    }
                    ui.add_space(8.0);
                });
            }
        });
        if props.is_empty() {
            let hint = if shared_selector == "main" {
                "No properties in the base block yet — click a property to add it.".to_string()
            } else {
                format!("No properties in {} yet — click a property to add it.", friendly_selector(&shared_selector))
            };
            fields::hint_text(ui, hint);
        }
        style_props_editor(ui, ("shared", name.to_string(), shared_selector.clone()), &mut props, refs, "", None, &[]);
        ui.add_space(40.0);
    });
    if props != before {
        style.set_block(&shared_selector, props);
    }
    if style != orig {
        if style.props != orig.props {
            let _ = ops::update_style_block(&mut cx.s.project, style.id, "main", style.props.clone());
        }
        let mut sels: std::collections::BTreeSet<String> = orig.blocks.keys().cloned().collect();
        sels.extend(style.blocks.keys().cloned());
        for sel in sels {
            let new = style.blocks.get(&sel).cloned().unwrap_or_default();
            let old = orig.blocks.get(&sel).cloned().unwrap_or_default();
            if new != old {
                let _ = ops::update_style_block(&mut cx.s.project, style.id, &sel, new);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Interactions tab
// ---------------------------------------------------------------------------------------------

/// Skeleton of the C handler a `Call C function` action expects, ready to paste into `ui_events.c`.
/// Returns true when the user pressed Copy.
fn c_snippet(ui: &mut Ui, name: &str) -> bool {
    let p = pal(ui);
    let valid = lvs_core::ops::is_c_ident(name);
    if !valid {
        ui.label(theme::caption(ui, "Enter a C function name to see the code to add."));
        return false;
    }
    let code = format!("void {name}(lv_event_t * e)\n{{\n    /* Add your code here */\n}}\n");
    let mut copied = false;
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.label(theme::caption(ui, "Add to ui_events.c, or any C/C++ file"));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::tiny_icon(ui, icons::COPY, "Copy code", p.text_dim).clicked() {
                ui.ctx().copy_text(code.clone());
                copied = true;
            }
        });
    });
    egui::Frame::NONE.fill(p.bg_input).stroke(Stroke::new(1.0, p.border)).corner_radius(3).inner_margin(egui::Margin::same(6)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.add(egui::Label::new(egui::RichText::new(code.trim_end()).monospace().size(theme::FS_CAPTION).color(p.text)).selectable(true));
    });
    let tip = theme::caption(ui, "In your own file, #include \"ui_events.h\" (the prototype is declared there; works from C++ too) and turn off Event stubs in Project settings. Existing ui_events.c is never overwritten.");
    ui.add(egui::Label::new(tip).wrap());
    copied
}

fn home_assistant_action_editor(ui: &mut Ui, id: Id, w: &mut Widget) {
    let mut enabled = w.home_assistant_action.is_some();
    let r = ui
        .horizontal(|ui| {
            let r = theme::toggle(ui, &mut enabled);
            ui.label(theme::body("Call Home Assistant action"));
            r
        })
        .inner;
    if r.changed() {
        if enabled {
            w.home_assistant_action = Some(HomeAssistantAction { action: "scene.turn_on".into(), entity: String::new() });
        } else {
            w.home_assistant_action = None;
            let action_id = fields::sid(&("ha-action", id)).with("draft");
            let entity_id = fields::sid(&("ha-entity", id)).with("draft");
            ui.data_mut(|d| {
                d.remove::<String>(action_id);
                d.remove::<String>(entity_id);
            });
        }
    }
    let Some(ha) = w.home_assistant_action.as_mut() else { return };
    let action_id = fields::sid(&("ha-action", id)).with("draft");
    let entity_id = fields::sid(&("ha-entity", id)).with("draft");
    let action_focused = ui.ctx().memory(|m| m.has_focus(action_id));
    let entity_focused = ui.ctx().memory(|m| m.has_focus(entity_id));
    let mut action: String = ui.data(|d| d.get_temp::<String>(action_id)).unwrap_or_else(|| ha.action.clone());
    let mut entity: String = ui.data(|d| d.get_temp::<String>(entity_id)).unwrap_or_else(|| ha.entity.clone());
    if !action_focused && action != ha.action {
        action = ha.action.clone();
    }
    if !entity_focused && entity != ha.entity {
        entity = ha.entity.clone();
    }
    ui.label(theme::caption(ui, "Action"));
    let r = ui.add(
        egui::TextEdit::singleline(&mut action)
            .id(action_id)
            .hint_text("scene.turn_on, script.turn_on, ...")
            .desired_width(f32::INFINITY),
    );
    if r.changed() {
        ha.action = action.clone();
    }
    ui.label(theme::caption(ui, "Entity ID"));
    let r = ui.add(
        egui::TextEdit::singleline(&mut entity)
            .id(entity_id)
            .hint_text("scene.movie_night")
            .desired_width(f32::INFINITY),
    );
    if r.changed() {
        ha.entity = entity.clone();
    }
    ui.data_mut(|d| {
        d.insert_temp(action_id, action);
        d.insert_temp(entity_id, entity);
    });
    if let Some(problem) = ha.problem() {
        fields::warn_label(ui, problem);
    }
    crate::fields::hint_text(ui, "Only runs while the panel is connected to Home Assistant. Allow the device to perform Home Assistant actions in the ESPHome integration.");
}

fn events_tab(ui: &mut Ui, cx: &mut Cx, id: Id, refs: &Refs) {
    let Some(mut w) = cx.s.project.find(id).cloned() else { return };
    let orig = w.clone();
    let p = pal(ui);
    let is_screen = w.kind == "screen";

    let mut add = false;
    if w.kind == "button" && cx.s.project.export.language == "esphome" {
        ui.horizontal(|ui| {
            theme::toggle(ui, &mut w.esphome_tap);
            ui.label(theme::body("Expose tap to Home Assistant"));
        });
        if w.esphome_tap {
            crate::fields::hint_text(ui, format!("ESPHome event: {} tap", w.name));
        }
    }
    if w.kind != "screen" && cx.s.project.export.language == "esphome" {
        home_assistant_action_editor(ui, id, &mut w);
    }
    let open = theme::section_header(ui, "sec-events", "Events", true, |ui| {
        add = theme::icon_button(ui, icons::PLUS, "Add event", false).clicked();
    });
    if add {
        w.events.push(EventHandler {
            trigger: if is_screen { "screen_loaded".into() } else { "clicked".into() },
            action: "change_screen".into(),
            args: registry::action_def("change_screen").map(|a| a.args.iter().map(|x| (x.key.to_string(), x.default_value())).collect()).unwrap_or_default(),
        });
        if let Some(first) = refs.screens.first() {
            if let Some(h) = w.events.last_mut() {
                h.args.insert("screen".into(), json!(first));
            }
        }
    }
    if open {
        if w.events.is_empty() {
            crate::fields::hint_text(ui, "No events. Add one to react to taps, value changes or screen loads.");
        }
        let mut remove = None;
        let mut copied = false;
        for i in 0..w.events.len() {
            ui.horizontal(|ui| {
                ui.add_space(8.0);
                egui::Frame::NONE.fill(p.bg_raised).corner_radius(4).inner_margin(egui::Margin::same(8)).stroke(Stroke::new(1.0, p.border)).show(ui, |ui| ui.vertical(|ui| {
                    ui.set_max_width(ui.available_width() - 4.0);
                    ui.spacing_mut().item_spacing.y = 4.0;
                    let ev = &mut w.events[i];
                    ui.horizontal(|ui| {
                        ui.label(theme::icon_text(icons::ZAP, 13.0).color(p.accent));
                        ui.allocate_ui_with_layout(Vec2::new(34.0, 22.0), Layout::left_to_right(Align::Center), |ui| {
                            ui.set_min_size(Vec2::new(34.0, 22.0));
                            ui.label(theme::caption(ui, "When"));
                        });
                        ui.scope(|ui| {
                            ui.set_max_width((ui.available_width() - 28.0).max(60.0));
                            fields::enum_combo(ui, ("trigger", id, i), "event", &mut ev.trigger);
                        });
                        if theme::tiny_icon(ui, icons::X, "Remove event", p.text_faint).clicked() {
                            remove = Some(i);
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label(theme::icon_text(icons::ARROW_RIGHT, 13.0).color(p.text_faint));
                        ui.allocate_ui_with_layout(Vec2::new(34.0, 22.0), Layout::left_to_right(Align::Center), |ui| {
                            ui.set_min_size(Vec2::new(34.0, 22.0));
                            ui.label(theme::caption(ui, "Do"));
                        });
                        let cur = ev.action.clone();
                        let label = registry::action_def(&cur).map(|a| a.label).unwrap_or("?");
                        ui.scope(|ui| {
                            ui.set_max_width((ui.available_width() - 28.0).max(60.0));
                            let cw = ui.available_width();
                            egui::ComboBox::from_id_salt(("action", id, i)).width(cw - 4.0).truncate().selected_text(label).show_ui(ui, |ui| {
                                for a in registry::actions() {
                                    if ui.selectable_label(cur == a.kind, a.label).clicked() {
                                        ev.action = a.kind.to_string();
                                        ev.args = a.args.iter().map(|x| (x.key.to_string(), x.default_value())).collect();
                                        if a.kind == "change_screen" {
                                            if let Some(s) = refs.screens.first() {
                                                ev.args.insert("screen".into(), json!(s));
                                            }
                                        }
                                        if matches!(a.kind, "set_variable" | "increment_variable") {
                                            if let Some((v, _)) = refs.variables.first() {
                                                ev.args.insert("variable".into(), json!(v));
                                            }
                                        }
                                        if a.kind == "play_animation" {
                                            if let Some(v) = refs.animations.first() {
                                                ev.args.insert("animation".into(), json!(v));
                                            }
                                        }
                                    }
                                }
                            });
                        });
                    });
                    if let Some(adef) = registry::action_def(&ev.action) {
                        for arg in &adef.args {
                            let mut v = ev.args.get(arg.key).cloned().unwrap_or_else(|| arg.default_value());
                            let changed = fields::row(ui, arg.label, |ui| fields::edit_kind(ui, (id, i, arg.key), &arg.kind, &mut v, refs));
                            if changed {
                                ev.args.insert(arg.key.to_string(), v);
                            }
                        }
                    }
                    if ev.action == "call_function" {
                        let name = ev.args.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
                        if c_snippet(ui, &name) {
                            copied = true;
                        }
                    }
                }));
            });
            ui.add_space(2.0);
        }
        if let Some(i) = remove {
            w.events.remove(i);
        }
        if copied {
            cx.toast("Code copied to clipboard");
        }
        ui.add_space(4.0);
    }

    // bindings ------------------------------------------------------------------------------
    let esphome = cx.s.project.export.language == "esphome";
    let mut add_b = false;
    let open = theme::section_header(ui, "sec-bind", "Data bindings", true, |ui| {
        add_b = theme::icon_button(ui, icons::LINK, "Bind to a variable", false).clicked();
    });
    if add_b {
        let prop = match w.kind.as_str() {
            "label" => "text",
            "spinbox" if esphome => "value",
            "arc" | "slider" | "roller" | "dropdown" => "value",
            _ => "checked",
        };
        if !w.bindings.iter().any(|b| b.prop == prop) {
            let var = match refs.variables.iter().find(|(_, kind)| !esphome || prop == "text" || kind == "int") {
                Some((v, _)) => Some(v.clone()),
                None => {
                    // nothing to bind to yet: make a starter variable instead of sending the user away
                    let base = format!("{}_value", w.name);
                    match ops::add_variable(&mut cx.s.project, &base, "int", json!(0)) {
                        Ok(_) => {
                            cx.toast(format!("Created variable “{base}” — edit it in the Data tab"));
                            Some(base)
                        }
                        Err(e) => {
                            cx.toast_err(e);
                            None
                        }
                    }
                }
            };
            if let Some(v) = var {
                let kind = cx.s.project.variable(&v).map(|x| x.kind.clone()).unwrap_or_else(|| "int".into());
                let format = if prop == "text" { ops::default_text_format(&kind).to_string() } else { String::new() };
                w.bindings.push(Binding { prop: prop.into(), variable: v, format, value: 0 });
            }
        }
    }
    if open {
        if esphome && matches!(w.kind.as_str(), "label" | "slider" | "arc" | "spinbox") {
            let label = w.kind == "label";
            let prop = if label { "text" } else { "value" };
            if !w.bindings.iter().any(|b| b.prop == prop) {
                if ui.button("Link new Home Assistant variable").clicked() {
                    let base = ops::sanitize_name(&format!("{}_value", w.name));
                    let mut name = base.clone();
                    let mut n = 2;
                    while cx.s.project.variable(&name).is_some() {
                        name = format!("{base}_{n}");
                        n += 1;
                    }
                    let kind = if label { "string" } else { "int" };
                    let initial = if label { json!("--") } else { w.props.get("value").cloned().unwrap_or(json!(0)) };
                    match ops::add_variable(&mut cx.s.project, &name, kind, initial) {
                        Ok(_) => {
                            cx.s.project.variables.last_mut().unwrap().home_assistant = Some(HomeAssistant::default());
                            w.bindings.push(Binding { prop: prop.into(), variable: name, format: String::new(), value: 0 });
                        }
                        Err(e) => cx.toast_err(e),
                    }
                }
                fields::hint_text(ui, "To reuse a variable, click the link icon above.");
            }
        }
        if w.bindings.is_empty() {
            crate::fields::hint_text(ui, "Keep a property in sync with a variable, e.g. a label that always shows the current temperature.");
        }
        let mut remove = None;
        let vars: std::collections::HashMap<String, (String, serde_json::Value)> =
            cx.s.project.variables.iter().map(|v| (v.name.clone(), (v.kind.clone(), v.value.clone()))).collect();
        for i in 0..w.bindings.len() {
            ui.horizontal(|ui| {
                ui.add_space(8.0);
                egui::Frame::NONE.fill(p.bg_raised).corner_radius(4).inner_margin(egui::Margin::same(8)).stroke(Stroke::new(1.0, p.border)).show(ui, |ui| ui.vertical(|ui| {
                    ui.set_max_width(ui.available_width() - 4.0);
                    let kind = w.kind.clone();
                    let b = &mut w.bindings[i];
                    ui.horizontal(|ui| {
                        ui.allocate_ui_with_layout(Vec2::new(34.0, 22.0), Layout::left_to_right(Align::Center), |ui| {
                            ui.set_min_size(Vec2::new(34.0, 22.0));
                            ui.label(theme::caption(ui, "Bind"));
                        });
                        ui.scope(|ui| {
                            ui.set_max_width((ui.available_width() - 28.0).max(60.0));
                            fields::enum_combo(ui, ("bprop", id, i), "bind_prop", &mut b.prop);
                        });
                        if theme::tiny_icon(ui, icons::X, "Remove binding", p.text_faint).clicked() {
                            remove = Some(i);
                        }
                    });
                    let names: Vec<String> = refs.variables.iter()
                        .filter(|(_, k)| !esphome || b.prop == "text" || k == "int")
                        .map(|(n, _)| n.clone()).collect();
                    let old_var = b.variable.clone();
                    fields::row(ui, "Variable", |ui| fields::name_combo(ui, ("bvar", id, i), &names, &mut b.variable, false));
                    let (vkind, vval) = vars.get(&b.variable).cloned().unwrap_or(("int".into(), json!(0)));
                    if esphome && b.prop != "text" && vkind == "string" {
                        fields::warn_label(ui, "Choose an Integer variable for this control.");
                    }
                    if b.variable != old_var && b.prop == "text" {
                        // keep the user's wording, only switch %d <-> %s
                        let tpl = ops::format_to_template(&b.format);
                        b.format = ops::template_to_format(&tpl, &vkind);
                    }
                    let kind_label = if vkind == "string" { "Text variable" } else { "Number variable" };
                    ui.label(theme::caption(ui, format!("{kind_label}, starts as {}", ops::preview_template("{value}", &vval))));
                    if esphome {
                        if let Some(v) = cx.s.project.variables.iter_mut().find(|v| v.name == b.variable) {
                            ui.push_id(i, |ui| crate::library::home_assistant_editor(ui, v));
                        }
                    }
                    match b.prop.as_str() {
                        "text" => {
                            let mut tpl = if b.format.is_empty() { "{value}".to_string() } else { ops::format_to_template(&b.format) };
                            fields::row(ui, "Text", |ui| {
                                let r = ui.add_sized([ui.available_width() - 4.0, theme::H_MD], egui::TextEdit::singleline(&mut tpl).hint_text("Temperature: {value}°C"));
                                if r.changed() {
                                    b.format = ops::template_to_format(&tpl, &vkind);
                                }
                            });
                            ui.horizontal(|ui| {
                                if ui.small_button(format!("{}  Insert value", icons::PLUS)).on_hover_text("Adds {value}, the place where the variable is shown").clicked() {
                                    tpl.push_str("{value}");
                                    b.format = ops::template_to_format(&tpl, &vkind);
                                }
                                ui.label(theme::caption_plain("{value} = the variable"));
                            });
                            if tpl.contains("{value}") || tpl.contains('%') {
                                ui.label(theme::caption(ui, format!("Shows: {}", ops::preview_template(&tpl, &vval))));
                            } else {
                                fields::warn_label(ui, "Add {value} somewhere, otherwise the text never changes");
                            }
                            if kind != "label" {
                                fields::warn_label(ui, "Text binding only works on labels");
                            }
                        }
                        "hidden_if_eq" => {
                            fields::row(ui, "Hidden when =", |ui| fields::int_edit(ui, &mut b.value, -100000, 100000));
                        }
                        "value" if esphome && kind == "spinbox" => {}
                        "value" if !matches!(kind.as_str(), "arc" | "slider" | "roller" | "dropdown") => {
                            fields::warn_label(ui, "Value binding works on arc, slider, roller and dropdown");
                        }
                        _ => {}
                    }
                }));
            });
            ui.add_space(2.0);
        }
        if let Some(i) = remove {
            w.bindings.remove(i);
        }
    }

    // animations ---------------------------------------------------------------------------------
    if w.kind != "screen" {
        let anims: Vec<String> = cx
            .s
            .project
            .animations
            .iter()
            .filter(|a| a.steps.iter().any(|s| s.target == w.name))
            .map(|a| a.name.clone())
            .collect();
        if !anims.is_empty() {
            theme::section_header(ui, "sec-anims", "Animated by", true, |_| {});
            for a in anims {
                ui.horizontal(|ui| {
                    ui.add_space(theme::S4);
                    ui.label(format!("{}  {}", icons::FILM, a));
                });
            }
        }
    }

    if w != orig {
        if let Some(m) = cx.s.project.find_mut(id) {
            *m = w;
        }
    }
}
