//! Hardware description of a display board, used to generate starter projects (`board_project.rs`).
//!
//! A [`Hw`] says *what the board is made of*: the microcontroller, the display (driver chip + bus + pins), the touch
//! controller (driver chip + bus + pins), how the backlight is switched and how the touch controller is reset. It is
//! plain serialisable data, so catalog boards (`boards.rs`) and custom projects (`display.hw` in the project file,
//! `lv-studio starter --hw FILE.json`) use the same description.
//!
//! The driver tables below ([`MCUS`], [`DISPLAY_DRIVERS`], [`TOUCH_DRIVERS`]) say how each part is handled by each
//! library the generator can target. Adding support is a data change plus, for a new *kind* of bus or library, a
//! generator arm: see "Hardware descriptions" in `AGENTS.md`.

use serde::{Deserialize, Serialize};

/// Which software stack a starter project uses.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Framework {
    EspIdf,
    Arduino,
}

impl Framework {
    pub const ALL: [Framework; 2] = [Framework::EspIdf, Framework::Arduino];

    pub fn label(self) -> &'static str {
        match self {
            Framework::EspIdf => "ESP-IDF",
            Framework::Arduino => "Arduino",
        }
    }
}

/// The library that talks to the display and touch controller in a generated project.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Library {
    /// ESP-IDF's own `esp_lcd` (+ `esp_lcd_touch_*` components).
    EspLcd,
    /// LovyanGFX (Arduino).
    LovyanGfx,
    /// TFT_eSPI (Arduino). Listed in the tables so drivers can declare support; no generator for it yet.
    TftEspi,
}

impl Library {
    pub fn label(self) -> &'static str {
        match self {
            Library::EspLcd => "esp_lcd",
            Library::LovyanGfx => "LovyanGFX",
            Library::TftEspi => "TFT_eSPI",
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The board
// ---------------------------------------------------------------------------------------------

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Hw {
    /// Id of an entry in [`MCUS`].
    pub mcu: String,
    pub display: DisplayHw,
    #[serde(default)]
    pub touch: Option<TouchHw>,
    #[serde(default)]
    pub backlight: Backlight,
    #[serde(default)]
    pub memory: Memory,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct DisplayHw {
    /// Id of an entry in [`DISPLAY_DRIVERS`].
    pub driver: String,
    pub width: u32,
    pub height: u32,
    pub bus: Bus,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Bus {
    /// 16-bit RGB565 parallel interface with sync signals (ESP32-S3 LCD peripheral).
    Rgb16(RgbBus),
    /// 4-wire SPI with a data/command pin.
    Spi(SpiBus),
}

impl Bus {
    pub fn kind(&self) -> BusKind {
        match self {
            Bus::Rgb16(_) => BusKind::Rgb16,
            Bus::Spi(_) => BusKind::Spi,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BusKind {
    Rgb16,
    Spi,
}

/// GPIO numbers; `-1` = not connected.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct RgbBus {
    pub de: i32,
    pub vsync: i32,
    pub hsync: i32,
    pub pclk: i32,
    /// B0..B4, G0..G5, R0..R4 (the order `esp_lcd` and LovyanGFX want).
    pub data: [i32; 16],
    pub pclk_hz: u32,
    pub hsync_pulse: u32,
    pub hsync_back: u32,
    pub hsync_front: u32,
    pub vsync_pulse: u32,
    pub vsync_back: u32,
    pub vsync_front: u32,
    /// Data changes on the falling edge of the pixel clock.
    #[serde(default)]
    pub pclk_active_neg: bool,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct SpiBus {
    pub sclk: i32,
    pub mosi: i32,
    #[serde(default = "minus_one")]
    pub miso: i32,
    pub cs: i32,
    pub dc: i32,
    #[serde(default = "minus_one")]
    pub rst: i32,
    pub freq_hz: u32,
    /// SPI controller number (0, 1 ...), meaning depends on the chip.
    #[serde(default)]
    pub host: u8,
}

fn minus_one() -> i32 {
    -1
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct TouchHw {
    /// Id of an entry in [`TOUCH_DRIVERS`].
    pub driver: String,
    pub bus: TouchBus,
    /// Interrupt pin (`-1` = not wired or not used).
    #[serde(default = "minus_one")]
    pub int_pin: i32,
    #[serde(default)]
    pub reset: TouchReset,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TouchBus {
    I2c { port: u8, sda: i32, scl: i32, freq_hz: u32, addr: u8 },
    Spi { cs: i32, freq_hz: u32 },
}

impl TouchBus {
    pub fn kind(&self) -> TouchBusKind {
        match self {
            TouchBus::I2c { .. } => TouchBusKind::I2c,
            TouchBus::Spi { .. } => TouchBusKind::Spi,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TouchBusKind {
    I2c,
    Spi,
}

/// How the touch controller is reset at start-up.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TouchReset {
    /// No reset line (or the library handles it).
    #[default]
    None,
    /// The controller's reset pin is a GPIO of the microcontroller.
    Pin { pin: i32 },
    /// A helper chip on the touch I2C bus resets it when it receives one byte. `int_pin` (if >= 0) is held low during
    /// the reset: that is how some controllers (GT911) pick their I2C address.
    I2cByte { helper_addr: u8, value: u8, int_pin: i32 },
}

#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Backlight {
    /// Always on (or not controlled by the program).
    #[default]
    None,
    /// A GPIO switches it on and off.
    Gpio { pin: i32, active_high: bool },
    /// A helper chip on the I2C bus takes one byte: `full` = brightest ... `dimmest`, `off` = switched off. (`full` may be
    /// larger than `dimmest`: some chips count the other way round.)
    I2cByte { helper_addr: u8, full: u8, dimmest: u8, off: u8 },
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Memory {
    pub flash_mb: u32,
    /// `None`, `"quad"` or `"octal"`.
    #[serde(default)]
    pub psram: Option<String>,
}

impl Default for Memory {
    fn default() -> Self {
        Memory { flash_mb: 4, psram: None }
    }
}

// ---------------------------------------------------------------------------------------------
// Tables: what each part is and how each library handles it
// ---------------------------------------------------------------------------------------------

pub struct McuDef {
    pub id: &'static str,
    pub name: &'static str,
    /// Frameworks that can build for it.
    pub frameworks: &'static [Framework],
    /// ESP-IDF `idf.py set-target` name.
    pub idf_target: &'static str,
    /// Arduino board (the *Tools > Board* entry) and its fully qualified board name for arduino-cli.
    pub arduino_board: &'static str,
    pub arduino_fqbn: &'static str,
}

pub const MCUS: &[McuDef] = &[McuDef {
    id: "esp32s3",
    name: "ESP32-S3",
    frameworks: &[Framework::EspIdf, Framework::Arduino],
    idf_target: "esp32s3",
    arduino_board: "ESP32S3 Dev Module",
    arduino_fqbn: "esp32:esp32:esp32s3",
}];

pub fn mcu(id: &str) -> Option<&'static McuDef> {
    MCUS.iter().find(|m| m.id == id)
}

/// How a display controller is driven by `esp_lcd`.
pub struct EspLcdDisplay {
    /// Function that creates the panel for a non-RGB controller (`esp_lcd_new_panel_st7789`), with its component.
    /// `None` for the built-in RGB panel.
    pub component: Option<&'static str>,
}

pub struct DisplayDriverDef {
    pub id: &'static str,
    pub name: &'static str,
    pub bus: BusKind,
    /// LovyanGFX panel class (`Panel_RGB`, `Panel_ST7789` ...).
    pub lovyan: Option<&'static str>,
    /// TFT_eSPI driver define (`ST7789_DRIVER` ...).
    pub tft_espi: Option<&'static str>,
    pub esp_lcd: Option<EspLcdDisplay>,
}

pub const DISPLAY_DRIVERS: &[DisplayDriverDef] = &[DisplayDriverDef {
    id: "rgb16",
    name: "RGB parallel panel (16-bit)",
    bus: BusKind::Rgb16,
    lovyan: Some("Panel_RGB"),
    tft_espi: None,
    esp_lcd: Some(EspLcdDisplay { component: None }),
}];

pub fn display_driver(id: &str) -> Option<&'static DisplayDriverDef> {
    DISPLAY_DRIVERS.iter().find(|d| d.id == id)
}

/// How a touch controller is driven by `esp_lcd_touch`.
pub struct EspLcdTouch {
    /// Managed component (`espressif/esp_lcd_touch_gt911`) and version range.
    pub component: &'static str,
    pub version: &'static str,
    /// Header, creation function and the macro that fills the panel-IO config.
    pub header: &'static str,
    pub new_fn: &'static str,
    pub io_config: &'static str,
}

pub struct TouchDriverDef {
    pub id: &'static str,
    pub name: &'static str,
    pub bus: TouchBusKind,
    /// LovyanGFX touch class (`Touch_GT911` ...).
    pub lovyan: Option<&'static str>,
    pub tft_espi: Option<&'static str>,
    pub esp_lcd: Option<EspLcdTouch>,
}

pub const TOUCH_DRIVERS: &[TouchDriverDef] = &[TouchDriverDef {
    id: "gt911",
    name: "GT911 (capacitive, I2C)",
    bus: TouchBusKind::I2c,
    lovyan: Some("Touch_GT911"),
    tft_espi: None,
    esp_lcd: Some(EspLcdTouch {
        component: "espressif/esp_lcd_touch_gt911",
        version: "^1.2",
        header: "esp_lcd_touch_gt911.h",
        new_fn: "esp_lcd_touch_new_i2c_gt911",
        io_config: "ESP_LCD_TOUCH_IO_I2C_GT911_CONFIG",
    }),
}];

pub fn touch_driver(id: &str) -> Option<&'static TouchDriverDef> {
    TOUCH_DRIVERS.iter().find(|d| d.id == id)
}

impl Hw {
    /// Checks the description against the tables: known parts, matching buses. Returns what is wrong.
    pub fn problems(&self) -> Vec<String> {
        let mut out = vec![];
        if mcu(&self.mcu).is_none() {
            out.push(format!("unknown microcontroller `{}` (known: {})", self.mcu, MCUS.iter().map(|m| m.id).collect::<Vec<_>>().join(", ")));
        }
        match display_driver(&self.display.driver) {
            None => out.push(format!("unknown display driver `{}` (known: {})", self.display.driver, DISPLAY_DRIVERS.iter().map(|d| d.id).collect::<Vec<_>>().join(", "))),
            Some(d) if d.bus != self.display.bus.kind() => out.push(format!("display driver `{}` needs a {:?} bus", d.id, d.bus)),
            _ => {}
        }
        if let Some(t) = &self.touch {
            match touch_driver(&t.driver) {
                None => out.push(format!("unknown touch driver `{}` (known: {})", t.driver, TOUCH_DRIVERS.iter().map(|d| d.id).collect::<Vec<_>>().join(", "))),
                Some(d) if d.bus != t.bus.kind() => out.push(format!("touch driver `{}` needs a {:?} bus", d.id, d.bus)),
                _ => {}
            }
        }
        if self.display.width == 0 || self.display.height == 0 {
            out.push("display size must be non-zero".into());
        }
        out
    }

    /// The I2C address of a helper chip, if the board uses one (for the backlight and/or the touch reset).
    pub fn helper_chips(&self) -> Vec<u8> {
        let mut v = vec![];
        if let Backlight::I2cByte { helper_addr, .. } = &self.backlight {
            v.push(*helper_addr);
        }
        if let Some(TouchHw { reset: TouchReset::I2cByte { helper_addr, .. }, .. }) = &self.touch {
            if !v.contains(helper_addr) {
                v.push(*helper_addr);
            }
        }
        v
    }
}
