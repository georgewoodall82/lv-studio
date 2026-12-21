//! Editor for a hardware description (`lvs_core::hw::Hw`): microcontroller, display driver, touch driver, backlight,
//! memory and the pins. Used for custom displays on the New project screen and in Project settings > Hardware.

use eframe::egui::{self, Align, Layout, Ui, Vec2};

use lvs_core::board_project;
use lvs_core::hw::{self, Backlight, Bus, Framework, Hw, Memory, TouchBus, TouchReset};

use crate::theme::{self, pal};

const LABEL_W: f32 = 92.0;

/// What the editor changed that the caller must react to.
#[derive(Default)]
pub struct HwEdit {
    /// The display driver dictates a size (e.g. 176 × 220): the project's display should get it.
    pub new_size: Option<(u32, u32)>,
}

fn row(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.allocate_ui_with_layout(Vec2::new(LABEL_W, 22.0), Layout::left_to_right(Align::Center), |ui| {
            ui.set_min_size(Vec2::new(LABEL_W, 22.0));
            ui.add(egui::Label::new(theme::muted(ui, label)).truncate());
        });
        add(ui);
    });
}

/// A GPIO number; -1 is shown as "off".
fn pin(ui: &mut Ui, v: &mut i32, max: i32) {
    ui.add_sized(
        [58.0, 22.0],
        egui::DragValue::new(v).range(-1..=max).custom_formatter(|n, _| if n < 0.0 { "off".to_string() } else { format!("{}", n as i32) }).custom_parser(|s| {
            let t = s.trim().to_ascii_lowercase();
            if t == "off" || t == "-" { Some(-1.0) } else { t.parse::<f64>().ok() }
        }),
    );
}

fn pin_row(ui: &mut Ui, label: &str, v: &mut i32, max: i32) {
    row(ui, label, |ui| pin(ui, v, max));
}

fn num_row(ui: &mut Ui, label: &str, v: &mut u32, range: std::ops::RangeInclusive<u32>, suffix: &str) {
    row(ui, label, |ui| {
        ui.add_sized([86.0, 22.0], egui::DragValue::new(v).range(range).suffix(suffix));
    });
}

fn combo<T: Clone + PartialEq>(ui: &mut Ui, id: &str, selected: &str, items: &[(T, String)], current: &T) -> Option<T> {
    let mut chosen = None;
    egui::ComboBox::from_id_salt(crate::fields::sid(&id)).width((ui.available_width() - 4.0).max(100.0)).truncate().selected_text(selected).show_ui(ui, |ui| {
        for (v, label) in items {
            if ui.selectable_label(v == current, label).clicked() {
                chosen = Some(v.clone());
            }
        }
    });
    chosen
}

/// Draw the editor for `hw`. `size` is the project's display size: the description always follows it.
pub fn hw_editor(ui: &mut Ui, id: &str, hw_opt: &mut Option<Hw>, size: (u32, u32)) -> HwEdit {
    let mut out = HwEdit::default();
    ui.spacing_mut().item_spacing.y = 6.0;

    // ---- microcontroller ------------------------------------------------------------------------------------------
    let mut mcu_items: Vec<(Option<String>, String)> = vec![(None, "Not set".to_string())];
    mcu_items.extend(hw::MCUS.iter().map(|m| (Some(m.id.to_string()), m.name.to_string())));
    let cur_mcu = hw_opt.as_ref().map(|h| h.mcu.clone());
    let cur_label = cur_mcu.as_ref().and_then(|id| hw::mcu(id)).map(|m| m.name).unwrap_or("Not set");
    row(ui, "Chip", |ui| {
        if let Some(choice) = combo(ui, &format!("{id}-mcu"), cur_label, &mcu_items, &cur_mcu) {
            match choice {
                None => *hw_opt = None,
                Some(m) => match hw_opt {
                    Some(h) => hw::set_mcu(h, &m),
                    None => {
                        *hw_opt = hw::default_hw(&m);
                        if let Some(h) = hw_opt {
                            if let Some(d) = hw::display_driver(&h.display.driver).and_then(|d| d.native_size) {
                                out.new_size = Some(d);
                            } else {
                                h.display.width = size.0;
                                h.display.height = size.1;
                            }
                        }
                    }
                },
            }
        }
    });
    let Some(h) = hw_opt.as_mut() else {
        ui.add(egui::Label::new(theme::faint(ui, "Pick the microcontroller your display is connected to. LV Studio can then create an ESP-IDF or Arduino starter project for it, with the display and touch working.").size(11.0)).wrap());
        return out;
    };
    h.display.width = size.0;
    h.display.height = size.1;
    let mcu = hw::mcu(&h.mcu);
    let max_gpio = mcu.map(|m| m.max_gpio).unwrap_or(48);

    // ---- display driver -------------------------------------------------------------------------------------------
    let drivers = hw::display_drivers_for(&h.mcu);
    let items: Vec<(String, String)> = drivers.iter().map(|d| (d.id.to_string(), d.name.to_string())).collect();
    let cur_name = hw::display_driver(&h.display.driver).map(|d| d.name).unwrap_or("?");
    row(ui, "Display driver", |ui| {
        let cur = h.display.driver.clone();
        if let Some(d) = combo(ui, &format!("{id}-dd"), cur_name, &items, &cur) {
            if let Some(sz) = hw::set_display_driver(h, &d) {
                out.new_size = Some(sz);
            }
        }
    });

    // controllers with several start-up sequences
    if let Some(d) = hw::display_driver(&h.display.driver) {
        if !d.init_variants.is_empty() {
            let items: Vec<(String, String)> = d.init_variants.iter().map(|v| (v.to_string(), v.to_string())).collect();
            let cur = if h.display.init.is_empty() { d.init_variants[0].to_string() } else { h.display.init.clone() };
            row(ui, "Start-up", |ui| {
                if let Some(v) = combo(ui, &format!("{id}-init"), &cur, &items, &cur) {
                    h.display.init = v;
                }
            });
        }
    }
    // ESPHome's byte-wise start-up table, edited as one command per line. The draft lives in egui's temp store: a local
    // String would be lost every frame and the text could never be edited. An invalid line is shown, never stored.
    if h.display.driver == "st7701" {
        let init_id = crate::fields::sid(&(id, "esphome-init"));
        let focused = ui.ctx().memory(|m| m.has_focus(init_id));
        let mut draft: String = ui.data(|d| d.get_temp::<String>(init_id))
            .unwrap_or_else(|| hw::format_esphome_init_sequence(&h.display.esphome_init_sequence));
        if !focused {
            draft = hw::format_esphome_init_sequence(&h.display.esphome_init_sequence);
        }
        ui.label(theme::muted(ui, "ESPHome init sequence").size(11.0));
        let r = ui.add_sized(
            [(ui.available_width() - 4.0).max(120.0), 64.0],
            egui::TextEdit::multiline(&mut draft).id(init_id).desired_rows(3).font(egui::TextStyle::Monospace).hint_text("1\n0xFF 0x77 0x01"),
        );
        let mut seq = std::mem::take(&mut h.display.esphome_init_sequence);
        hw::esphome_init_editor_frame(&mut draft, &mut seq, focused, r.changed(), r.lost_focus());
        h.display.esphome_init_sequence = seq;
        if let Err(e) = hw::parse_esphome_init_sequence(&draft) {
            ui.label(theme::faint(ui, format!("Invalid line: {e}")).size(10.5));
        }
        ui.label(theme::faint(ui, "One command per line, bytes in hex or decimal, e.g. `0xFF 0x77 0x01`; blank lines ignored.").size(10.5));
        ui.data_mut(|d| d.insert_temp(init_id, draft));
    }

    // a controller that can be wired in more than one way
    if let Some(d) = hw::display_driver(&h.display.driver) {
        if d.buses.len() > 1 {
            let kinds: Vec<(hw::BusKind, String)> = d.buses.iter().filter(|k| **k != hw::BusKind::I80 || h.mcu == "esp32s3").map(|k| (*k, k.label().to_string())).collect();
            if kinds.len() > 1 {
                let cur = h.display.bus.kind();
                row(ui, "Connection", |ui| {
                    if let (Some(k), Some(m)) = (combo(ui, &format!("{id}-bus"), cur.label(), &kinds, &cur), mcu) {
                        h.display.bus = hw::default_bus(m, k);
                    }
                });
            }
        }
    }
    if matches!(h.display.bus, Bus::Qspi(_)) || matches!(&h.display.bus, Bus::Rgb16(b) if b.init_spi.is_some()) {
        row(ui, "Upside down", |ui| {
            ui.checkbox(&mut h.display.flip, "turn the picture by 180 degrees");
        });
    }
    if matches!(h.display.bus, Bus::Spi(_) | Bus::I80(_)) {
        row(ui, "Inverted", |ui| {
            ui.checkbox(&mut h.display.invert, "invert the colours (many IPS panels need it)");
        });
        row(ui, "BGR order", |ui| {
            ui.checkbox(&mut h.display.bgr, "red and blue are swapped");
        });
        row(ui, "Upside down", |ui| {
            ui.checkbox(&mut h.display.flip, "turn the picture by 180 degrees");
        });
    }

    // ---- touch ----------------------------------------------------------------------------------------------------
    let mut touch_items: Vec<(Option<String>, String)> = vec![(None, "None".to_string())];
    touch_items.extend(hw::TOUCH_DRIVERS.iter().map(|d| (Some(d.id.to_string()), d.name.to_string())));
    let cur_touch = h.touch.as_ref().map(|t| t.driver.clone());
    let touch_label = cur_touch.as_ref().and_then(|id| hw::touch_driver(id)).map(|d| d.name).unwrap_or("None");
    row(ui, "Touch driver", |ui| {
        if let Some(choice) = combo(ui, &format!("{id}-td"), touch_label, &touch_items, &cur_touch) {
            h.touch = match (choice, mcu) {
                (Some(t), Some(m)) => hw::touch_driver(&t).map(|d| hw::default_touch(m, d)),
                _ => None,
            };
        }
    });

    // ---- backlight ------------------------------------------------------------------------------------------------
    #[derive(Clone, PartialEq)]
    enum Bl {
        None,
        Gpio,
        Pwm,
        Helper,
        Controller,
    }
    let cur_bl = match &h.backlight {
        Backlight::None => Bl::None,
        Backlight::Gpio { .. } => Bl::Gpio,
        Backlight::Pwm { .. } => Bl::Pwm,
        Backlight::I2cByte { .. } => Bl::Helper,
        Backlight::Controller { .. } => Bl::Controller,
    };
    let bl_items = vec![(Bl::None, "Always on".to_string()), (Bl::Gpio, "Switched by a GPIO pin".to_string()), (Bl::Pwm, "Dimmed by PWM on a GPIO pin".to_string()), (Bl::Helper, "Helper chip over I2C".to_string()), (Bl::Controller, "Set by the display controller (AMOLED)".to_string())];
    let bl_label = bl_items.iter().find(|(b, _)| *b == cur_bl).map(|(_, l)| l.clone()).unwrap_or_default();
    row(ui, "Backlight", |ui| {
        if let Some(b) = combo(ui, &format!("{id}-bl"), &bl_label, &bl_items, &cur_bl) {
            h.backlight = match b {
                Bl::None => Backlight::None,
                Bl::Gpio => Backlight::Gpio { pin: 2, active_high: true },
                Bl::Pwm => Backlight::Pwm { pin: 2, active_high: true },
                Bl::Helper => Backlight::I2cByte { helper_addr: 0x30, full: 0, dimmest: 244, off: 245 },
                Bl::Controller => Backlight::Controller { enable_pin: -1 },
            };
        }
    });
    match &mut h.backlight {
        Backlight::Gpio { pin: p, active_high } | Backlight::Pwm { pin: p, active_high } => {
            pin_row(ui, "  Backlight pin", p, max_gpio);
            row(ui, "  Switches on", |ui| {
                ui.selectable_value(active_high, true, "high");
                ui.selectable_value(active_high, false, "low");
            });
        }
        Backlight::I2cByte { helper_addr, full, dimmest, off } => {
            row(ui, "  Helper address", |ui| {
                let mut a = *helper_addr as u32;
                ui.add_sized([70.0, 22.0], egui::DragValue::new(&mut a).range(0..=127).custom_formatter(|n, _| format!("0x{:02X}", n as u32)));
                *helper_addr = a as u8;
            });
            row(ui, "  Full / dimmest / off", |ui| {
                for v in [&mut *full, &mut *dimmest, &mut *off] {
                    let mut x = *v as u32;
                    ui.add_sized([52.0, 22.0], egui::DragValue::new(&mut x).range(0..=255));
                    *v = x as u8;
                }
            });
        }
        Backlight::Controller { enable_pin } => pin_row(ui, "  Power pin", enable_pin, max_gpio),
        Backlight::None => {}
    }

    // ---- memory ---------------------------------------------------------------------------------------------------
    let is_esp = mcu.map(|m| m.family == hw::Family::Esp32).unwrap_or(false);
    num_row(ui, "Flash", &mut h.memory.flash_mb, 1..=64, " MB");
    if is_esp {
        let ps_items: Vec<(Option<String>, String)> = vec![(None, "None".into()), (Some("quad".into()), "Quad (QSPI)".into()), (Some("octal".into()), "Octal (OPI)".into())];
        let ps_label = ps_items.iter().find(|(v, _)| *v == h.memory.psram).map(|(_, l)| l.clone()).unwrap_or_default();
        row(ui, "PSRAM", |ui| {
            let cur = h.memory.psram.clone();
            if let Some(c) = combo(ui, &format!("{id}-ps"), &ps_label, &ps_items, &cur) {
                h.memory = Memory { flash_mb: h.memory.flash_mb, psram: c };
            }
        });
    }

    // ---- pins -----------------------------------------------------------------------------------------------------
    egui::CollapsingHeader::new(theme::semibold("Pins and timing").size(12.0)).id_salt(format!("{id}-pins")).default_open(false).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        match &mut h.display.bus {
            Bus::Spi(b) => {
                ui.label(theme::faint(ui, "Display (SPI)").size(11.0));
                pin_row(ui, "SCLK", &mut b.sclk, max_gpio);
                pin_row(ui, "MOSI", &mut b.mosi, max_gpio);
                pin_row(ui, "MISO", &mut b.miso, max_gpio);
                pin_row(ui, "CS", &mut b.cs, max_gpio);
                pin_row(ui, "DC / RS", &mut b.dc, max_gpio);
                pin_row(ui, "RST", &mut b.rst, max_gpio);
                row(ui, "Clock", |ui| {
                    let mut mhz = b.freq_hz as f64 / 1e6;
                    ui.add_sized([86.0, 22.0], egui::DragValue::new(&mut mhz).range(0.1..=80.0).speed(0.5).suffix(" MHz").max_decimals(1));
                    b.freq_hz = (mhz * 1e6).round() as u32;
                });
                if matches!(mcu.map(|m| m.family), Some(hw::Family::Rp2040)) {
                    row(ui, "SPI port", |ui| {
                        ui.selectable_value(&mut b.host, 0, "SPI0");
                        ui.selectable_value(&mut b.host, 1, "SPI1");
                    });
                }
            }
            Bus::Qspi(b) => {
                ui.label(theme::faint(ui, "Display (QSPI)").size(11.0));
                pin_row(ui, "CS", &mut b.cs, max_gpio);
                pin_row(ui, "SCLK", &mut b.sclk, max_gpio);
                for (i, p) in b.data.iter_mut().enumerate() {
                    pin_row(ui, &format!("D{i}"), p, max_gpio);
                }
                pin_row(ui, "RST", &mut b.rst, max_gpio);
            }
            Bus::I80(b) => {
                ui.label(theme::faint(ui, format!("Display (8080 parallel, {} data lines)", b.data.len())).size(11.0));
                pin_row(ui, "WR", &mut b.wr, max_gpio);
                pin_row(ui, "RD", &mut b.rd, max_gpio);
                pin_row(ui, "DC / RS", &mut b.dc, max_gpio);
                pin_row(ui, "CS", &mut b.cs, max_gpio);
                pin_row(ui, "RST", &mut b.rst, max_gpio);
                ui.label(theme::muted(ui, "Data pins").size(11.0));
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                    for (i, p) in b.data.iter_mut().enumerate() {
                        ui.label(theme::faint(ui, &format!("D{i}")).size(10.5));
                        pin(ui, p, max_gpio);
                    }
                });
                row(ui, "Bus width", |ui| {
                    let mut wide = b.data.len() == 16;
                    ui.selectable_value(&mut wide, false, "8 bit");
                    ui.selectable_value(&mut wide, true, "16 bit");
                    if wide != (b.data.len() == 16) {
                        b.data.resize(if wide { 16 } else { 8 }, -1);
                    }
                });
                row(ui, "Clock", |ui| {
                    let mut mhz = b.freq_hz as f64 / 1e6;
                    ui.add_sized([86.0, 22.0], egui::DragValue::new(&mut mhz).range(0.1..=40.0).speed(0.5).suffix(" MHz").max_decimals(1));
                    b.freq_hz = (mhz * 1e6).round() as u32;
                });
            }
            Bus::Rgb16(b) => {
                ui.label(theme::faint(ui, "Display (RGB parallel)").size(11.0));
                pin_row(ui, "DE", &mut b.de, max_gpio);
                pin_row(ui, "VSYNC", &mut b.vsync, max_gpio);
                pin_row(ui, "HSYNC", &mut b.hsync, max_gpio);
                pin_row(ui, "PCLK", &mut b.pclk, max_gpio);
                ui.label(theme::muted(ui, "Data pins").size(11.0));
                let names: Vec<String> = (0..5).map(|i| format!("B{i}")).chain((0..6).map(|i| format!("G{i}"))).chain((0..5).map(|i| format!("R{i}"))).collect();
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                    for (i, p) in b.data.iter_mut().enumerate() {
                        ui.label(theme::faint(ui, &names[i]).size(10.5));
                        pin(ui, p, max_gpio);
                    }
                });
                row(ui, "Pixel clock", |ui| {
                    let mut mhz = b.pclk_hz as f64 / 1e6;
                    ui.add_sized([86.0, 22.0], egui::DragValue::new(&mut mhz).range(1.0..=80.0).speed(0.5).suffix(" MHz").max_decimals(1));
                    b.pclk_hz = (mhz * 1e6).round() as u32;
                });
                num_row(ui, "HSYNC pulse", &mut b.hsync_pulse, 0..=255, "");
                num_row(ui, "HSYNC back", &mut b.hsync_back, 0..=255, "");
                num_row(ui, "HSYNC front", &mut b.hsync_front, 0..=255, "");
                num_row(ui, "VSYNC pulse", &mut b.vsync_pulse, 0..=255, "");
                num_row(ui, "VSYNC back", &mut b.vsync_back, 0..=255, "");
                num_row(ui, "VSYNC front", &mut b.vsync_front, 0..=255, "");
                row(ui, "Pixel clock edge", |ui| {
                    ui.selectable_value(&mut b.pclk_active_neg, true, "falling");
                    ui.selectable_value(&mut b.pclk_active_neg, false, "rising");
                });
                if let Some(sp) = &mut b.init_spi {
                    ui.label(theme::faint(ui, "Set-up over 3-wire SPI").size(11.0));
                    pin_row(ui, "SPI CS", &mut sp.cs, max_gpio);
                    pin_row(ui, "SPI SCLK", &mut sp.sclk, max_gpio);
                    pin_row(ui, "SPI MOSI", &mut sp.mosi, max_gpio);
                }
            }
        }
        if matches!(h.display.bus, Bus::Spi(_) | Bus::I80(_)) {
            num_row(ui, "Gap X", &mut h.display.gap_x, 0..=480, " px");
            num_row(ui, "Gap Y", &mut h.display.gap_y, 0..=480, " px");
        }
        if let Some(t) = &mut h.touch {
            ui.add_space(4.0);
            ui.label(theme::faint(ui, "Touch controller").size(11.0));
            match &mut t.bus {
                TouchBus::I2c { sda, scl, freq_hz, addr, .. } => {
                    pin_row(ui, "SDA", sda, max_gpio);
                    pin_row(ui, "SCL", scl, max_gpio);
                    row(ui, "I2C address", |ui| {
                        let mut a = *addr as u32;
                        ui.add_sized([70.0, 22.0], egui::DragValue::new(&mut a).range(0..=127).custom_formatter(|n, _| format!("0x{:02X}", n as u32)));
                        *addr = a as u8;
                    });
                    row(ui, "I2C speed", |ui| {
                        let mut khz = *freq_hz / 1000;
                        ui.add_sized([86.0, 22.0], egui::DragValue::new(&mut khz).range(50..=1000).suffix(" kHz"));
                        *freq_hz = khz * 1000;
                    });
                }
                TouchBus::Spi { cs, freq_hz } => {
                    pin_row(ui, "CS", cs, max_gpio);
                    row(ui, "SPI speed", |ui| {
                        let mut khz = *freq_hz / 1000;
                        ui.add_sized([86.0, 22.0], egui::DragValue::new(&mut khz).range(100..=20000).suffix(" kHz"));
                        *freq_hz = khz * 1000;
                    });
                }
            }
            pin_row(ui, "Interrupt", &mut t.int_pin, max_gpio);
            #[derive(Clone, PartialEq)]
            enum Rs {
                None,
                Pin,
                Helper,
                Expander,
            }
            let cur = match &t.reset {
                TouchReset::None => Rs::None,
                TouchReset::Pin { .. } => Rs::Pin,
                TouchReset::I2cByte { .. } => Rs::Helper,
                TouchReset::Pca9557 { .. } => Rs::Expander,
            };
            let items = vec![
                (Rs::None, "No reset line".to_string()),
                (Rs::Pin, "GPIO pin".to_string()),
                (Rs::Helper, "Helper chip over I2C".to_string()),
                (Rs::Expander, "PCA9557 I/O expander".to_string()),
            ];
            let label = items.iter().find(|(r, _)| *r == cur).map(|(_, l)| l.clone()).unwrap_or_default();
            row(ui, "Reset", |ui| {
                if let Some(r) = combo(ui, &format!("{id}-rst"), &label, &items, &cur) {
                    t.reset = match r {
                        Rs::None => TouchReset::None,
                        Rs::Pin => TouchReset::Pin { pin: -1 },
                        Rs::Helper => TouchReset::I2cByte { helper_addr: 0x30, value: 250, int_pin: t.int_pin },
                        Rs::Expander => TouchReset::Pca9557 { addr: 0x18, reset_io: 0, int_io: 1 },
                    };
                }
            });
            match &mut t.reset {
                TouchReset::Pin { pin: p } => pin_row(ui, "  Reset pin", p, max_gpio),
                TouchReset::I2cByte { helper_addr, value, int_pin } => {
                    row(ui, "  Helper address", |ui| {
                        let mut a = *helper_addr as u32;
                        ui.add_sized([70.0, 22.0], egui::DragValue::new(&mut a).range(0..=127).custom_formatter(|n, _| format!("0x{:02X}", n as u32)));
                        *helper_addr = a as u8;
                    });
                    row(ui, "  Reset byte", |ui| {
                        let mut x = *value as u32;
                        ui.add_sized([52.0, 22.0], egui::DragValue::new(&mut x).range(0..=255));
                        *value = x as u8;
                    });
                    pin_row(ui, "  Held-low pin", int_pin, max_gpio);
                }
                TouchReset::Pca9557 { addr, reset_io, int_io } => {
                    row(ui, "  Expander address", |ui| {
                        let mut a = *addr as u32;
                        ui.add_sized([70.0, 22.0], egui::DragValue::new(&mut a).range(0..=127).custom_formatter(|n, _| format!("0x{:02X}", n as u32)));
                        *addr = a as u8;
                    });
                    row(ui, "  Reset / int pin", |ui| {
                        for v in [&mut *reset_io, &mut *int_io] {
                            let mut x = *v as u32;
                            ui.add_sized([52.0, 22.0], egui::DragValue::new(&mut x).range(0..=7));
                            *v = x as u8;
                        }
                    });
                }
                TouchReset::None => {}
            }
            // axes
            ui.add_space(2.0);
            row(ui, "Axes", |ui| {
                ui.checkbox(&mut t.swap_xy, "swap X and Y");
            });
            row(ui, "", |ui| {
                ui.checkbox(&mut t.mirror_x, "mirror X");
                ui.checkbox(&mut t.mirror_y, "mirror Y");
            });
            if let Some(cal) = &mut t.calibration {
                row(ui, "Calibration", |ui| {
                    for v in cal.iter_mut() {
                        let mut x = *v as u32;
                        ui.add_sized([46.0, 22.0], egui::DragValue::new(&mut x).range(0..=4095));
                        *v = x as u16;
                    }
                });
            }
        }
    });

    // ---- what can be generated ------------------------------------------------------------------------------------
    ui.add_space(2.0);
    status(ui, h);
    out
}

/// One line saying which starter projects this hardware can make, or why none.
pub fn status(ui: &mut Ui, h: &Hw) {
    let p = pal(ui);
    let avail = board_project::available(h);
    if avail.is_empty() {
        let why = Framework::ALL.iter().filter_map(|&f| board_project::supported(h, f).err().map(|e| format!("{}: {e}", f.label()))).collect::<Vec<_>>().join("\n");
        ui.add(egui::Label::new(egui::RichText::new(format!("No starter project for this hardware yet.\n{why}")).size(11.0).color(p.warn)).wrap());
    } else {
        let names: Vec<&str> = avail.iter().map(|f| f.label()).collect();
        ui.add(egui::Label::new(egui::RichText::new(format!("Starter projects: {}", names.join(", "))).size(11.0).color(p.ok)).wrap());
    }
}
