//! The display / board catalog shown on the "New project" screen.
//!
//! Adding a display: append a [`Board`] to [`BOARDS`] (and a [`Vendor`] to [`VENDORS`] when it is the first from
//! that manufacturer), put its photo in `crates/lv-studio/assets/boards/` and register it in
//! `crates/lv-studio/src/boardimg.rs`. Everything the dialog offers (resolution, colour format, DPI, the LVGL version
//! the exported code targets) comes from the entry, so a new display needs no GUI code. Boards that carry a
//! [`Board::hardware`] description (`hw.rs`: microcontroller, display and touch drivers, pins) can also create a
//! ready-to-build ESP-IDF / Arduino project (see `board_project/`).

use crate::hw::*;
use crate::model::{Dim, Project};

pub use crate::hw::Framework;

/// A manufacturer, shown as a tab.
pub struct Vendor {
    pub id: &'static str,
    pub name: &'static str,
}

pub const VENDORS: &[Vendor] = &[Vendor { id: "custom", name: "Custom" }, Vendor { id: "elecrow", name: "Elecrow" }, Vendor { id: "waveshare", name: "Waveshare" }];

/// A display or display board.
pub struct Board {
    /// Stable id, stored in the project file (`display.board`).
    pub id: &'static str,
    pub vendor: &'static str,
    pub name: &'static str,
    /// One or two sentences for the details panel.
    pub summary: &'static str,
    /// Key of the photo (see `crates/lv-studio/src/boardimg.rs`).
    pub image: &'static str,
    pub width: u32,
    pub height: u32,
    pub round: bool,
    /// `true` for the "Custom display" entry: the user types the resolution.
    pub custom_size: bool,
    /// Colour formats the panel / framebuffer can use. The first one is the default.
    pub color_formats: &'static [&'static str],
    pub dpi: u32,
    /// The LVGL release the exported C targets by default (the starter projects pin this release).
    pub lvgl_version: &'static str,
    /// Label / value pairs for the details panel.
    pub specs: &'static [(&'static str, &'static str)],
    pub url: &'static str,
    /// What the board is made of; enables starter projects. `None`: no starter project for this board.
    pub hardware: Option<fn() -> Hw>,
    /// Markdown for the starter project's README: revisions, quirks, anything a beginner should know about this board.
    pub starter_notes: &'static str,
}

pub const CUSTOM: &str = "custom";

pub const BOARDS: &[Board] = &[
    Board {
        id: CUSTOM,
        vendor: "custom",
        name: "Custom display",
        summary: "Any display. Type the resolution, pick a colour format and start designing.",
        image: "custom",
        width: 480,
        height: 320,
        round: false,
        custom_size: true,
        color_formats: &["RGB565", "RGB888", "ARGB8888"],
        dpi: 130,
        lvgl_version: "9.6",
        specs: &[],
        url: "",
        hardware: None,
        starter_notes: "",
    },
    Board {
        id: "elecrow-crowpanel-advance-7",
        vendor: "elecrow",
        name: "CrowPanel Advance 7.0\" HMI",
        summary: "7-inch 800 × 480 IPS capacitive touch display with an ESP32-S3 (16 MB flash, 8 MB PSRAM).",
        image: "elecrow-crowpanel-advance-7",
        width: 800,
        height: 480,
        round: false,
        custom_size: false,
        color_formats: &["RGB565"],
        dpi: 133,
        lvgl_version: "9.1",
        specs: &[
            ("Display", "7.0\" IPS, 800 × 480, capacitive touch"),
            ("Colours", "RGB565 (16-bit RGB interface)"),
            ("Chip", "ESP32-S3-WROOM-1, 240 MHz dual core"),
            ("Memory", "16 MB flash, 8 MB octal PSRAM"),
            ("Revision", "V1.3 to V1.5 (printed on the back)"),
            ("Starter", "ESP-IDF and Arduino projects"),
        ],
        url: "https://www.elecrow.com/crowpanel-advance-7-hmi-esp32-ai-display-800x480-ai-ips-touch-screen.html",
        hardware: Some(crowpanel_advance_7),
        starter_notes: "This project is for the CrowPanel Advance 7.0\" **hardware version V1.3, V1.4 or V1.5** (the version is printed on the back of the board; V1.4 is the one being sold now). Older V1.0 and V1.2 boards drive the backlight and touch reset differently (V1.0: an I2C expander at address 0x18; V1.2: other command codes to the helper chip at 0x30). If you have one, change the `power-up` code in the display folder; Elecrow's GitHub examples show the sequence for each version.",
    },
    Board {
        id: "waveshare-esp32-c6-lcd-1-3",
        vendor: "waveshare",
        name: "ESP32-C6-LCD-1.3",
        summary: "1.3-inch 240 × 240 IPS display board with an ESP32-C6 (4 MB flash, Wi-Fi 6, Bluetooth LE). No touch panel.",
        image: "waveshare-esp32-c6-lcd-1-3",
        width: 240,
        height: 240,
        round: false,
        custom_size: false,
        color_formats: &["RGB565"],
        dpi: 261,
        lvgl_version: "9.1",
        specs: &[
            ("Display", "1.3\" IPS, 240 × 240, ST7789V2 over SPI"),
            ("Colours", "RGB565"),
            ("Chip", "ESP32-C6FH4, 160 MHz RISC-V, Wi-Fi 6, Bluetooth 5 LE"),
            ("Memory", "4 MB flash, 320 KB SRAM (no PSRAM)"),
            ("Touch", "none"),
            ("Also on board", "TF card slot, RGB LED, BOOT and RESET buttons"),
            ("Starter", "ESP-IDF and Arduino projects"),
        ],
        url: "https://www.waveshare.com/esp32-c6-lcd-1.3.htm",
        hardware: Some(waveshare_c6_lcd_13),
        starter_notes: "This board has **no touch panel**: the UI is display-only. Read the BOOT button (GPIO 9) or the pins on the header from your own code to control it. The TF card slot shares the screen's SPI pins (SCLK 7, MOSI 6, MISO 5); this starter project does not use the card or the RGB LED. The board has 4 MB of flash and no PSRAM, so keep the UI modest: LVGL draws into a small buffer in the chip's own memory.",
    },
];

pub fn vendor(id: &str) -> Option<&'static Vendor> {
    VENDORS.iter().find(|v| v.id == id)
}

pub fn board(id: &str) -> Option<&'static Board> {
    BOARDS.iter().find(|b| b.id == id)
}

pub fn boards_of(vendor: &str) -> impl Iterator<Item = &'static Board> + '_ {
    BOARDS.iter().filter(move |b| b.vendor == vendor)
}

/// Boards that can create a starter project.
pub fn with_templates() -> impl Iterator<Item = &'static Board> {
    BOARDS.iter().filter(|b| b.hardware.is_some())
}

/// Elecrow CrowPanel Advance 7.0" (hardware revisions V1.3 - V1.5): ESP32-S3, 16-bit RGB panel, GT911 touch on I2C.
/// The backlight and the touch reset go through a helper chip (STC8H1K28) at I2C address 0x30.
/// Source: Elecrow's schematics and example code (github.com/Elecrow-RD).
fn crowpanel_advance_7() -> Hw {
    Hw {
        mcu: "esp32s3".into(),
        display: DisplayHw {
            driver: "rgb16".into(),
            width: 800,
            height: 480,
            bus: Bus::Rgb16(RgbBus {
                de: 42,
                vsync: 41,
                hsync: 40,
                pclk: 39,
                data: [21, 47, 48, 45, 38, 9, 10, 11, 12, 13, 14, 7, 17, 18, 3, 46],
                pclk_hz: 16_000_000,
                hsync_pulse: 4,
                hsync_back: 8,
                hsync_front: 8,
                vsync_pulse: 4,
                vsync_back: 8,
                vsync_front: 8,
                pclk_active_neg: true,
            }),
            invert: false,
            bgr: false,
        },
        touch: Some(TouchHw {
            driver: "gt911".into(),
            bus: TouchBus::I2c { port: 0, sda: 15, scl: 16, freq_hz: 400_000, addr: 0x5D },
            int_pin: 1,
            reset: TouchReset::I2cByte { helper_addr: 0x30, value: 250, int_pin: 1 },
        }),
        backlight: Backlight::I2cByte { helper_addr: 0x30, full: 0, dimmest: 244, off: 245 },
        memory: Memory { flash_mb: 16, psram: Some("octal".into()) },
    }
}

/// Waveshare ESP32-C6-LCD-1.3: ESP32-C6FH4 (4 MB flash, no PSRAM), 240 × 240 ST7789V2 on SPI, no touch.
/// The backlight is a PWM-capable GPIO. The TF card shares the SPI bus (MISO is GPIO 5).
/// Source: Waveshare's wiki and example code (github.com/waveshareteam/ESP32-C6-LCD-1.3).
fn waveshare_c6_lcd_13() -> Hw {
    Hw {
        mcu: "esp32c6".into(),
        display: DisplayHw {
            driver: "st7789".into(),
            width: 240,
            height: 240,
            bus: Bus::Spi(SpiBus { sclk: 7, mosi: 6, miso: -1, cs: 14, dc: 15, rst: 21, freq_hz: 40_000_000, host: 0 }),
            invert: true,
            bgr: false,
        },
        touch: None,
        backlight: Backlight::Pwm { pin: 22, active_high: true },
        memory: Memory { flash_mb: 4, psram: None },
    }
}

/// What the user can adjust on the "New project" screen. Starts from [`Choices::for_board`].
#[derive(Clone, PartialEq, Debug)]
pub struct Choices {
    pub width: u32,
    pub height: u32,
    pub round: bool,
    pub color_format: String,
    pub dpi: u32,
}

impl Choices {
    /// The best defaults for a board.
    pub fn for_board(b: &Board) -> Choices {
        Choices { width: b.width, height: b.height, round: b.round, color_format: b.color_formats[0].to_string(), dpi: b.dpi }
    }
}

/// Apply a board and the user's choices to a project: display settings, screen sizes, export target version.
pub fn apply_board(p: &mut Project, b: &Board, c: &Choices) {
    let (w, h) = if b.custom_size { (c.width.clamp(16, 4096), c.height.clamp(16, 4096)) } else { (b.width, b.height) };
    p.display.width = w;
    p.display.height = h;
    p.display.round = c.round;
    p.display.color_format = c.color_format.clone();
    p.display.dpi = c.dpi.clamp(40, 600);
    p.display.board = if b.custom_size { String::new() } else { b.id.to_string() };
    p.display.device = if b.custom_size { format!("Custom {w}x{h}") } else { b.name.to_string() };
    if !b.custom_size {
        p.export.lvgl_version = b.lvgl_version.to_string();
    }
    for s in p.screens.iter_mut() {
        s.w = Dim::Px(w as i32);
        s.h = Dim::Px(h as i32);
    }
}
