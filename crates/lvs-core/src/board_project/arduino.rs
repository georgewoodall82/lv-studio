//! Arduino flavors: LovyanGFX (ESP32 RGB panels and anything else it knows) and TFT_eSPI (SPI controllers LovyanGFX
//! does not have, e.g. the ILI9225, on any chip TFT_eSPI supports, including the Raspberry Pi Pico).
//!
//! The skeleton (`hw_templates/arduino/`) holds the shared files; the TFT_eSPI flavor overlays its own `display.cpp`
//! (`hw_templates/arduino-tft_espi/`). This file generates the library-specific pieces: the LovyanGFX device class
//! (`lgfx_config.h`) or TFT_eSPI's `User_Setup.h`, the power-up / backlight code, and the README values that depend on
//! the microcontroller (which board package to install, which Tools settings to choose).

use super::{check_helper_bus, pins_header, Built, Ctx};
use crate::codegen::GeneratedFile;
use crate::hw::*;

/// The LovyanGFX release the starter projects were compile-checked with.
pub const LOVYAN_VERSION: &str = "1.3.1";
/// The TFT_eSPI release the starter projects were compile-checked with.
pub const TFT_ESPI_VERSION: &str = "2.5.43";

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
        return Ok(Library::LovyanGfx);
    }
    let tft_ok = dd.tft_espi.is_some() && td.map(|t| t.tft_espi.is_some()).unwrap_or(true);
    if tft_ok {
        if hw.mcu == "esp32c6" {
            return Err("TFT_eSPI does not support the ESP32-C6 (LovyanGFX does, but it has no driver for this display)".into());
        }
        if !matches!(hw.display.bus, Bus::Spi(_)) {
            return Err("TFT_eSPI starter projects only support SPI displays".into());
        }
        if td.is_some() {
            return Err("touch controllers are not implemented for TFT_eSPI starter projects yet".into());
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
            if m.arduino_usb_cdc_on_boot {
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
            Family::Esp32 if m.arduino_usb_cdc_on_boot => "Connect the board with a USB cable and press **Upload**. If no port shows up, hold **BOOT**, press **RESET**, release **BOOT**, and choose the port that appears. (*USB CDC On Boot* must be *Enabled*, or the Serial Monitor stays empty.)".to_string(),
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
    let bus_class = if let Bus::Rgb16(_) = &hw.display.bus { "Bus_RGB" } else { "Bus_SPI" };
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
            g.push_str("            cfg.pin_henable = LCD_PIN_DE;\n            cfg.pin_vsync = LCD_PIN_VSYNC;\n            cfg.pin_hsync = LCD_PIN_HSYNC;\n            cfg.pin_pclk = LCD_PIN_PCLK;\n            cfg.freq_write = LCD_PIXEL_CLOCK_HZ;\n            cfg.hsync_polarity = 0;\n            cfg.hsync_front_porch = LCD_HSYNC_FRONT;\n            cfg.hsync_pulse_width = LCD_HSYNC_PULSE;\n            cfg.hsync_back_porch = LCD_HSYNC_BACK;\n            cfg.vsync_polarity = 0;\n            cfg.vsync_front_porch = LCD_VSYNC_FRONT;\n            cfg.vsync_pulse_width = LCD_VSYNC_PULSE;\n            cfg.vsync_back_porch = LCD_VSYNC_BACK;\n            cfg.pclk_active_neg = LCD_PCLK_ACTIVE_NEG;\n            _bus_instance.config(cfg);\n        }\n        _panel_instance.setBus(&_bus_instance);\n");
        }
        Bus::Spi(_) => {
            // the controller's own (portrait) size; a landscape project turns the display with setRotation
            let (pw, ph) = (hw.display.width.min(hw.display.height), hw.display.width.max(hw.display.height));
            g.push_str("        {\n            auto cfg = _bus_instance.config();\n            cfg.spi_host = (spi_host_device_t)(SPI2_HOST + LCD_SPI_HOST);\n            cfg.spi_mode = 0;\n            cfg.freq_write = LCD_SPI_HZ;\n            cfg.freq_read = 16000000;\n            cfg.spi_3wire = (LCD_PIN_MISO < 0); // no MISO wire: reading goes over MOSI\n            cfg.use_lock = true;\n            cfg.dma_channel = SPI_DMA_CH_AUTO;\n            cfg.pin_sclk = LCD_PIN_SCLK;\n            cfg.pin_mosi = LCD_PIN_MOSI;\n            cfg.pin_miso = LCD_PIN_MISO;\n            cfg.pin_dc = LCD_PIN_DC;\n            _bus_instance.config(cfg);\n            _panel_instance.setBus(&_bus_instance);\n        }\n");
            g.push_str(&format!("        {{\n            auto cfg = _panel_instance.config();\n            cfg.pin_cs = LCD_PIN_CS;\n            cfg.pin_rst = LCD_PIN_RST;\n            cfg.pin_busy = -1;\n            cfg.panel_width = {pw};\n            cfg.panel_height = {ph};\n            cfg.offset_x = 0;\n            cfg.offset_y = 0;\n            cfg.readable = false;\n            cfg.invert = LCD_INVERT;\n            cfg.rgb_order = LCD_BGR;\n            cfg.bus_shared = false;\n            _panel_instance.config(cfg);\n        }}\n"));
        }
    }
    if let Some(t) = &hw.touch {
        let TouchBus::I2c { .. } = &t.bus else { return Err("only I2C touch controllers are generated for LovyanGFX so far".into()) };
        let rst = if let TouchReset::Pin { .. } = t.reset { "TOUCH_PIN_RST" } else { "-1" };
        g.push_str(&format!(
            "        {{\n            auto cfg = _touch_instance.config();\n            cfg.x_min = 0;\n            cfg.x_max = DISPLAY_WIDTH;\n            cfg.y_min = 0;\n            cfg.y_max = DISPLAY_HEIGHT;\n            cfg.pin_int = -1; // the interrupt pin is not needed: LVGL polls\n            cfg.bus_shared = false;\n            cfg.offset_rotation = 0;\n            cfg.i2c_port = I2C_PORT;\n            cfg.pin_sda = I2C_PIN_SDA;\n            cfg.pin_scl = I2C_PIN_SCL;\n            cfg.pin_rst = {rst};\n            cfg.freq = I2C_SPEED_HZ;\n            cfg.i2c_addr = TOUCH_I2C_ADDR;\n            _touch_instance.config(cfg);\n            _panel_instance.setTouch(&_touch_instance);\n        }}\n"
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
    b.push_str("    display_set_backlight(100);\n}\n\n");
    if hw.touch.is_some() {
        b.push_str(
            "// ---- touch -------------------------------------------------------------------------------------------------\n\nstatic void touch_read_cb(lv_indev_t *, lv_indev_data_t *data)\n{\n    uint16_t x, y;\n    if (gfx.getTouch(&x, &y)) {\n        data->point.x = x;\n        data->point.y = y;\n        data->state = LV_INDEV_STATE_PRESSED;\n    } else {\n        data->state = LV_INDEV_STATE_RELEASED;\n    }\n}\n\nstatic void touch_add()\n{\n    lv_indev_t *touch = lv_indev_create();\n    lv_indev_set_type(touch, LV_INDEV_TYPE_POINTER);\n    lv_indev_set_read_cb(touch, touch_read_cb);\n}\n",
        );
    } else {
        b.push_str("// ---- touch: this board has none ----------------------------------------------------------------------------\n\nstatic void touch_add() {}\n");
    }
    vars.push(("HW_BODY".to_string(), b));
    // a landscape SPI display is the controller's portrait memory turned sideways
    let landscape = matches!(hw.display.bus, Bus::Spi(_)) && hw.display.width > hw.display.height;
    vars.push(("ROTATION".to_string(), if landscape { "1" } else { "0" }.to_string()));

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
    let rotation = if landscape { 1 } else { 0 };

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

    let mut vars = vec![];
    vars.push(("HW_INCLUDES".to_string(), String::new()));
    let mut b = String::new();
    b.push_str("// ---- backlight ---------------------------------------------------------------------------------------------\n\nvoid display_set_backlight(uint8_t percent)\n{\n");
    backlight_body(&mut b, &hw.backlight);
    b.push_str("}\n\n// ---- power-up ----------------------------------------------------------------------------------------------\n\nstatic void power_up()\n{\n");
    if let Backlight::Gpio { .. } | Backlight::Pwm { .. } = &hw.backlight {
        b.push_str("    pinMode(BACKLIGHT_PIN, OUTPUT);\n");
    }
    b.push_str("    display_set_backlight(100);\n}\n");
    vars.push(("HW_BODY".to_string(), b));
    vars.push(("ROTATION".to_string(), rotation.to_string()));

    let mut files = vec![GeneratedFile { path: "User_Setup.h".into(), content: s.into_bytes(), overwrite: true }];
    if let Backlight::Gpio { pin, active_high } | Backlight::Pwm { pin, active_high } = &hw.backlight {
        files.push(GeneratedFile {
            path: "src/display/board_pins.h".into(),
            content: format!("// Backlight pin of the display. The display's wiring itself is in User_Setup.h.\n#pragma once\n\n#define BACKLIGHT_PIN          {pin}\n#define BACKLIGHT_ACTIVE_HIGH  {}\n", *active_high as u8).into_bytes(),
            overwrite: true,
        });
    } else {
        files.push(GeneratedFile { path: "src/display/board_pins.h".into(), content: b"// This display's wiring is in User_Setup.h; no other pins are used.\n#pragma once\n".to_vec(), overwrite: true });
    }
    Ok(Built { vars, overlay: Some("arduino-tft_espi"), files })
}
