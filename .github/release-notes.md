## What's new in 0.3.0

**Ten more boards.** The New project screen now lists the Elecrow and Makerfabs displays from SquareLine's board list, each
with a photo, the specs and a starter project:

| Board | Starter projects |
|---|---|
| Elecrow CrowPanel ESP32 Display 5.0″ HMI, DIS07050H (ESP32-S3, 800 × 480, RGB, GT911) | ESP-IDF, Arduino |
| Elecrow CrowPanel ESP Terminal 3.5″, DLC35010R (ESP32-S3, 480 × 320, ILI9488 on a 16-bit parallel bus) | Arduino |
| Elecrow CrowPanel Pico Display 2.4″ DIS09024P and 3.5″ DIS01135P (RP2040, resistive touch) | Arduino |
| Makerfabs MaTouch ESP32-S3 Parallel TFT 7.0″ (800 × 480, RGB) | ESP-IDF, Arduino |
| Makerfabs MaTouch ESP32-S3 Parallel TFT 3.5″, ESP32S335D (480 × 320, ILI9488 parallel) | Arduino |
| Makerfabs MaTouch 1.9″ TFT Breakout, MA1989BRK (320 × 170, ST7789V2) | Arduino |
| Makerfabs MaTouch 4.0″ ST7701 (480 × 480) | Arduino |
| Makerfabs MaTouch Rotary IPS 2.1″ ST7701 (480 × 480, round) | Arduino |
| Makerfabs MaTouch AMOLED 1.8″ SH8601 (368 × 448, FT3168 touch) | Arduino |

**More hardware the starter projects understand.**
* **Displays:** ILI9341, ILI9488, ST7701 and SH8601 controllers, plus ST7789 on an 8-bit parallel bus.
* **Buses:** 8080 parallel (8 or 16 data lines, ESP32-S3), QSPI, and RGB panels that are set up over a 3-wire SPI.
* **Touch:** FT6236 / FT3168, CST816 / CST826 and resistive XPT2046 (with calibration), a PCA9557 reset chip, and
  swap / mirror / stretch settings for touch panels that report their axes the wrong way round.
* **Panel quirks:** inverted colours, swapped red and blue, upside-down mounting, an offset in the controller's memory,
  clock and sync polarity, and a choice of the ST7701's start-up sequences.
* **Third Arduino library:** the ST7701 and AMOLED boards use Moon On Our Nation's GFX Library for Arduino, for
  controllers LovyanGFX does not have.
* All of this is available for your own boards in *Custom display* and *Project settings ▸ Hardware*, and in the
  hardware JSON file.

**Smaller improvements.**
* Starter READMEs gain troubleshooting rows for a wrong parallel clock, inverted colours, an upside-down picture and touch
  orientation or calibration.
* Boards with native USB tell you to switch on USB CDC in the Arduino *Tools* menu.

**How well is it tested?** Every new starter project was built with the real toolchains: the Arduino ESP32 core 3.3.12
(LovyanGFX 1.3.1, GFX Library for Arduino 1.7.0, LVGL 9.1), ESP-IDF 5.5 (CrowPanel 5.0″ and Makerfabs 7″) and PlatformIO
with the Raspberry Pi Pico core (TFT_eSPI), all without warnings from the generated code. **None of the new boards has
been run on real hardware**; only the CrowPanel Advance 7.0″ has. Pins, timings and touch settings come from the vendors'
examples and product pages, and some details are assumptions (the memory size of the 1.9″ breakout and AMOLED boards,
the Pico touch calibration numbers, the Makerfabs 7″ touch orientation). Please report anything that looks wrong (colours,
orientation, touch) as an issue.

The ESP-IDF flavor does not support the parallel, QSPI, ST7701 and SH8601 boards yet; they get Arduino projects only.

---

Installers for Linux, macOS and Windows. See the [install instructions](https://github.com/georgewoodall82/lv-studio#install) for details.

| Platform | File |
|---|---|
| Linux | `LV-Studio-x86_64.AppImage`, `lv-studio-linux-x86_64.deb`, `lv-studio-linux-x86_64.rpm` |
| macOS (Apple silicon) | `LV-Studio-macOS-arm64.dmg` |
| macOS (Intel) | `LV-Studio-macOS-x86_64.dmg` |
| Windows (64-bit) | `LV-Studio-Windows-x64-setup.exe` |

**The macOS and Windows installers are not code-signed**, so macOS Gatekeeper and Windows SmartScreen will warn on first launch. The install instructions explain how to open them. SHA-256 checksums are in `SHA256SUMS.txt`.

**Platform status:** developed and tested on Linux. The Windows and macOS builds are compiled and smoke-tested in CI (command line export and render) but have had little testing with the graphical editor on real machines. Please open an issue for anything that misbehaves.
