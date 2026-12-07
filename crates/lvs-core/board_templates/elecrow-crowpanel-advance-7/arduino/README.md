# {{NAME}}

A ready-to-run **Arduino** sketch for the **{{BOARD}}** (ESP32-S3, 800 x 480 touch screen), made by LV Studio.
The screen and touch panel already work, and the user interface you designed in LV Studio is part of the sketch.

> This sketch is for the CrowPanel Advance 7.0" **hardware version V1.3, V1.4 or V1.5** (the version is printed on
> the back of the board; V1.4 is the one being sold now). Older V1.0 and V1.2 boards need a different start-up
> sequence for the backlight and touch: see the Troubleshooting section.

## Where do I put my code?

**In `{{SLUG}}.ino`**, in `setup()` and `loop()`. That is the only file you need to edit.

```
{{SLUG}}/
├── {{SLUG}}.ino            <-- YOUR CODE GOES HERE (setup and loop)
├── lv_conf.h               LVGL settings: copy it once to your Arduino "libraries" folder (step 2 below)
├── src/
│   ├── display/            screen + touch + LVGL set-up. You can ignore this folder.
│   └── ui/                 the UI exported by LV Studio. Do not edit, except ui_events.c (see below).
└── {{SLUG}}.lvstudio       your LV Studio project: open it to change the design
```

## First upload (one-time set-up)

1. **Arduino IDE** (2.x): install it from <https://www.arduino.cc/en/software>. Then add the ESP32 boards:
   *Tools > Board > Boards Manager*, search for **esp32** (by Espressif Systems) and install version **3.3.8**
   (what Elecrow recommends for this board).
2. **Install LVGL** version **{{LVGL_VERSION}}.0**: *Tools > Manage Libraries*, search for **lvgl** and install
   `{{LVGL_VERSION}}.0` (use the version drop-down; newer versions may not match the exported UI).
   Then **copy the file `lv_conf.h` from this folder into your Arduino `libraries` folder** (the folder that
   contains the `lvgl` folder):
   * Windows: `Documents\Arduino\libraries`
   * macOS: `~/Documents/Arduino/libraries`
   * Linux: `~/Arduino/libraries`
3. Open `{{SLUG}}.ino` and choose these settings in the **Tools** menu:

   | Setting | Value |
   |---|---|
   | Board | **ESP32S3 Dev Module** |
   | Flash Size | **16MB (128Mb)** |
   | PSRAM | **OPI PSRAM** |
   | Partition Scheme | **Huge APP (3MB No OTA/1MB SPIFFS)** |
   | Port | the board's serial port |

   Leave everything else as it is.
4. Connect the board with a USB-C cable (to its USB-C port) and press **Upload**. If no port shows up, install the
   CH340 USB driver. Open the Serial Monitor at **115200** baud to read what the board prints.

The board should start with your UI. Touch it: buttons react.

## Changing the design

1. Open `{{SLUG}}.lvstudio` in LV Studio and edit the UI.
2. Press **Export** (Ctrl+E). LV Studio writes the code straight into `src/ui` (this is already set in
   *Project > Export settings > Output folder*).
3. Press **Upload** again in the Arduino IDE.

`src/ui/ui_events.c` is **yours**: it is created once and never overwritten. When you add a button with the action
*Call C function* in LV Studio, write what the button does in that file. Everything else in `src/ui` is replaced on
every export.

## Using your UI from your own code

Every widget you name in LV Studio becomes a variable called `ui_<name>`:

```cpp
lv_label_set_text(ui_temp_label, "22 C");
```

Do this in `setup()` or `loop()`. Keep `display_update();` as the first line in `loop()`, and avoid long `delay()`
calls: the screen only updates while `loop()` keeps running. Backlight: `display_set_backlight(50);` (0 = off,
100 = full).

## Troubleshooting

| Problem | What to try |
|---|---|
| `lv_conf.h` / "LV_..." errors while compiling | The file is not in the `libraries` folder yet (step 2), or LVGL is not version {{LVGL_VERSION}}.0. Restart the Arduino IDE after copying. |
| "Not enough PSRAM" in the Serial Monitor | Set *Tools > PSRAM* to **OPI PSRAM** and upload again. |
| Upload fails or "Failed to connect" | Hold **BOOT**, press **RESET**, release **BOOT**, then upload again. Check the port. |
| Black screen, nothing happens | Check you have a V1.3 / V1.4 / V1.5 board and the Tools settings above. Read the Serial Monitor. |
| The screen flickers or shimmers | Lower `LCD_PIXEL_CLOCK_HZ` in `src/display/board_pins.h` (try 12 MHz). |
| Touch does not respond | The touch controller needs the board's helper chip to wake it; keep the 50 ms wait in `display_init()`. |
| Boards older than V1.3 (V1.0, V1.2) | Their backlight and touch reset are driven differently (V1.0: an I2C expander at 0x18; V1.2: other command codes to the chip at 0x30). Adjust `i2c_and_power_up()` in `src/display/display.cpp`; Elecrow's GitHub examples show the sequence for each version. |

## More

* LV Studio: <https://github.com/georgewoodall82/lv-studio>
* The board's wiring and Elecrow's own examples: <https://github.com/Elecrow-RD/CrowPanel-Advance-7-HMI-ESP32-S3-AI-Powered-IPS-Touch-Screen-800x480>
* The UI is exported for LVGL **{{LVGL_VERSION}}**. If you use another LVGL version, also change
  *Project > Export settings > LVGL version* in LV Studio.
