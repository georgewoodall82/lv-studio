//! Bottom dock: console and problems.

use eframe::egui::{self, Align, Layout, RichText, Sense, Ui, Vec2};

use lvs_core::validate::{self, Level};

use crate::icons;
use crate::state::*;
use crate::theme::{self, pal};

pub fn show(ui: &mut Ui, cx: &mut Cx) {
    let p = pal(ui);
    let rev = cx.s.revision;
    // App::ui validates every revision so the status bar and dock share the cached result.
    if cx.ui.problems.0 != rev {
        cx.ui.problems = (rev, validate::validate(&cx.s.project));
    }
    let problems = cx.ui.problems.1.clone();
    let export_warnings = cx.ui.export_warnings.clone();
    let errors = problems.iter().filter(|i| i.level == Level::Error).count();
    let warns = problems.iter().filter(|i| i.level == Level::Warning).count() + export_warnings.len();
    let problems_label = if errors + warns > 0 { format!("Problems  {}", errors + warns) } else { "Problems".into() };
    // `horizontal`, not `horizontal_centered`: the latter allocates the panel's full available
    // height, which made the resizable dock panel measure (and persist) a huge height.
    ui.horizontal(|ui| {
        ui.set_min_height(theme::TAB_H);
        ui.add_space(theme::S3);
        let items = [(BottomTab::Console, "Console", None), (BottomTab::Problems, problems_label.as_str(), None)];
        let tabs_w = (ui.available_width() - 92.0).clamp(120.0, 220.0);
        ui.allocate_ui_with_layout(Vec2::new(tabs_w, theme::TAB_H), Layout::left_to_right(Align::Center), |ui| {
            ui.set_width(tabs_w);
            theme::tabs(ui, "bottom-tabs", &items, &mut cx.ui.bottom_tab);
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(theme::S3);
            if theme::icon_button(ui, icons::X, "Close panel", false).clicked() {
                cx.set.bottom_open = false;
            }
            if cx.ui.bottom_tab == BottomTab::Console && theme::button(ui, "Clear", None, theme::Kind::Ghost).clicked() {
                cx.ui.console.clear();
            }
        });
    });
    egui::ScrollArea::vertical().auto_shrink([false, false]).stick_to_bottom(cx.ui.bottom_tab == BottomTab::Console).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        match cx.ui.bottom_tab {
            BottomTab::Console => {
                if cx.ui.console.is_empty() {
                    ui.label(theme::caption(ui, "  Runtime messages and AI agent activity appear here."));
                }
                for l in &cx.ui.console {
                    let color = if l.contains("error") { p.danger } else if l.starts_with("AI") || l.starts_with("mcp") { p.accent } else { p.text_dim };
                    ui.label(RichText::new(format!("  {l}")).monospace().size(theme::FS_CAPTION).color(color));
                }
            }
            BottomTab::Problems => {
                if problems.is_empty() && export_warnings.is_empty() {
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
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        ui.painter().rect_filled(rect, 0.0, theme::Palette::tint(p.bg_hover, 0.6));
                    }
                    ui.painter().text(egui::pos2(rect.left() + 12.0, rect.center().y), egui::Align2::LEFT_CENTER, glyph, egui::FontId::new(13.0, egui::FontFamily::Name(theme::ICON_FAMILY.into())), color);
                    ui.painter().text(egui::pos2(rect.left() + 32.0, rect.center().y), egui::Align2::LEFT_CENTER, &i.message, egui::FontId::proportional(theme::FS_BODY_SMALL), p.text);
                    if resp.clicked() {
                        if let Some(id) = i.widget {
                            cx.s.select(id);
                            cx.ui.pending_scroll_to = Some(id);
                        }
                    }
                }
                for w in &export_warnings {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::hover());
                    ui.painter().text(egui::pos2(rect.left() + 12.0, rect.center().y), egui::Align2::LEFT_CENTER, icons::TRIANGLE_ALERT, egui::FontId::new(13.0, egui::FontFamily::Name(theme::ICON_FAMILY.into())), p.warn);
                    ui.painter().text(egui::pos2(rect.left() + 32.0, rect.center().y), egui::Align2::LEFT_CENTER, format!("Export: {w}"), egui::FontId::proportional(theme::FS_BODY_SMALL), p.text);
                }
            }
        }
    });
}
