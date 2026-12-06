//! Bottom dock: console and problems.

use eframe::egui::{self, Align, Layout, RichText, Sense, Ui, Vec2};

use lvs_core::validate::{self, Level};

use crate::icons;
use crate::state::*;
use crate::theme::{self, pal};

pub fn show(ui: &mut Ui, cx: &mut Cx) {
    let p = pal(ui);
    let rev = cx.s.revision;
    if cx.ui.problems.0 != rev {
        cx.ui.problems = (rev, validate::validate(&cx.s.project));
    }
    let problems = cx.ui.problems.1.clone();
    let errors = problems.iter().filter(|i| i.level == Level::Error).count();
    let warns = problems.iter().filter(|i| i.level == Level::Warning).count();
    ui.horizontal(|ui| {
        ui.add_space(6.0);
        for (tab, label) in [(BottomTab::Console, "Console".to_string()), (BottomTab::Problems, format!("Problems  {}", if errors + warns > 0 { format!("{}", errors + warns) } else { "·".into() }))] {
            let sel = cx.ui.bottom_tab == tab;
            let r = ui.selectable_label(sel, label);
            if r.clicked() {
                cx.ui.bottom_tab = tab;
            }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(6.0);
            if theme::icon_button(ui, icons::X, "Close panel", false).clicked() {
                cx.set.bottom_open = false;
            }
            if cx.ui.bottom_tab == BottomTab::Console && ui.small_button("Clear").clicked() {
                cx.ui.console.clear();
            }
        });
    });
    ui.separator();
    egui::ScrollArea::vertical().auto_shrink([false, false]).stick_to_bottom(cx.ui.bottom_tab == BottomTab::Console).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        match cx.ui.bottom_tab {
            BottomTab::Console => {
                if cx.ui.console.is_empty() {
                    ui.label(theme::faint(ui, "  Runtime messages and AI agent activity appear here."));
                }
                for l in &cx.ui.console {
                    let color = if l.contains("error") { p.danger } else if l.starts_with("AI") || l.starts_with("mcp") { p.accent } else { p.text_dim };
                    ui.label(RichText::new(format!("  {l}")).monospace().size(11.5).color(color));
                }
            }
            BottomTab::Problems => {
                if problems.is_empty() {
                    ui.horizontal(|ui| {
                        ui.add_space(8.0);
                        ui.label(RichText::new(format!("{}  No problems found", icons::CIRCLE_CHECK_BIG)).color(p.ok));
                    });
                }
                for i in &problems {
                    let (glyph, color) = match i.level {
                        Level::Error => (icons::TRIANGLE_ALERT, p.danger),
                        Level::Warning => (icons::TRIANGLE_ALERT, p.warn),
                        Level::Info => (icons::INFO, p.text_dim),
                    };
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::click());
                    if resp.hovered() {
                        ui.painter().rect_filled(rect, 0.0, p.hover.gamma_multiply(0.6));
                    }
                    ui.painter().text(egui::pos2(rect.left() + 12.0, rect.center().y), egui::Align2::LEFT_CENTER, glyph, egui::FontId::new(13.0, egui::FontFamily::Name(theme::ICON_FAMILY.into())), color);
                    ui.painter().text(egui::pos2(rect.left() + 32.0, rect.center().y), egui::Align2::LEFT_CENTER, &i.message, egui::FontId::proportional(12.0), p.text);
                    if resp.clicked() {
                        if let Some(id) = i.widget {
                            cx.s.select(id);
                            cx.ui.pending_scroll_to = Some(id);
                        }
                    }
                }
            }
        }
    });
}
