## What's new in 0.2.0

**Starter projects.** *File ▸ New project* now shows a catalog of displays, grouped by manufacturer, with a photo, the
specs and the best defaults for each one (resolution, colour format, pixel density). After you create a project LV Studio
offers a **starter project**: a ready-to-build **ESP-IDF** or **Arduino** project with the display and touch already
working, your UI exported into it, a beginner-friendly `README.md`, and your own code in the one `main.c` / `.ino` file
with the display code kept apart. The export folder is set for you, so **Export** updates the UI inside the project.
You can also create one at any time from the *File* menu or with `lv-studio starter`.

**Boards.**
* Elecrow CrowPanel Advance 7.0″ HMI (ESP32-S3, 800 × 480, touch): ESP-IDF and Arduino.
* Waveshare ESP32-C6-LCD-1.3 (ESP32-C6, 240 × 240, no touch): ESP-IDF and Arduino.

**Your own hardware.** Choose *Custom display* and describe your board: microcontroller (ESP32-S3, ESP32-C6, Raspberry
Pi Pico), display driver (16-bit RGB panel, ST7789, ILI9225), touch driver (GT911), pins and backlight. The same editor is
in *Project settings ▸ Hardware*, and a description can be a JSON file (`lv-studio boards --hw …`). Arduino projects use
LovyanGFX or TFT_eSPI, ESP-IDF projects `esp_lcd`. Unsupported combinations say so instead of generating a broken project.

**Smaller improvements.**
* The animation editor shows values with their units and uses dropdowns for repeat and playback instead of magic numbers.
* The export folder is a project setting: asked once, then remembered.
* Copy buttons (code snippets, the MCP dialog) work again; status-bar buttons look and feel like buttons, labels no longer show the text cursor, and the simulator shows the normal mouse cursor.

**How well is it tested?** The generated projects were built with the real toolchains: ESP-IDF 5.5 (ESP32-S3 and
ESP32-C6), the Arduino ESP32 core 3.3.12 with LovyanGFX 1.3.1 and LVGL 9.1, and the Raspberry Pi Pico with TFT_eSPI.
The CrowPanel Arduino project has been run on a real board by the author. The other starter projects, including the
Waveshare board, have been compiled but **not yet run on real hardware**: please report anything that looks wrong
(wrong colours, orientation, pins) as an issue.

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
