# {{NAME}}

A ready-to-run **ESP-IDF** project for the **{{BOARD}}**, made by LV Studio. The screen{{TOUCH_INTRO}},
and the user interface you designed in LV Studio is part of the project.

{{HW_SUMMARY}}
{{BOARD_NOTES}}

## Where do I put my code?

**In `main/main.c`.** That is the only file you need to edit.

```
{{SLUG}}/
├── main/
│   ├── main.c              <-- YOUR CODE GOES HERE (app_main)
│   └── display/            screen + LVGL set-up (and touch, if the board has it). You can ignore this folder.
│       └── board_pins.h    the wiring and timing of the screen, in one place
├── components/ui/          the UI exported by LV Studio. Do not edit, except ui_events.c (see below).
├── {{SLUG}}.lvstudio       your LV Studio project: open it to change the design
├── sdkconfig.defaults      settings for this board (flash size, memory, LVGL fonts ...)
├── partitions.csv          how the flash memory is divided
└── CMakeLists.txt
```

`main.c` is short: `app_main()` starts the display (`display_init()`), shows the UI (`ui_init()`) and then leaves
the rest to you.

## First build

1. **Install ESP-IDF** version 5.2 or newer (this project was built with 5.5): follow Espressif's "Get Started" guide
   for your system, <https://docs.espressif.com/projects/esp-idf/en/stable/get-started/>. In a terminal,
   run the ESP-IDF environment script (`export.sh` / `export.ps1`) so that `idf.py` works. You can also use the
   ESP-IDF extension for VS Code. Make sure the tools for the **{{IDF_TARGET}}** chip are installed (for example
   `./install.sh {{IDF_TARGET}}` in the ESP-IDF folder, then run `export.sh` again); if you installed ESP-IDF for another
   chip only, the build stops with "compiler not found".
2. **Connect the board** with a USB cable. It appears as a serial port (on Windows `COM3` or similar, on Linux
   `/dev/ttyUSB0`). If no port appears, you may need the USB driver for the board's USB chip (often CH340 or CP210x).
3. In the project folder run:

   ```bash
   idf.py set-target {{IDF_TARGET}}
   idf.py -p PORT build flash monitor
   ```

   Replace `PORT` with your serial port. The first build downloads LVGL, so it needs internet and takes a few
   minutes. `monitor` shows what the board prints; leave it with `Ctrl+]`.

The board should start with your UI.{{TOUCH_TRY}}

## Changing the design

1. Open `{{SLUG}}.lvstudio` in LV Studio and edit the UI.
2. Press **Export** (Ctrl+E). LV Studio writes the code straight into `components/ui` (this is already set in
   *Project > Export settings > Output folder*).
3. Build and flash again: `idf.py -p PORT build flash`.

`components/ui/ui_events.c` is **yours**: it is created once and never overwritten. When you add a button with the
action *Call C function* in LV Studio, write what the button does in that file. Everything else in
`components/ui` is replaced on every export.

## Using your UI from your own code

Every widget you name in LV Studio becomes a variable called `ui_<name>`. LVGL runs in its own task, so wrap your
own calls in `display_lock()` / `display_unlock()`:

```c
display_lock();
lv_label_set_text(ui_temp_label, "22 C");
display_unlock();
```

Code in `ui_events.c` already runs inside LVGL and must **not** take the lock. Backlight: `display_set_backlight(50);`
(0 = off, 100 = full).

## Troubleshooting

| Problem | What to try |
|---|---|
| Upload fails or "Failed to connect" | Hold **BOOT**, press **RESET**, release **BOOT**, then upload again. Check the port name. |
| Black screen, nothing happens | Watch `idf.py monitor` for errors. Check the board notes above (hardware revision). |
{{?RGB_PANEL}}| "not enough PSRAM" in the log | Delete `sdkconfig` and run `idf.py set-target {{IDF_TARGET}}` again so `sdkconfig.defaults` is applied. |
{{?RGB_PANEL}}| The screen flickers or shimmers | Lower the pixel clock in `main/display/board_pins.h` (try 12 MHz). |
{{?SPI_PANEL}}| The screen shows garbage or flickers | Lower `LCD_SPI_HZ` in `main/display/board_pins.h` (for example to 20 MHz) and check the wiring. |
{{?SPI_PANEL}}| Colours look inverted, or red and blue are swapped | Flip `LCD_INVERT` / `LCD_BGR` in `main/display/board_pins.h`. |
{{?SPI_PANEL}}| The picture is upside down | Flip `LCD_FLIP` in `main/display/board_pins.h`. |
{{?HAS_TOUCH}}| Touch does not respond | Check the touch settings in `main/display/board_pins.h` and watch the monitor for I2C errors. |
{{?TOUCH_TRANSFORM}}| Touches land in the wrong place (mirrored or turned) | Flip `TOUCH_SWAP_XY`, `TOUCH_MIRROR_X` and `TOUCH_MIRROR_Y` in `main/display/board_pins.h`. |
| LVGL font / widget missing at build | Run `idf.py menuconfig`, open *Component config > LVGL configuration* and enable it. |

## More

* LV Studio: <https://github.com/georgewoodall82/lv-studio>
* The UI is exported for LVGL **{{LVGL_VERSION}}** and this project uses that version (`main/idf_component.yml`).
  If you change the version there, also change *Project > Export settings > LVGL version* in LV Studio.
