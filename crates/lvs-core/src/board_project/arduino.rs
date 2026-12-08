//! Arduino flavors: LovyanGFX (ESP32 RGB panels and anything else it knows) and TFT_eSPI (SPI controllers LovyanGFX
//! does not have, e.g. the ILI9225, on any chip TFT_eSPI supports, including the Raspberry Pi Pico).
//!
//! The skeleton (`hw_templates/arduino/`) holds the shared files; the TFT_eSPI flavor overlays its own `display.cpp`
//! (`hw_templates/arduino-tft_espi/`). This file generates the library-specific pieces: the LovyanGFX device class
//! (`lgfx_config.h`) or TFT_eSPI's `User_Setup.h`, the power-up / backlight code, and the README values that depend on
//! the microcontroller (which board package to install, which Tools settings to choose).

use super::{check_helper_bus, pins_header, touch_transform_code, Built, Ctx};
use crate::codegen::GeneratedFile;
use crate::hw::*;

/// The LovyanGFX release the starter projects were compile-checked with.
pub const LOVYAN_VERSION: &str = "1.3.1";
/// The TFT_eSPI release the starter projects were compile-checked with.
pub const TFT_ESPI_VERSION: &str = "2.5.43";
/// The "GFX Library for Arduino" release the starter projects were compile-checked with.
pub const ARDUINO_GFX_VERSION: &str = "1.7.0";

/// Touch controllers the Arduino_GFX flavor reads itself (over I2C, no library): the FocalTech / Hynitron register
/// layout (FT6236, FT3168, CST816, CST826) and the GT911.
fn gfx_touch_ok(id: &str) -> bool {
    matches!(id, "gt911" | "ft6236" | "cst816")
}

/// The library a starter project would use for this hardware, or why none can.
pub(super) fn check(hw: &Hw) -> Result<Library, String> {
    check_helper_bus(hw)?;
    let dd = display_driver(&hw.display.driver).ok_or("unknown display driver")?;
    let td = match &hw.touch {
        Some(t) => Some(touch_driver(&t.driver).ok_or("unknown touch driver")?),
        None => None,
    };
    // LovyanGFX: RGB panels, and SPI panels on the ESP32 family (the Pico's SPI goes through TFT_eSPI, which is what was checked there)
    let spi_on_pico = matches!(hw.display.bus, Bus::Spi(_)) && mcu(&hw.mcu).map(|m| m.family == Family::Rp2040).unwrap_or(false);
    let lovyan_ok = dd.lovyan.is_some() && td.map(|t| t.lovyan.is_some()).unwrap_or(true) && !spi_on_pico;
    if lovyan_ok {
        if let Bus::Rgb16(_) = &hw.display.bus {
            if hw.mcu != "esp32s3" {
                return Err("the RGB panel interface needs an ESP32-S3".into());
            }
        }
        if let Bus::I80(_) = &hw.display.bus {
            if hw.mcu != "esp32s3" {
                return Err("the 8080 parallel interface needs an ESP32-S3".into());
            }
        }
        if matches!(hw.touch.as_ref().map(|t| &t.bus), Some(TouchBus::Spi { .. })) {
            return Err("SPI touch controllers are only implemented for TFT_eSPI starter projects (Raspberry Pi Pico) so far".into());
        }
        return Ok(Library::LovyanGfx);
    }
    if dd.arduino_gfx.is_some() && td.map(|t| gfx_touch_ok(t.id)).unwrap_or(true) {
        if hw.mcu != "esp32s3" {
            return Err(format!("{} with the GFX Library for Arduino needs an ESP32-S3", dd.name));
        }
        if let Some(t) = &hw.touch {
            if !matches!(t.bus, TouchBus::I2c { .. }) {
                return Err("only I2C touch controllers are implemented for the GFX Library flavor".into());
            }
            if !matches!(t.reset, TouchReset::None | TouchReset::Pin { .. }) {
                return Err("the touch reset through a helper chip or an I/O expander is not implemented for the GFX Library flavor".into());
            }
        }
        if matches!(hw.backlight, Backlight::I2cByte { .. }) {
            return Err("a backlight behind an I2C helper chip is not implemented for the GFX Library flavor".into());
        }
        return Ok(Library::ArduinoGfx);
    }
    let tft_ok = dd.tft_espi.is_some() && td.map(|t| t.tft_espi.is_some()).unwrap_or(true);
    if tft_ok {
        if hw.mcu == "esp32c6" {
            return Err("TFT_eSPI does not support the ESP32-C6 (LovyanGFX does, but it has no driver for this display)".into());
        }
        if !matches!(hw.display.bus, Bus::Spi(_)) {
            return Err("TFT_eSPI starter projects only support SPI displays".into());
        }
        if let Some(t) = &hw.touch {
            if !matches!(t.bus, TouchBus::Spi { .. }) {
                return Err("only SPI touch controllers (XPT2046) are implemented for TFT_eSPI starter projects".into());
            }
        }
        if matches!(hw.backlight, Backlight::I2cByte { .. }) {
            return Err("a backlight behind an I2C helper chip is not implemented for TFT_eSPI starter projects yet".into());
        }
        return Ok(Library::TftEspi);
    }
    Err(format!("no supported library drives {}{}", dd.name, td.map(|t| format!(" together with {}", t.name)).unwrap_or_default()))
}

fn flash_label(mb: u32) -> String {
    format!("{mb}MB ({}Mb)", mb * 8)
}

pub(super) fn build(ctx: &Ctx) -> Result<Built, String> {
    let hw = ctx.hw;
    let lib = check(hw)?;
    let mut b = match lib {
        Library::LovyanGfx => build_lovyan(ctx)?,
        Library::TftEspi => build_tft_espi(ctx)?,
        Library::ArduinoGfx => build_arduino_gfx(ctx)?,
        Library::EspLcd => return Err("esp_lcd is not an Arduino library".into()),
    };
    b.vars.extend(readme_values(ctx, lib));
    b.vars.push(("LV_CONF_OPTIONS".to_string(), lv_conf_options(ctx)));
    Ok(b)
}

/// The `lv_conf.h` switches: a base set for the chip plus whatever the UI needs.
fn lv_conf_options(ctx: &Ctx) -> String {
    let mut opts: Vec<String> = vec!["LV_USE_OBSERVER".into()];
    let fonts: &[u32] = match ctx.mcu.family {
        Family::Esp32 => &[12, 16, 18, 20, 22, 24, 28, 32, 36, 40, 48],
        Family::Rp2040 => &[12, 16, 20],
    };
    if ctx.mcu.family == Family::Esp32 {
        opts.push("LV_USE_QRCODE".into());
        opts.push("LV_USE_TINY_TTF".into());
    }
    opts.extend(fonts.iter().map(|f| format!("LV_FONT_MONTSERRAT_{f}")));
    opts.extend(crate::codegen::required_options(ctx.project));
    opts.sort();
    opts.dedup();
    opts.iter().map(|o| format!("#define {o} 1\n")).collect()
}

/// README text that depends on the microcontroller and the library.
fn readme_values(ctx: &Ctx, lib: Library) -> Vec<(String, String)> {
    let hw = ctx.hw;
    let m = ctx.mcu;
    let mut v = vec![];
    // step 1: the board package
    let core = match &m.arduino_core_url {
        Some(url) => format!(
            "Open *File > Preferences* and add this line to *Additional boards manager URLs*:\n   `{url}`\n   Then open *Tools > Board > Boards Manager*, search for **pico** and install **{}** (version {} was used to check this project).",
            m.arduino_core_name, m.arduino_core_version
        ),
        None => format!("Add the boards: *Tools > Board > Boards Manager*, search for **esp32** and install **{}**, version **{}** (the version this project was compile-checked with).", m.arduino_core_name, m.arduino_core_version),
    };
    v.push(("ARDUINO_CORE_STEP".to_string(), core));
    // step 2: libraries and where the configuration files go
    let libs = match lib {
        Library::LovyanGfx => format!(
            "   * **lvgl** version **{}.0** (newer versions may not match the exported UI)\n   * **LovyanGFX** version **{LOVYAN_VERSION}** (draws on the screen{})\n\n   Then **copy the file `lv_conf.h` from this folder into your Arduino `libraries` folder** (the folder that\n   contains the `lvgl` folder). It is:",
            super::STARTER_LVGL,
            if hw.touch.is_some() { " and reads the touch panel" } else { "" }
        ),
        Library::ArduinoGfx => format!(
            "   * **lvgl** version **{}.0** (newer versions may not match the exported UI)\n   * **GFX Library for Arduino** by Moon On Our Nation, version **{ARDUINO_GFX_VERSION}** (draws on the screen; the touch panel is read directly)\n\n   Then **copy the file `lv_conf.h` from this folder into your Arduino `libraries` folder** (the folder that\n   contains the `lvgl` folder). It is:",
            super::STARTER_LVGL
        ),
        _ => format!(
            "   * **lvgl** version **{}.0** (newer versions may not match the exported UI)\n   * **TFT_eSPI** by Bodmer, version **{TFT_ESPI_VERSION}** (draws on the screen)\n\n   Then **copy the file `lv_conf.h` from this folder into your Arduino `libraries` folder** (the folder that\n   contains the `lvgl` folder), and **copy `User_Setup.h` from this folder into `libraries/TFT_eSPI/`**, replacing\n   the file of the same name (it tells TFT_eSPI which display you have and how it is wired). Your `libraries` folder is:",
            super::STARTER_LVGL
        ),
    };
    v.push(("ARDUINO_LIB_STEPS".to_string(), libs));
    v.push(("ARDUINO_EXTRA_TREE".to_string(), if lib == Library::TftEspi { "├── User_Setup.h            TFT_eSPI settings (display type and wiring): copy it to libraries/TFT_eSPI/ (step 2)\n".to_string() } else { String::new() }));
    v.push(("PINS_FILE".to_string(), if lib == Library::TftEspi { "User_Setup.h".to_string() } else { "src/display/board_pins.h".to_string() }));
    v.push(("PINS_TREE".to_string(), if lib == Library::TftEspi { String::new() } else { "│   │   └── board_pins.h    the wiring and timing of the screen, in one place\n".to_string() }));
    // Tools settings
    let mut rows = vec![("Board".to_string(), m.arduino_board.to_string())];
    match m.family {
        Family::Esp32 => {
            rows.push(("Flash Size".to_string(), flash_label(hw.memory.flash_mb)));
            if m.arduino_psram_menu {
                rows.push((
                    "PSRAM".to_string(),
                    match hw.memory.psram.as_deref() {
                        Some("octal") => "OPI PSRAM".to_string(),
                        Some("quad") => "QSPI PSRAM".to_string(),
                        _ => "Disabled".to_string(),
                    },
                ));
            }
            rows.push(("Flash Mode".to_string(), "QIO 80MHz".to_string()));
            rows.push(("CPU Frequency".to_string(), format!("{}MHz (WiFi)", m.cpu_mhz)));
            if m.arduino_usb_cdc_on_boot || hw.native_usb {
                rows.push(("USB CDC On Boot".to_string(), "Enabled".to_string()));
            }
            rows.push(("Partition Scheme".to_string(), "Huge APP (3MB No OTA/1MB SPIFFS)".to_string()));
        }
        Family::Rp2040 => {
            rows.push(("Flash Size".to_string(), format!("{}MB (no FS)", hw.memory.flash_mb)));
        }
    }
    rows.push(("Port".to_string(), "the board's serial port".to_string()));
    let mut t = String::from("   | Setting | Value |\n   |---|---|\n");
    for (k, val) in rows {
        let val = if k == "Port" { val } else { format!("**{val}**") };
        t.push_str(&format!("   | {k} | {val} |\n"));
    }
    v.push(("ARDUINO_SETTINGS".to_string(), t));
    v.push((
        "ARDUINO_USB_NOTE".to_string(),
        match m.family {
            Family::Esp32 if m.arduino_usb_cdc_on_boot || hw.native_usb => "Connect the board with a USB cable and press **Upload**. If no port shows up, hold **BOOT**, press **RESET**, release **BOOT**, and choose the port that appears. (*USB CDC On Boot* must be *Enabled*, or the Serial Monitor stays empty.)".to_string(),
            Family::Esp32 => "Connect the board with a USB cable and press **Upload**. If no port shows up, you may need the USB driver for the board's USB chip (often CH340 or CP210x).".to_string(),
            Family::Rp2040 => "Hold the **BOOTSEL** button on the Pico while plugging it in, then press **Upload**; the Pico shows up as a drive for the first upload and as a serial port afterwards.".to_string(),
        },
    ));
    v
}

// ---------------------------------------------------------------------------------------------
// LovyanGFX
// ---------------------------------------------------------------------------------------------

fn build_lovyan(ctx: &Ctx) -> Result<Built, String> {
    let hw = ctx.hw;
    let mut vars = vec![];

    // ---- LovyanGFX device -----------------------------------------------------------------------------------------
    let dd = display_driver(&hw.display.driver).ok_or("display driver")?;
    let panel_class = dd.lovyan.ok_or("display driver")?;
    let touch_class = match &hw.touch {
        Some(t) => Some(touch_driver(&t.driver).and_then(|d| d.lovyan).ok_or("touch driver")?),
        None => None,
    };
    let i2c = matches!(hw.touch.as_ref().map(|t| &t.bus), Some(TouchBus::I2c { .. }));
    let mut g = String::new();
    g.push_str("// LovyanGFX device for the display and touch controller. Generated by LV Studio from the board's hardware\n// description; the wiring and timing come from board_pins.h.\n#pragma once\n\n#define LGFX_USE_V1\n#include <LovyanGFX.hpp>\n");
    if let Bus::Rgb16(_) = &hw.display.bus {
        g.push_str("#include <lgfx/v1/platforms/esp32s3/Panel_RGB.hpp>\n#include <lgfx/v1/platforms/esp32s3/Bus_RGB.hpp>\n");
    }
    if i2c {
        g.push_str("#include <driver/i2c.h>\n");
    }
    g.push_str("\n#include \"board_pins.h\"\n\n");
    let bus_class = match &hw.display.bus {
        Bus::Rgb16(_) => "Bus_RGB",
        Bus::Spi(_) => "Bus_SPI",
        Bus::I80(b) if b.data.len() == 8 => "Bus_Parallel8",
        Bus::I80(_) => "Bus_Parallel16",
        Bus::Qspi(_) => return Err("QSPI displays use the GFX Library for Arduino".into()),
    };
    g.push_str(&format!("class LGFX : public lgfx::LGFX_Device {{\npublic:\n    lgfx::{bus_class} _bus_instance;\n    lgfx::{panel_class} _panel_instance;\n"));
    if let Some(tc) = touch_class {
        g.push_str(&format!("    lgfx::{tc} _touch_instance;\n"));
    }
    g.push_str("\n    LGFX(void) {\n");
    match &hw.display.bus {
        Bus::Rgb16(_) => {
            g.push_str("        {\n            auto cfg = _panel_instance.config();\n            cfg.memory_width = DISPLAY_WIDTH;\n            cfg.memory_height = DISPLAY_HEIGHT;\n            cfg.panel_width = DISPLAY_WIDTH;\n            cfg.panel_height = DISPLAY_HEIGHT;\n            cfg.offset_x = 0;\n            cfg.offset_y = 0;\n            _panel_instance.config(cfg);\n        }\n        {\n            auto cfg = _panel_instance.config_detail();\n            cfg.use_psram = 1; // frame buffer in PSRAM\n            _panel_instance.config_detail(cfg);\n        }\n        {\n            auto cfg = _bus_instance.config();\n            cfg.panel = &_panel_instance;\n");
            for i in 0..16 {
                g.push_str(&format!("            cfg.pin_d{i} = LCD_PIN_D{i};\n"));
            }
            g.push_str("            cfg.pin_henable = LCD_PIN_DE;\n            cfg.pin_vsync = LCD_PIN_VSYNC;\n            cfg.pin_hsync = LCD_PIN_HSYNC;\n            cfg.pin_pclk = LCD_PIN_PCLK;\n            cfg.freq_write = LCD_PIXEL_CLOCK_HZ;\n            cfg.hsync_polarity = 0;\n            cfg.hsync_front_porch = LCD_HSYNC_FRONT;\n            cfg.hsync_pulse_width = LCD_HSYNC_PULSE;\n            cfg.hsync_back_porch = LCD_HSYNC_BACK;\n            cfg.vsync_polarity = 0;\n            cfg.vsync_front_porch = LCD_VSYNC_FRONT;\n            cfg.vsync_pulse_width = LCD_VSYNC_PULSE;\n            cfg.vsync_back_porch = LCD_VSYNC_BACK;\n            cfg.pclk_active_neg = LCD_PCLK_ACTIVE_NEG;\n            cfg.pclk_idle_high = LCD_PCLK_IDLE_HIGH;\n            cfg.de_idle_high = LCD_DE_IDLE_HIGH;\n            _bus_instance.config(cfg);\n        }\n        _panel_instance.setBus(&_bus_instance);\n");
        }
        Bus::Qspi(_) => return Err("QSPI displays use the GFX Library for Arduino".into()),
        Bus::I80(b) => {
            let (pw, ph) = (hw.display.width.min(hw.display.height), hw.display.width.max(hw.display.height));
            g.push_str("        {\n            auto cfg = _bus_instance.config();\n            cfg.freq_write = LCD_BUS_HZ;\n            cfg.pin_wr = LCD_PIN_WR;\n            cfg.pin_rd = LCD_PIN_RD;\n            cfg.pin_rs = LCD_PIN_DC;\n");
            for i in 0..b.data.len() {
                g.push_str(&format!("            cfg.pin_d{i} = LCD_PIN_D{i};\n"));
            }
            g.push_str("            _bus_instance.config(cfg);\n            _panel_instance.setBus(&_bus_instance);\n        }\n");
            g.push_str(&format!(
                "        {{\n            auto cfg = _panel_instance.config();\n            cfg.pin_cs = LCD_PIN_CS;\n            cfg.pin_rst = LCD_PIN_RST;\n            cfg.pin_busy = -1;\n            cfg.panel_width = {pw};\n            cfg.panel_height = {ph};\n            cfg.offset_x = LCD_GAP_X;\n            cfg.offset_y = LCD_GAP_Y;\n            cfg.readable = (LCD_PIN_RD >= 0);\n            cfg.invert = LCD_INVERT;\n            cfg.rgb_order = LCD_BGR;\n            cfg.dlen_16bit = {};\n            cfg.bus_shared = false;\n            _panel_instance.config(cfg);\n        }}\n",
                b.data.len() == 16
            ));
        }
        Bus::Spi(_) => {
            // the controller's own (portrait) size; a landscape project turns the display with setRotation
            let (pw, ph) = (hw.display.width.min(hw.display.height), hw.display.width.max(hw.display.height));
            g.push_str("        {\n            auto cfg = _bus_instance.config();\n            cfg.spi_host = (spi_host_device_t)(SPI2_HOST + LCD_SPI_HOST);\n            cfg.spi_mode = 0;\n            cfg.freq_write = LCD_SPI_HZ;\n            cfg.freq_read = 16000000;\n            cfg.spi_3wire = (LCD_PIN_MISO < 0); // no MISO wire: reading goes over MOSI\n            cfg.use_lock = true;\n            cfg.dma_channel = SPI_DMA_CH_AUTO;\n            cfg.pin_sclk = LCD_PIN_SCLK;\n            cfg.pin_mosi = LCD_PIN_MOSI;\n            cfg.pin_miso = LCD_PIN_MISO;\n            cfg.pin_dc = LCD_PIN_DC;\n            _bus_instance.config(cfg);\n            _panel_instance.setBus(&_bus_instance);\n        }\n");
            g.push_str(&format!("        {{\n            auto cfg = _panel_instance.config();\n            cfg.pin_cs = LCD_PIN_CS;\n            cfg.pin_rst = LCD_PIN_RST;\n            cfg.pin_busy = -1;\n            cfg.panel_width = {pw};\n            cfg.panel_height = {ph};\n            cfg.offset_x = LCD_GAP_X;\n            cfg.offset_y = LCD_GAP_Y;\n            cfg.readable = false;\n            cfg.invert = LCD_INVERT;\n            cfg.rgb_order = LCD_BGR;\n            cfg.bus_shared = false;\n            _panel_instance.config(cfg);\n        }}\n"));
        }
    }
    if let Some(t) = &hw.touch {
        let TouchBus::I2c { .. } = &t.bus else { return Err("only I2C touch controllers are generated for LovyanGFX so far".into()) };
        let rst = if let TouchReset::Pin { .. } = t.reset { "TOUCH_PIN_RST" } else { "-1" };
        // with a coordinate conversion the glue reads the controller's raw values: LovyanGFX must not rescale them
        let (xmax, ymax) = if t.needs_transform() { ("TOUCH_RAW_X_MAX", "TOUCH_RAW_Y_MAX") } else { ("DISPLAY_WIDTH", "DISPLAY_HEIGHT") };
        g.push_str(&format!(
            "        {{\n            auto cfg = _touch_instance.config();\n            cfg.x_min = 0;\n            cfg.x_max = {xmax};\n            cfg.y_min = 0;\n            cfg.y_max = {ymax};\n            cfg.pin_int = -1; // the interrupt pin is not needed: LVGL polls\n            cfg.bus_shared = false;\n            cfg.offset_rotation = 0;\n            cfg.i2c_port = I2C_PORT;\n            cfg.pin_sda = I2C_PIN_SDA;\n            cfg.pin_scl = I2C_PIN_SCL;\n            cfg.pin_rst = {rst};\n            cfg.freq = I2C_SPEED_HZ;\n            cfg.i2c_addr = TOUCH_I2C_ADDR;\n            _touch_instance.config(cfg);\n            _panel_instance.setTouch(&_touch_instance);\n        }}\n"
        ));
    }
    g.push_str("        setPanel(&_panel_instance);\n    }\n};\n");

    // ---- display.cpp blocks ---------------------------------------------------------------------------------------
    let helper = !hw.helper_chips().is_empty();
    let mut inc = String::new();
    if i2c {
        inc.push_str("#include <Wire.h>\n");
    }
    vars.push(("HW_INCLUDES".to_string(), inc));

    let mut b = String::new();
    if helper {
        b.push_str("static bool helper_send(uint8_t value)\n{\n    Wire.beginTransmission(HELPER_I2C_ADDR);\n    Wire.write(value);\n    return Wire.endTransmission() == 0;\n}\n\n");
    }
    if matches!(&hw.touch, Some(TouchHw { reset: TouchReset::Pca9557 { .. }, .. })) {
        b.push_str("// PCA9557 I/O expander: register 1 = output levels, register 3 = configuration (a 1 makes the pin an input)\nstatic void expander_write(uint8_t reg, uint8_t value)\n{\n    Wire.beginTransmission(EXPANDER_I2C_ADDR);\n    Wire.write(reg);\n    Wire.write(value);\n    Wire.endTransmission();\n}\n\n");
    }
    if matches!(&hw.touch, Some(TouchHw { reset: TouchReset::I2cByte { .. }, .. })) {
        b.push_str("static bool i2c_present(uint8_t addr)\n{\n    Wire.beginTransmission(addr);\n    return Wire.endTransmission() == 0;\n}\n\n");
    }
    b.push_str("// ---- backlight ---------------------------------------------------------------------------------------------\n\nvoid display_set_backlight(uint8_t percent)\n{\n");
    backlight_body(&mut b, &hw.backlight);
    b.push_str("}\n\n// ---- power-up: bus, backlight, touch reset ----------------------------------------------------------------\n\nstatic void power_up()\n{\n");
    if let Backlight::Gpio { .. } | Backlight::Pwm { .. } = &hw.backlight {
        b.push_str("    pinMode(BACKLIGHT_PIN, OUTPUT);\n");
    }
    if i2c {
        b.push_str("    Wire.begin(I2C_PIN_SDA, I2C_PIN_SCL, I2C_SPEED_HZ);\n    delay(50);\n");
    }
    if matches!(&hw.touch, Some(TouchHw { reset: TouchReset::I2cByte { .. }, .. })) {
        b.push_str(
            "    // Wake the touch controller through the helper chip. If the chip or the controller does not answer yet,\n    // reset it again.\n    for (int attempt = 0; attempt < 20; attempt++) {\n        if (i2c_present(HELPER_I2C_ADDR) && i2c_present(TOUCH_I2C_ADDR)) {\n            break;\n        }\n        helper_send(HELPER_TOUCH_RESET_VALUE);\n        if (HELPER_TOUCH_RESET_INT_PIN >= 0) {\n            // the interrupt pin low while the controller starts selects its I2C address\n            pinMode(HELPER_TOUCH_RESET_INT_PIN, OUTPUT);\n            digitalWrite(HELPER_TOUCH_RESET_INT_PIN, LOW);\n            delay(120);\n            pinMode(HELPER_TOUCH_RESET_INT_PIN, INPUT);\n        }\n        delay(100);\n    }\n",
        );
    }
    if matches!(&hw.touch, Some(TouchHw { reset: TouchReset::Pca9557 { .. }, .. })) {
        b.push_str(
            "    // Reset the touch controller through the I/O expander (the controller's reset pin is one of its outputs).\n    expander_write(3, 0x00); // configuration: every pin is an output\n    expander_write(1, 0x00); // everything low\n    delay(20);\n    expander_write(1, 1 << EXPANDER_TOUCH_RESET_IO); // release the reset\n    delay(100);\n    expander_write(3, 1 << EXPANDER_TOUCH_INT_IO); // the interrupt pin becomes an input\n",
        );
    }
    b.push_str("    display_set_backlight(100);\n}\n\n");
    if hw.touch.is_some() {
        let read = if hw.touch.as_ref().map(|t| t.needs_transform()).unwrap_or(false) {
            format!(
                "    uint16_t raw_x, raw_y;\n    if (gfx.getTouchRaw(&raw_x, &raw_y)) {{\n        int32_t x = raw_x;\n        int32_t y = raw_y;\n{}        data->point.x = x;\n        data->point.y = y;\n        data->state = LV_INDEV_STATE_PRESSED;\n    }} else {{\n        data->state = LV_INDEV_STATE_RELEASED;\n    }}\n",
                touch_transform_code(hw, "        ")
            )
        } else {
            "    uint16_t x, y;\n    if (gfx.getTouch(&x, &y)) {\n        data->point.x = x;\n        data->point.y = y;\n        data->state = LV_INDEV_STATE_PRESSED;\n    } else {\n        data->state = LV_INDEV_STATE_RELEASED;\n    }\n".to_string()
        };
        b.push_str(&format!(
            "// ---- touch -------------------------------------------------------------------------------------------------\n\nstatic void touch_read_cb(lv_indev_t *, lv_indev_data_t *data)\n{{\n{read}}}\n\nstatic void touch_add()\n{{\n    lv_indev_t *touch = lv_indev_create();\n    lv_indev_set_type(touch, LV_INDEV_TYPE_POINTER);\n    lv_indev_set_read_cb(touch, touch_read_cb);\n}}\n",
        ));
    } else {
        b.push_str("// ---- touch: this board has none ----------------------------------------------------------------------------\n\nstatic void touch_add() {}\n");
    }
    vars.push(("HW_BODY".to_string(), b));
    // a landscape SPI / 8080 display is the controller's portrait memory turned sideways; "flipped" adds 180 degrees
    let landscape = matches!(hw.display.bus, Bus::Spi(_) | Bus::I80(_)) && hw.display.width > hw.display.height;
    // LCD_FLIP (board_pins.h) turns the picture by another 180 degrees
    let rotation = if matches!(hw.display.bus, Bus::Rgb16(_)) { "0".to_string() } else { format!("{} + (LCD_FLIP ? 2 : 0)", landscape as u32) };
    vars.push(("ROTATION".to_string(), rotation));

    let files = vec![
        GeneratedFile { path: "src/display/board_pins.h".into(), content: pins_header(hw).into_bytes(), overwrite: true },
        GeneratedFile { path: "src/display/lgfx_config.h".into(), content: g.into_bytes(), overwrite: true },
    ];
    Ok(Built { vars, overlay: None, files })
}

/// Body of `display_set_backlight(uint8_t percent)` for GPIO / no control / helper chip.
fn backlight_body(b: &mut String, bl: &Backlight) {
    match bl {
        Backlight::None => b.push_str("    (void)percent; // this board has no backlight control\n"),
        Backlight::Controller { .. } => b.push_str("    if (percent > 100) {\n        percent = 100;\n    }\n    gfx->setBrightness((uint8_t)(percent * 255 / 100)); // the display controller's brightness register\n"),
        Backlight::Gpio { .. } => b.push_str("    digitalWrite(BACKLIGHT_PIN, (percent > 0) == (BACKLIGHT_ACTIVE_HIGH != 0) ? HIGH : LOW);\n"),
        Backlight::Pwm { .. } => b.push_str("    if (percent > 100) {\n        percent = 100;\n    }\n    int duty = percent * 255 / 100;\n    analogWrite(BACKLIGHT_PIN, BACKLIGHT_ACTIVE_HIGH ? duty : 255 - duty);\n"),
        Backlight::I2cByte { .. } => b.push_str(
            "    if (percent > 100) {\n        percent = 100;\n    }\n    // some chips count the other way round (0 = brightest), so work with signed numbers\n    int value = percent == 0 ? BACKLIGHT_OFF : BACKLIGHT_FULL + (100 - percent) * (BACKLIGHT_DIMMEST - BACKLIGHT_FULL) / 100;\n    helper_send((uint8_t)value);\n",
        ),
    }
}

// ---------------------------------------------------------------------------------------------
// TFT_eSPI
// ---------------------------------------------------------------------------------------------

fn build_tft_espi(ctx: &Ctx) -> Result<Built, String> {
    let hw = ctx.hw;
    let dd = display_driver(&hw.display.driver).ok_or("display driver")?;
    let define = dd.tft_espi.ok_or("display driver")?;
    let Bus::Spi(spi) = &hw.display.bus else { return Err("TFT_eSPI starter projects only support SPI displays".into()) };
    // the controller's own (portrait) size; a landscape project turns the display with setRotation
    let (nw, nh) = dd.native_size.unwrap_or((hw.display.width.min(hw.display.height), hw.display.width.max(hw.display.height)));
    let landscape = hw.display.width > hw.display.height;
    let rotation = format!("{} + (LCD_FLIP ? 2 : 0)", landscape as u32);

    let mut s = String::new();
    s.push_str(&format!(
        "// TFT_eSPI settings for {}. Generated by LV Studio from the board's hardware description.\n//\n// Copy this file into your Arduino \"libraries/TFT_eSPI\" folder, replacing the file of the same name\n// (see README.md). Change the numbers if your display is wired differently.\n\n#define USER_SETUP_INFO \"LV Studio\"\n\n#define {define}\n#define TFT_WIDTH  {nw}\n#define TFT_HEIGHT {nh}\n\n",
        ctx.project.name
    ));
    s.push_str(&format!("#define TFT_MISO {}\n#define TFT_MOSI {}\n#define TFT_SCLK {}\n#define TFT_CS   {}\n#define TFT_DC   {}\n#define TFT_RST  {}\n", spi.miso, spi.mosi, spi.sclk, spi.cs, spi.dc, spi.rst));
    if ctx.mcu.family == Family::Rp2040 {
        s.push_str(&format!("\n// Raspberry Pi Pico: 0 = SPI0 pins, 1 = SPI1 pins\n#define TFT_SPI_PORT {}\n", spi.host));
    }
    if hw.display.invert {
        s.push_str("\n#define TFT_INVERSION_ON\n");
    }
    if hw.display.bgr {
        s.push_str("\n#define TFT_RGB_ORDER TFT_BGR\n");
    }
    s.push_str(&format!("\n#define LOAD_GLCD\n\n#define SPI_FREQUENCY  {}\n", spi.freq_hz));
    if let Some(TouchHw { bus: TouchBus::Spi { cs, freq_hz }, .. }) = &hw.touch {
        s.push_str(&format!("\n// resistive touch panel (XPT2046) on the same SPI bus\n#define TOUCH_CS {cs}\n#define SPI_TOUCH_FREQUENCY  {freq_hz}\n"));
    }

    let mut vars = vec![];
    vars.push(("HW_INCLUDES".to_string(), String::new()));
    let mut b = String::new();
    b.push_str("// ---- backlight ---------------------------------------------------------------------------------------------\n\nvoid display_set_backlight(uint8_t percent)\n{\n");
    backlight_body(&mut b, &hw.backlight);
    b.push_str("}\n\n// ---- power-up ----------------------------------------------------------------------------------------------\n\nstatic void power_up()\n{\n");
    if let Backlight::Gpio { .. } | Backlight::Pwm { .. } = &hw.backlight {
        b.push_str("    pinMode(BACKLIGHT_PIN, OUTPUT);\n");
    }
    b.push_str("    display_set_backlight(100);\n}\n\n");
    if hw.touch.is_some() {
        b.push_str(
            "// ---- touch (resistive panel, read through TFT_eSPI) ----------------------------------------------------------\n\nstatic uint16_t s_touch_calibration[5] = TOUCH_CALIBRATION;\n\nstatic void touch_read_cb(lv_indev_t *, lv_indev_data_t *data)\n{\n    uint16_t x, y;\n    if (tft.getTouch(&x, &y, 600)) {\n        data->point.x = x;\n        data->point.y = y;\n        data->state = LV_INDEV_STATE_PRESSED;\n    } else {\n        data->state = LV_INDEV_STATE_RELEASED;\n    }\n}\n\nstatic void touch_add()\n{\n    tft.setTouch(s_touch_calibration);\n    lv_indev_t *touch = lv_indev_create();\n    lv_indev_set_type(touch, LV_INDEV_TYPE_POINTER);\n    lv_indev_set_read_cb(touch, touch_read_cb);\n}\n",
        );
    } else {
        b.push_str("// ---- touch: this board has none ----------------------------------------------------------------------------\n\nstatic void touch_add() {}\n");
    }
    vars.push(("HW_BODY".to_string(), b));
    vars.push(("ROTATION".to_string(), rotation));

    let mut files = vec![GeneratedFile { path: "User_Setup.h".into(), content: s.into_bytes(), overwrite: true }];
    let mut pins = String::from("// This display's wiring is in User_Setup.h. Other settings that belong to the board:\n#pragma once\n");
    pins.push_str(&format!("\n// 1: the screen is turned by 180 degrees (picture upside down? flip this)\n#define LCD_FLIP {}\n", hw.display.flip as u8));
    if let Backlight::Gpio { pin, active_high } | Backlight::Pwm { pin, active_high } = &hw.backlight {
        pins.push_str(&format!("\n// backlight\n#define BACKLIGHT_PIN          {pin}\n#define BACKLIGHT_ACTIVE_HIGH  {}\n", *active_high as u8));
    }
    if let Some(t) = &hw.touch {
        // numbers differ from unit to unit; without any, a rough guess that at least reacts
        let cal = t.calibration.unwrap_or([300, 3600, 300, 3600, 1]);
        pins.push_str(&format!(
            "\n// Calibration of the resistive touch panel (x min, x max, y min, y max, flags) as TFT_eSPI's setTouch() wants it.\n// Every panel differs a little: if touches land in the wrong place, run the \"Touch_calibrate\" example of the TFT_eSPI\n// library (File > Examples > TFT_eSPI > Generic) and put the numbers it prints here.\n#define TOUCH_CALIBRATION {{ {}, {}, {}, {}, {} }}\n",
            cal[0], cal[1], cal[2], cal[3], cal[4]
        ));
        if t.calibration.is_none() {
            pins.push_str("// (no calibration was known for this board: the numbers above are a rough guess)\n");
        }
    }
    files.push(GeneratedFile { path: "src/display/board_pins.h".into(), content: pins.into_bytes(), overwrite: true });
    Ok(Built { vars, overlay: Some("arduino-tft_espi"), files })
}

// ---------------------------------------------------------------------------------------------
// GFX Library for Arduino (Arduino_GFX)
// ---------------------------------------------------------------------------------------------

/// The touch reading code of the Arduino_GFX flavor: `touch_read_raw()` fills the controller's own coordinates.
fn gfx_touch_code(hw: &Hw) -> String {
    let Some(t) = &hw.touch else { return "// ---- touch: this board has none ----------------------------------------------------------------------------\n\nstatic void touch_add() {}\n".to_string() };
    let mut b = String::from("// ---- touch (read over I2C without a library) -------------------------------------------------------------\n\n");
    if t.driver == "gt911" {
        b.push_str(
            "// GT911: register 0x814E holds the status (bit 7: new data, low bits: number of fingers), 0x8150 the first point.\nstatic void gt911_write(uint16_t reg, const uint8_t *data, size_t len)\n{\n    Wire.beginTransmission(TOUCH_I2C_ADDR);\n    Wire.write(reg >> 8);\n    Wire.write(reg & 0xFF);\n    for (size_t i = 0; i < len; i++) {\n        Wire.write(data[i]);\n    }\n    Wire.endTransmission();\n}\n\nstatic bool gt911_read(uint16_t reg, uint8_t *data, size_t len)\n{\n    Wire.beginTransmission(TOUCH_I2C_ADDR);\n    Wire.write(reg >> 8);\n    Wire.write(reg & 0xFF);\n    if (Wire.endTransmission(false) != 0) {\n        return false;\n    }\n    if (Wire.requestFrom((uint8_t)TOUCH_I2C_ADDR, (uint8_t)len) != len) {\n        return false;\n    }\n    for (size_t i = 0; i < len; i++) {\n        data[i] = Wire.read();\n    }\n    return true;\n}\n\nstatic bool touch_read_raw(int32_t *x, int32_t *y)\n{\n    // the controller refreshes its data every ~10 ms: between refreshes keep the last answer\n    static bool down = false;\n    static int32_t last_x = 0, last_y = 0;\n    uint8_t status;\n    if (!gt911_read(0x814E, &status, 1) || !(status & 0x80)) {\n        *x = last_x;\n        *y = last_y;\n        return down;\n    }\n    uint8_t point[4];\n    if ((status & 0x0F) > 0 && gt911_read(0x8150, point, 4)) {\n        last_x = point[0] | (point[1] << 8);\n        last_y = point[2] | (point[3] << 8);\n        down = true;\n    } else {\n        down = false;\n    }\n    uint8_t zero = 0;\n    gt911_write(0x814E, &zero, 1);\n    *x = last_x;\n    *y = last_y;\n    return down;\n}\n\n",
        );
    } else {
        b.push_str(
            "// FT6236 / FT3168 / CST816 / CST826: register 0x02 holds the number of fingers, then X and Y as 12-bit numbers.\nstatic bool touch_read_raw(int32_t *x, int32_t *y)\n{\n    uint8_t d[5];\n    Wire.beginTransmission(TOUCH_I2C_ADDR);\n    Wire.write(0x02);\n    if (Wire.endTransmission(true) != 0) {\n        return false;\n    }\n    if (Wire.requestFrom((uint8_t)TOUCH_I2C_ADDR, (uint8_t)5) != 5) {\n        return false;\n    }\n    for (int i = 0; i < 5; i++) {\n        d[i] = Wire.read();\n    }\n    if ((d[0] & 0x0F) == 0) {\n        return false;\n    }\n    *x = ((d[1] & 0x0F) << 8) | d[2];\n    *y = ((d[3] & 0x0F) << 8) | d[4];\n    return true;\n}\n\n",
        );
    }
    b.push_str(&format!(
        "static void touch_read_cb(lv_indev_t *, lv_indev_data_t *data)\n{{\n    int32_t x, y;\n    if (touch_read_raw(&x, &y)) {{\n{}        data->point.x = x;\n        data->point.y = y;\n        data->state = LV_INDEV_STATE_PRESSED;\n    }} else {{\n        data->state = LV_INDEV_STATE_RELEASED;\n    }}\n}}\n\nstatic void touch_add()\n{{\n    lv_indev_t *touch = lv_indev_create();\n    lv_indev_set_type(touch, LV_INDEV_TYPE_POINTER);\n    lv_indev_set_read_cb(touch, touch_read_cb);\n}}\n",
        touch_transform_code(hw, "        ")
    ));
    b
}

fn build_arduino_gfx(ctx: &Ctx) -> Result<Built, String> {
    let hw = ctx.hw;
    let dd = display_driver(&hw.display.driver).ok_or("display driver")?;
    let mut vars = vec![];

    // ---- the display object ---------------------------------------------------------------------------------------
    let (gfx_type, gfx_decl, begin_args) = match &hw.display.bus {
        Bus::Rgb16(b) => {
            let init = format!("st7701_{}_init_operations", if hw.display.init.is_empty() { "type1" } else { &hw.display.init });
            if b.init_spi.is_none() {
                return Err("an RGB panel with the GFX Library flavor needs its 3-wire SPI pins (the controller's set-up)".into());
            }
            (
                "Arduino_RGB_Display".to_string(),
                format!(
                    "// The panel's controller is set up over a 3-wire SPI (software SPI), then the RGB panel runs by itself.\nstatic Arduino_DataBus *s_setup_bus = new Arduino_SWSPI(GFX_NOT_DEFINED /* DC */, LCD_SPI3_CS, LCD_SPI3_SCLK, LCD_SPI3_MOSI, GFX_NOT_DEFINED /* MISO */);\nstatic Arduino_ESP32RGBPanel *s_rgb_panel = new Arduino_ESP32RGBPanel(\n    LCD_PIN_DE, LCD_PIN_VSYNC, LCD_PIN_HSYNC, LCD_PIN_PCLK,\n    LCD_PIN_D11 /* R0 */, LCD_PIN_D12, LCD_PIN_D13, LCD_PIN_D14, LCD_PIN_D15 /* R4 */,\n    LCD_PIN_D5 /* G0 */, LCD_PIN_D6, LCD_PIN_D7, LCD_PIN_D8, LCD_PIN_D9, LCD_PIN_D10 /* G5 */,\n    LCD_PIN_D0 /* B0 */, LCD_PIN_D1, LCD_PIN_D2, LCD_PIN_D3, LCD_PIN_D4 /* B4 */,\n    LCD_HSYNC_IDLE_LOW ? 0 : 1, LCD_HSYNC_FRONT, LCD_HSYNC_PULSE, LCD_HSYNC_BACK,\n    LCD_VSYNC_IDLE_LOW ? 0 : 1, LCD_VSYNC_FRONT, LCD_VSYNC_PULSE, LCD_VSYNC_BACK,\n    LCD_PCLK_ACTIVE_NEG, LCD_PIXEL_CLOCK_HZ, false /* byte order */, LCD_DE_IDLE_HIGH, LCD_PCLK_IDLE_HIGH,\n    DISPLAY_WIDTH * 10 /* bounce buffer: keeps the picture steady while the CPU also uses PSRAM */);\nstatic Arduino_RGB_Display *gfx = new Arduino_RGB_Display(\n    DISPLAY_WIDTH, DISPLAY_HEIGHT, s_rgb_panel, 0 /* rotation */, true /* flush after every drawing call */,\n    s_setup_bus, GFX_NOT_DEFINED /* RST */, {init}, sizeof({init}));\n"
                ),
                "",
            )
        }
        Bus::Qspi(_) => (
            "Arduino_SH8601".to_string(),
            "static Arduino_DataBus *s_bus = new Arduino_ESP32QSPI(LCD_PIN_CS, LCD_PIN_SCLK, LCD_PIN_D0, LCD_PIN_D1, LCD_PIN_D2, LCD_PIN_D3);\nstatic Arduino_SH8601 *gfx = new Arduino_SH8601(s_bus, LCD_PIN_RST, 0 /* rotation */, DISPLAY_WIDTH, DISPLAY_HEIGHT);\n".to_string(),
            "LCD_BUS_HZ ? LCD_BUS_HZ : GFX_NOT_DEFINED",
        ),
        _ => return Err(format!("{} is not implemented for the GFX Library flavor", dd.name)),
    };
    let _ = gfx_type;
    vars.push(("HW_GFX".to_string(), gfx_decl));
    vars.push(("GFX_BEGIN_ARGS".to_string(), begin_args.to_string()));
    vars.push(("ROTATION".to_string(), "LCD_FLIP ? 2 : 0".to_string()));
    // the SH8601 only accepts drawing areas that start at an even and end at an odd pixel
    vars.push((
        "HW_DISPLAY_SETUP".to_string(),
        if hw.display.driver == "sh8601" {
            "    // the controller only accepts areas that start on an even pixel and end on an odd one\n    lv_display_add_event_cb(\n        disp,\n        [](lv_event_t *e) {\n            lv_area_t *a = (lv_area_t *)lv_event_get_param(e);\n            a->x1 &= ~1;\n            a->y1 &= ~1;\n            a->x2 |= 1;\n            a->y2 |= 1;\n        },\n        LV_EVENT_INVALIDATE_AREA, NULL);\n".to_string()
        } else {
            String::new()
        },
    ));

    // ---- backlight, power-up, touch -------------------------------------------------------------------------------
    let i2c = matches!(hw.touch.as_ref().map(|t| &t.bus), Some(TouchBus::I2c { .. }));
    vars.push(("HW_INCLUDES".to_string(), if i2c { "#include <Wire.h>\n".to_string() } else { String::new() }));
    let mut b = String::new();
    b.push_str("// ---- backlight ---------------------------------------------------------------------------------------------\n\nvoid display_set_backlight(uint8_t percent)\n{\n");
    backlight_body(&mut b, &hw.backlight);
    b.push_str("}\n\n// ---- power-up: backlight, bus, touch reset ----------------------------------------------------------------\n\nstatic void power_up()\n{\n");
    match &hw.backlight {
        Backlight::Gpio { .. } | Backlight::Pwm { .. } => b.push_str("    pinMode(BACKLIGHT_PIN, OUTPUT);\n"),
        Backlight::Controller { enable_pin } if *enable_pin >= 0 => b.push_str("    pinMode(DISPLAY_ENABLE_PIN, OUTPUT);\n    digitalWrite(DISPLAY_ENABLE_PIN, HIGH); // powers the panel\n    delay(200);\n"),
        _ => {}
    }
    if i2c {
        b.push_str("    Wire.begin(I2C_PIN_SDA, I2C_PIN_SCL, I2C_SPEED_HZ);\n    delay(50);\n");
    }
    if let Some(TouchHw { reset: TouchReset::Pin { .. }, .. }) = &hw.touch {
        b.push_str("    pinMode(TOUCH_PIN_RST, OUTPUT);\n    digitalWrite(TOUCH_PIN_RST, LOW);\n    delay(10);\n    digitalWrite(TOUCH_PIN_RST, HIGH);\n    delay(100);\n");
    }
    if !matches!(hw.backlight, Backlight::Controller { .. }) {
        b.push_str("    display_set_backlight(100);\n");
    }
    b.push_str("}\n\n");
    b.push_str(&gfx_touch_code(hw));
    vars.push(("HW_BODY".to_string(), b));

    let files = vec![GeneratedFile { path: "src/display/board_pins.h".into(), content: pins_header(hw).into_bytes(), overwrite: true }];
    Ok(Built { vars, overlay: Some("arduino-gfx"), files })
}
