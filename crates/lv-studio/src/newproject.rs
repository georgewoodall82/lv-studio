//! The "New project" screen (vendor tabs, display cards, per-display options) and the starter project dialog.

use eframe::egui::{self, Align, Align2, Layout, Sense, Stroke, Ui, Vec2};

use lvs_core::boards::{self, Board, Choices};
use lvs_core::hw::Framework;
use lvs_core::templates;

use crate::boardimg;
use crate::dialogs::{footer, modal, modal_body};
use crate::fields;
use crate::icons;
use crate::state::*;
use crate::theme::{self, pal};

const CARD: Vec2 = Vec2::new(150.0, 168.0);

fn row<R>(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    fields::row(ui, label, add)
}

/// Board metadata comes from the shared catalog (which uses British spelling in a couple of
/// strings); render it with US spelling in the UI without touching the catalog data.
fn us_spelling(s: &str) -> String {
    s.replace("colour", "color").replace("Colour", "Color").replace("COLOUR", "COLOR")
}

/// One display in the grid: photo, name, resolution and a check badge when selected.
fn card(ui: &mut Ui, cx: &mut Cx, b: &Board, selected: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(CARD, Sense::click());
    let p = pal(ui);
    let hovered = resp.hovered();
    ui.painter().rect_filled(rect, theme::R_MD, if selected { p.bg_selected } else if hovered { p.bg_raised } else { p.bg_input });
    ui.painter().rect_stroke(rect, theme::R_MD, Stroke::new(if selected { 1.5 } else { 1.0 }, if selected { p.accent } else { p.border }), egui::StrokeKind::Inside);
    let img = egui::Rect::from_min_size(rect.min + Vec2::new(8.0, 8.0), Vec2::new(CARD.x - 16.0, 78.0));
    boardimg::paint(ui, &mut cx.ui.thumbs, b.image, img);
    let name_pos = rect.left_top() + Vec2::new(10.0, 94.0);
    let font = egui::FontId::new(theme::FS_BODY_SMALL, egui::FontFamily::Name(theme::SEMIBOLD.into()));
    let galley = ui.painter().layout(b.name.to_string(), font, p.text, CARD.x - 20.0);
    ui.painter().galley(name_pos, galley, p.text);
    let sub = if b.custom_size { "Any resolution".to_string() } else { format!("{} × {}", b.width, b.height) };
    ui.painter().text(rect.left_bottom() + Vec2::new(10.0, -8.0), Align2::LEFT_BOTTOM, sub, egui::FontId::proportional(theme::FS_CAPTION), p.text_dim);
    if selected {
        let c = egui::pos2(rect.right() - 16.0, rect.top() + 16.0);
        ui.painter().circle_filled(c, 9.0, p.accent);
        ui.painter().text(c, Align2::CENTER_CENTER, icons::CHECK, egui::FontId::new(12.0, egui::FontFamily::Name(theme::ICON_FAMILY.into())), p.on_accent);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn board_grid(ui: &mut Ui, cx: &mut Cx, form: &mut NewProjectForm) {
    let q = form.board_search.trim().to_lowercase();
    let list: Vec<&'static Board> = if q.is_empty() {
        boards::boards_of(form.vendor).collect()
    } else {
        boards::BOARDS
            .iter()
            .filter(|b| {
                let vendor_name = boards::VENDORS.iter().find(|v| v.id == b.vendor).map(|v| v.name).unwrap_or("");
                b.name.to_lowercase().contains(&q) || b.vendor.to_lowercase().contains(&q) || vendor_name.to_lowercase().contains(&q)
            })
            .collect()
    };
    if list.is_empty() {
        ui.add_space(theme::S4);
        ui.add(egui::Label::new(theme::caption(ui, "No boards match your search.")).wrap());
        return;
    }
    ui.spacing_mut().item_spacing = Vec2::splat(10.0);
    ui.horizontal_wrapped(|ui| {
        for b in list {
            if card(ui, cx, b, form.board == b.id).clicked() {
                select(form, b);
            }
        }
    });
}

fn grid_pane(ui: &mut Ui, cx: &mut Cx, form: &mut NewProjectForm, width: f32, height: f32) {
    ui.add_sized(
        [width, theme::H_MD],
        egui::TextEdit::singleline(&mut form.board_search)
            .id(egui::Id::new("np-board-search"))
            .hint_text(format!("{}  Search boards or vendors…", icons::SEARCH)),
    );
    ui.add_space(theme::S1);
    let grid_h = (height - 36.0).max(120.0);
    egui::ScrollArea::vertical()
        .id_salt("np-grid")
        .max_height(grid_h)
        .min_scrolled_height(grid_h)
        .auto_shrink([false, false])
        .show(ui, |ui| board_grid(ui, cx, form));
}

/// Everything about the selected display: photo, specs and the options with their defaults.
fn details(ui: &mut Ui, cx: &mut Cx, form: &mut NewProjectForm, enter_create: &mut bool) {
    let Some(b) = boards::board(form.board) else { return };
    let p = pal(ui);
    ui.spacing_mut().item_spacing.y = 6.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 118.0), Sense::hover());
    ui.painter().rect_filled(rect, theme::R_MD, p.bg_input);
    boardimg::paint(ui, &mut cx.ui.thumbs, b.image, rect.shrink(4.0));
    ui.label(theme::title(b.name));
    ui.add(egui::Label::new(theme::body_small(us_spelling(b.summary)).color(pal(ui).text_dim)).wrap());
    if !b.specs.is_empty() {
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            for (k, v) in b.specs {
                let label = us_spelling(k);
                let value = us_spelling(v);
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(Vec2::new(86.0, 18.0), Layout::left_to_right(Align::Min), |ui| {
                        ui.set_min_width(86.0);
                        ui.label(theme::caption(ui, label));
                    });
                    ui.add(egui::Label::new(theme::body_small(value).color(pal(ui).text_dim)).wrap());
                });
            }
        });
    }
    ui.add_space(2.0);
    ui.separator();

    let name_resp = row(ui, "Project name", |ui| {
        ui.add_sized([ui.available_width(), theme::H_MD], egui::TextEdit::singleline(&mut form.name).hint_text("My UI"))
    });
    if name_resp.lost_focus()
        && ui.input(|i| i.key_pressed(egui::Key::Enter))
        && !ui.ctx().any_popup_open()
        && !form.name.trim().is_empty()
    {
        *enter_create = true;
    }
    let c = &mut form.choices;
    row(ui, "Resolution", |ui| {
        if b.custom_size {
            ui.add(egui::DragValue::new(&mut c.width).range(16..=4096).suffix(" px"));
            ui.label("×");
            ui.add(egui::DragValue::new(&mut c.height).range(16..=4096).suffix(" px"));
        } else {
            ui.label(format!("{} × {} px", b.width, b.height));
            ui.label(theme::caption(ui, "fixed by the display"));
        }
    });
    if b.custom_size {
        row(ui, "Preset", |ui| {
            egui::ComboBox::from_id_salt("np-preset").width(ui.available_width() - 4.0).truncate().selected_text("Fill in from a common size…").show_ui(ui, |ui| {
                for d in templates::DEVICES {
                    if ui.selectable_label(false, d.name).clicked() {
                        c.width = d.width;
                        c.height = d.height;
                        c.round = d.round;
                        c.color_format = d.color_format.to_string();
                        c.dpi = d.dpi;
                    }
                }
            });
        });
        row(ui, "Shape", |ui| {
            theme::segmented(ui, "np-shape", &[(false, "Rectangle"), (true, "Round")], &mut c.round);
        });
    }
    row(ui, "Color format", |ui| {
        if b.color_formats.len() > 1 {
            egui::ComboBox::from_id_salt("np-cf").width((ui.available_width() - 4.0).max(100.0)).selected_text(c.color_format.clone()).show_ui(ui, |ui| {
                for f in b.color_formats {
                    ui.selectable_value(&mut c.color_format, f.to_string(), *f);
                }
            });
        } else {
            ui.label(&c.color_format);
            ui.label(theme::caption(ui, "what this display uses"));
        }
    });
    row(ui, "Pixel density", |ui| {
        ui.add(egui::DragValue::new(&mut c.dpi).range(40..=600).suffix(" dpi"));
        ui.label(theme::caption(ui, "sizes LVGL's theme"));
    });
    row(ui, "Start from", |ui| {
        egui::ComboBox::from_id_salt("np-template").width(ui.available_width() - 4.0).truncate().selected_text(["Blank screen", "Hello world", "Example: thermostat", "Example: 3D printer"][form.template]).show_ui(ui, |ui| {
            for (i, l) in ["Blank screen", "Hello world", "Example: thermostat", "Example: 3D printer"].iter().enumerate() {
                ui.selectable_value(&mut form.template, i, *l);
            }
        });
    });
    fields::hint_text(ui, "Examples scale to the board's resolution.");
    row(ui, "Theme", |ui| {
        theme::segmented(ui, "np-theme", &[(false, "Light"), (true, "Dark")], &mut form.dark);
    });
    if b.custom_size {
        ui.add_space(4.0);
        ui.separator();
        ui.label(theme::heading("Starter project hardware (optional)"));
        let size = (form.choices.width, form.choices.height);
        let r = crate::hwedit::hw_editor(ui, "np-hw", &mut form.hw, size, true);
        if let Some((w, h)) = r.new_size {
            form.choices.width = w;
            form.choices.height = h;
        }
    }
}

/// Returns `(create, close)`.
pub fn new_project(ctx: &egui::Context, cx: &mut Cx, form: &mut NewProjectForm) -> (bool, bool) {
    let (mut create, mut close) = (false, false);
    let mut enter_create = false;
    let width = (ctx.content_rect().width() - 32.0).clamp(480.0, theme::DIALOG_XL);
    let closed = modal(ctx, "New project", width, |ui| {
        modal_body(ui, |ui| {
            // vendor tabs
            let vendors: Vec<(&str, &str, Option<&str>)> = boards::VENDORS
                .iter()
                .filter(|v| boards::boards_of(v.id).next().is_some())
                .map(|v| (v.id, v.name, None))
                .collect();
            let mut vendor = form.vendor;
            if theme::tabs(ui, "np-vendor", &vendors, &mut vendor) && vendor != form.vendor {
                form.vendor = vendor;
                form.board_search.clear();
                if let Some(first) = boards::boards_of(vendor).next() {
                    select(form, first);
                }
            }
            ui.add_space(theme::S2);
            let avail_w = ui.available_width();
            let screen_h = ui.ctx().content_rect().height();
            let pane_h = (screen_h - 300.0).clamp(160.0, 560.0);
            let narrow = avail_w < 700.0;
            if narrow {
                grid_pane(ui, cx, form, avail_w, 280.0);
                ui.add_space(theme::S4);
                details(ui, cx, form, &mut enter_create);
            } else {
                let left_w = (avail_w * 0.55).clamp(300.0, 480.0);
                let right_w = (avail_w - left_w - 14.0).max(240.0);
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 14.0;
                    ui.vertical(|ui| {
                        ui.set_width(left_w);
                        grid_pane(ui, cx, form, left_w, pane_h);
                    });
                    ui.vertical(|ui| {
                        ui.set_width(right_w);
                        egui::ScrollArea::vertical()
                            .id_salt("np-details")
                            .max_height(pane_h)
                            .min_scrolled_height(pane_h)
                            .auto_shrink([false, false])
                            .show(ui, |ui| details(ui, cx, form, &mut enter_create));
                    });
                });
            }
        });
        footer(ui, |ui| {
            if theme::button(ui, "Create project", None, theme::Kind::Primary).clicked() {
                create = true;
            }
            if theme::button(ui, "Cancel", None, theme::Kind::Secondary).clicked() {
                close = true;
            }
        });
        create || close || enter_create
    });
    if enter_create {
        create = true;
    }
    if !create && (close || closed) {
        close = true;
    }
    (create, close)
}

fn select(form: &mut NewProjectForm, b: &'static Board) {
    form.board = b.id;
    form.vendor = b.vendor;
    form.choices = Choices::for_board(b);
}

// ---------------------------------------------------------------------------------------------
// Starter project
// ---------------------------------------------------------------------------------------------

/// Height a framework card of `width` needs for its blurb.
fn framework_card_height(ui: &Ui, width: f32, blurb: &str) -> f32 {
    let g = ui.painter().layout(blurb.to_string(), egui::FontId::proportional(theme::FS_CAPTION), pal(ui).text_dim, width - 24.0);
    32.0 + g.size().y + 12.0
}

fn framework_card(ui: &mut Ui, fw: Framework, selected: bool, blurb: &str, size: Vec2) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = pal(ui);
    ui.painter().rect_filled(rect, theme::R_MD, if selected { p.bg_selected } else if resp.hovered() { p.bg_raised } else { p.bg_input });
    ui.painter().rect_stroke(rect, theme::R_MD, Stroke::new(if selected { 1.5 } else { 1.0 }, if selected { p.accent } else { p.border }), egui::StrokeKind::Inside);
    ui.painter().text(rect.left_top() + Vec2::new(12.0, 10.0), Align2::LEFT_TOP, fw.label(), egui::FontId::new(theme::FS_TITLE, egui::FontFamily::Name(theme::SEMIBOLD.into())), p.text);
    let g = ui.painter().layout(blurb.to_string(), egui::FontId::proportional(theme::FS_CAPTION), p.text_dim, rect.width() - 24.0);
    ui.painter().galley(rect.left_top() + Vec2::new(12.0, 32.0), g, p.text_dim);
    if selected {
        let c = egui::pos2(rect.right() - 16.0, rect.top() + 16.0);
        ui.painter().circle_filled(c, 9.0, p.accent);
        ui.painter().text(c, Align2::CENTER_CENTER, icons::CHECK, egui::FontId::new(12.0, egui::FontFamily::Name(theme::ICON_FAMILY.into())), p.on_accent);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

#[cfg(not(target_arch = "wasm32"))]
/// Where the starter project will be created: `<parent>/<slug>`.
pub fn starter_dir(cx: &Cx, form: &StarterForm) -> std::path::PathBuf {
    form.parent.join(lvs_core::board_project::slug(&cx.s.project.name))
}

/// Returns `(create, close)`.
pub fn starter(ctx: &egui::Context, cx: &mut Cx, form: &mut StarterForm) -> (bool, bool) {
    let (mut create, mut close) = (false, false);
    let mut can_create = true;
    let width = (ctx.content_rect().width() - 32.0).clamp(420.0, theme::DIALOG_L);
    let closed = modal(ctx, "Create a starter project", width, |ui| {
        modal_body(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            let target = lvs_core::board_project::target(&form.board, &cx.s.project.display);
            if form.prompt {
                ui.add(egui::Label::new(theme::body_small("Want a ready-to-build project for this display? It has the screen (and touch, if there is any) working and your exported UI wired in, so you can flash it straight away.").color(pal(ui).text_dim)).wrap());
            } else {
                ui.add(egui::Label::new(theme::body_small("Creates a ready-to-build project with the screen (and touch, if there is any) working and this UI wired in. The UI is exported into it, and later exports go there too.").color(pal(ui).text_dim)).wrap());
            }
            // a project for a catalog board offers only that board; any other project picks the hardware here
            if cx.s.project.display.hw.is_none() && cx.s.project.display.board != form.board {
                row(ui, "Hardware", |ui| {
                    let label = boards::board(&form.board).map(|b| b.name).unwrap_or("—");
                    egui::ComboBox::from_id_salt("sp-board").width(ui.available_width() - 4.0).truncate().selected_text(label).show_ui(ui, |ui| {
                        for b in boards::with_templates() {
                            if ui.selectable_label(form.board == b.id, b.name).clicked() {
                                form.board = b.id.to_string();
                            }
                        }
                        ui.separator();
                        if ui.selectable_label(false, "Custom hardware…").clicked() {
                            // describe the board (microcontroller, display and touch drivers, pins) in Project settings
                            cx.acts.push(Action::ShowSettings(SettingsTab::Hardware));
                            close = true;
                        }
                    });
                });
            }
            if let Some(t) = &target {
                let (w, h) = (t.hw.display.width, t.hw.display.height);
                if (w, h) != (cx.s.project.display.width, cx.s.project.display.height) {
                    fields::warn_label(ui, &format!("This project is {} × {} but the {} is {} × {}: the UI will not fill the screen.", cx.s.project.display.width, cx.s.project.display.height, t.name, w, h));
                }
            }
            let avail = target.as_ref().map(|t| lvs_core::board_project::available(&t.hw)).unwrap_or_default();
            can_create = !avail.is_empty();
            if !avail.contains(&form.framework) {
                if let Some(f) = avail.first() {
                    form.framework = *f;
                }
            }
            let cards: Vec<(Framework, &str)> = [
                (Framework::EspIdf, "C. Espressif's own framework. Best for bigger projects. Needs ESP-IDF installed."),
                (Framework::Arduino, "C. The easiest start. Open the .ino in the Arduino IDE and press Upload."),
                (Framework::MicroPython, "Python. MicroPython with LVGL: build the firmware once, then copy Python files to the board."),
                (Framework::CircuitPython, "Python. CircuitPython with LVGL (omnipython-lvgl): build the firmware once, then copy files to the CIRCUITPY drive."),
            ]
            .into_iter()
            .filter(|(fw, _)| avail.contains(fw))
            .collect();
            // two equal columns, every card as tall as the longest blurb needs
            let gap = theme::S4;
            let card_w = ((ui.available_width() - gap) / 2.0).floor().max(140.0);
            let card_h = cards.iter().map(|(_, blurb)| framework_card_height(ui, card_w, blurb)).fold(0.0, f32::max);
            for pair in cards.chunks(2) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for &(fw, blurb) in pair {
                        if framework_card(ui, fw, form.framework == fw, blurb, Vec2::new(card_w, card_h)).clicked() {
                            form.framework = fw;
                        }
                    }
                });
            }
            if let Some(t) = &target {
                if avail.is_empty() {
                    crate::hwedit::status(ui, &t.hw);
                } else {
                    // say why the others are not offered, so a missing choice is not a mystery
                    let why: Vec<String> = Framework::ALL.iter().filter(|f| !avail.contains(f)).filter_map(|&f| lvs_core::board_project::supported(&t.hw, f).err().map(|e| format!("{}: {e}", f.label()))).collect();
                    if !why.is_empty() {
                        ui.collapsing(theme::caption(ui, "Why not the others?"), |ui| {
                            for w in &why {
                                ui.add(egui::Label::new(theme::caption(ui, w)).wrap());
                            }
                        });
                    }
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            row(ui, "Location", |ui| {
                // right to left: the button keeps its size and the path gets what is left, as in Project settings
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if theme::button(ui, "Browse…", Some(icons::FOLDER_OPEN), theme::Kind::Secondary).clicked() {
                        if let Some(d) = rfd::FileDialog::new().set_title("Choose where to create the project").set_directory(&form.parent).pick_folder() {
                            form.parent = d;
                        }
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        let path = form.parent.display().to_string();
                        ui.add(egui::Label::new(theme::body_small(&path)).truncate()).on_hover_text(path);
                    });
                });
            });
            #[cfg(not(target_arch = "wasm32"))]
            {
                let dir = starter_dir(cx, form);
                ui.add(egui::Label::new(theme::caption(ui, format!("A new folder is created: {}", dir.display()))).wrap());
            }
            #[cfg(target_arch = "wasm32")]
            ui.add(egui::Label::new(theme::caption(ui, "The project is downloaded as a zip file; unzip it to get the folder.")).wrap());
        });
        footer(ui, |ui| {
            ui.add_enabled_ui(can_create, |ui| {
                if theme::button(ui, "Create starter project", None, theme::Kind::Primary).clicked() {
                    create = true;
                }
            });
            if theme::button(ui, if form.prompt { "No thanks" } else { "Cancel" }, None, theme::Kind::Secondary).clicked() {
                close = true;
            }
        });
        create || close
    });
    if !create && (close || closed) {
        close = true;
    }
    (create, close)
}
