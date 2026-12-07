# {{NAME}}

A ready-to-run **Arduino** sketch for the **{{BOARD}}**, made by LV Studio. The screen and touch panel already work,
and the user interface you designed in LV Studio is part of the sketch.

{{HW_SUMMARY}}
{{BOARD_NOTES}}

## Where do I put my code?

**In `{{SLUG}}.ino`**, in `setup()` and `loop()`. That is the only file you need to edit.

```
{{SLUG}}/
├── {{SLUG}}.ino            <-- YOUR CODE GOES HERE (setup and loop)
├── lv_conf.h               LVGL settings: copy it once to your Arduino "libraries" folder (step 2 below)
├── src/
│   ├── display/            screen + touch + LVGL set-up. You can ignore this folder.
│   │   └── board_pins.h    the wiring and timing of the screen, in one place
│   └── ui/                 the UI exported by LV Studio. Do not edit, except ui_events.c (see below).
└── {{SLUG}}.lvstudio       your LV Studio project: open it to change the design
```

## First upload (one-time set-up)

1. **Arduino IDE** (2.x): install it from <https://www.arduino.cc/en/software>. Then add the ESP32 boards:
   *Tools > Board > Boards Manager*, search for **esp32** (by Espressif Systems) and install version **3.3.8**
   (the version this project was compile-checked with).
2. **Install the libraries** (*Tools > Manage Libraries*, use the version drop-down):
   * **lvgl** version **{{LVGL_VERSION}}.0** (newer versions may not match the exported UI)
   * **LovyanGFX** version **{{LOVYAN_VERSION}}** (draws on the screen and reads the touch panel)

   Then **copy the file `lv_conf.h` from this folder into your Arduino `libraries` folder** (the folder that
   contains the `lvgl` folder):
   * Windows: `Documents\Arduino\libraries`
   * macOS: `~/Documents/Arduino/libraries`
   * Linux: `~/Arduino/libraries`
3. Open `{{SLUG}}.ino` and choose these settings in the **Tools** menu:

   | Setting | Value |
   |---|---|
   | Board | **{{ARDUINO_BOARD}}** |
   | Flash Size | **{{ARDUINO_FLASH}}** |
   | PSRAM | **{{ARDUINO_PSRAM}}** |
   | Partition Scheme | **Huge APP (3MB No OTA/1MB SPIFFS)** |
   | Port | the board's serial port |

   Leave everything else as it is.
4. Connect the board with a USB cable and press **Upload**. If no port shows up, you may need the USB driver for the
   board's USB chip (often CH340 or CP210x). Open the Serial Monitor at **115200** baud to read what the board prints.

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
| "Not enough PSRAM" in the Serial Monitor | Set *Tools > PSRAM* as in the table above and upload again. |
| Upload fails or "Failed to connect" | Hold **BOOT**, press **RESET**, release **BOOT**, then upload again. Check the port. |
| Black screen, nothing happens | Check the Tools settings above and the board notes (hardware revision). Read the Serial Monitor. |
| The screen flickers or shimmers | Lower the pixel clock in `src/display/board_pins.h` (try 12 MHz). |
| Touch does not respond | Check the touch settings in `src/display/board_pins.h` and the Serial Monitor. |

## More

* LV Studio: <https://github.com/georgewoodall82/lv-studio>
* The UI is exported for LVGL **{{LVGL_VERSION}}**. If you use another LVGL version, also change
  *Project > Export settings > LVGL version* in LV Studio.
