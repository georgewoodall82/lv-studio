# {{NAME}}

A ready-to-run **Arduino** sketch for the **{{BOARD}}**, made by LV Studio. The screen{{TOUCH_INTRO}},
and the user interface you designed in LV Studio is part of the sketch.

{{HW_SUMMARY}}
{{BOARD_NOTES}}

## Where do I put my code?

**In `{{SLUG}}.ino`**, in `setup()` and `loop()`. That is the only file you need to edit.

```
{{SLUG}}/
├── {{SLUG}}.ino            <-- YOUR CODE GOES HERE (setup and loop)
├── lv_conf.h               LVGL settings: copy it once to your Arduino "libraries" folder (step 2 below)
{{ARDUINO_EXTRA_TREE}}├── src/
│   ├── display/            screen + LVGL set-up (and touch, if the board has it). You can ignore this folder.
{{PINS_TREE}}│   └── ui/                 the UI exported by LV Studio. Do not edit, except ui_events.c (see below).
└── {{SLUG}}.lvstudio       your LV Studio project: open it to change the design
```

## First upload (one-time set-up)

1. **Arduino IDE** (2.x): install it from <https://www.arduino.cc/en/software>. {{ARDUINO_CORE_STEP}}
2. **Install the libraries** (*Tools > Manage Libraries*, use the version drop-down):
{{ARDUINO_LIB_STEPS}}
   * Windows: `Documents\Arduino\libraries`
   * macOS: `~/Documents/Arduino/libraries`
   * Linux: `~/Arduino/libraries`
3. Open `{{SLUG}}.ino` and choose these settings in the **Tools** menu:

{{ARDUINO_SETTINGS}}
   Leave everything else as it is.
4. {{ARDUINO_USB_NOTE}} Open the Serial Monitor at **115200** baud to read what the board prints.

The board should start with your UI.{{TOUCH_TRY}}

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
{{?RGB_PANEL}}| "Not enough PSRAM" in the Serial Monitor | Set *Tools > PSRAM* as in the table above and upload again. |
| Upload fails or "Failed to connect" | Hold **BOOT**, press **RESET**, release **BOOT**, then upload again. Check the port. |
| Black screen, nothing happens | Check the Tools settings above and the board notes (hardware revision). Read the Serial Monitor. |
{{?RGB_PANEL}}| The screen flickers, shimmers or jumps sideways when it changes | Lower the pixel clock in `{{PINS_FILE}}` a little (for example from 16 to 12 MHz), at the cost of a slower refresh. Check the Tools settings above, especially PSRAM, *Flash Mode* and *CPU Frequency*. |
{{?SPI_PANEL}}| The screen shows garbage or flickers | Lower the SPI speed in `{{PINS_FILE}}` (for example to 20 MHz) and check the wiring. |
{{?SPI_PANEL}}| Colours look inverted, or red and blue are swapped | Look for the invert and the BGR / RGB order settings in `{{PINS_FILE}}` and flip them. |
{{?HAS_TOUCH}}| Touch does not respond | Check the touch settings in `{{PINS_FILE}}` and the Serial Monitor. |

## More

* LV Studio: <https://github.com/georgewoodall82/lv-studio>
* The UI is exported for LVGL **{{LVGL_VERSION}}**. If you use another LVGL version, also change
  *Project > Export settings > LVGL version* in LV Studio.
