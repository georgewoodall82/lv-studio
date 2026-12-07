# {{NAME}}

A ready-to-run **ESP-IDF** project for the **{{BOARD}}** (ESP32-S3, 800 x 480 touch screen), made by LV Studio.
The screen and touch panel already work, and the user interface you designed in LV Studio is part of the project.

> This project is for the CrowPanel Advance 7.0" **hardware version V1.3, V1.4 or V1.5** (the version is printed on
> the back of the board; V1.4 is the one being sold now). Older V1.0 and V1.2 boards need a different start-up
> sequence for the backlight and touch: see the Troubleshooting section.

## Where do I put my code?

**In `main/main.c`.** That is the only file you need to edit.

```
{{SLUG}}/
├── main/
│   ├── main.c              <-- YOUR CODE GOES HERE (app_main)
│   └── display/            screen + touch + LVGL set-up. You can ignore this folder.
├── components/ui/          the UI exported by LV Studio. Do not edit, except ui_events.c (see below).
├── {{SLUG}}.lvstudio       your LV Studio project: open it to change the design
├── sdkconfig.defaults      settings for this board (16 MB flash, PSRAM, LVGL fonts ...)
├── partitions.csv          how the flash memory is divided
└── CMakeLists.txt
```

`main.c` is short: `app_main()` starts the display (`display_init()`), shows the UI (`ui_init()`) and then leaves
the rest to you.

## First build

1. **Install ESP-IDF** version 5.2 or newer (this project was built with 5.5): follow Espressif's "Get Started" guide
   for your system, <https://docs.espressif.com/projects/esp-idf/en/stable/esp32s3/get-started/>. In a terminal,
   run the ESP-IDF environment script (`export.sh` / `export.ps1`) so that `idf.py` works. You can also use the
   ESP-IDF extension for VS Code.
2. **Connect the board** with a USB-C cable to the USB-C port. It appears as a serial port (on Windows `COM3` or
   similar, on Linux `/dev/ttyUSB0`). If no port appears, install the CH340 USB driver.
3. In the project folder run:

   ```bash
   idf.py set-target esp32s3
   idf.py -p PORT build flash monitor
   ```

   Replace `PORT` with your serial port. The first build downloads LVGL, so it needs internet and takes a few
   minutes. `monitor` shows what the board prints; leave it with `Ctrl+]`.

The board should start with your UI. Touch it: buttons react.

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
| Black screen, nothing happens | Check you have a V1.3 / V1.4 / V1.5 board. Watch `idf.py monitor` for errors. |
| "not enough PSRAM" in the log | Delete `sdkconfig` and run `idf.py set-target esp32s3` again so `sdkconfig.defaults` is applied. |
| The screen flickers or shimmers | Lower `LCD_PIXEL_CLOCK_HZ` in `main/display/board_pins.h` (try 12 MHz). |
| Touch does not respond | The touch controller needs the board's helper chip to wake it; keep the 50 ms wait in `display_init()`. |
| LVGL font / widget missing at build | Run `idf.py menuconfig`, open *Component config > LVGL configuration* and enable it. |
| Boards older than V1.3 (V1.0, V1.2) | Their backlight and touch reset are driven differently (V1.0: an I2C expander at 0x18; V1.2: other command codes to the chip at 0x30). Adjust `i2c_and_power_up()` in `main/display/display.c`; Elecrow's GitHub examples show the sequence for each version. |

## More

* LV Studio: <https://github.com/georgewoodall82/lv-studio>
* The board's wiring and Elecrow's own examples: <https://github.com/Elecrow-RD/CrowPanel-Advance-7-HMI-ESP32-S3-AI-Powered-IPS-Touch-Screen-800x480>
* The UI is exported for LVGL **{{LVGL_VERSION}}** and this project uses that version (`main/idf_component.yml`).
  If you change the version there, also change *Project > Export settings > LVGL version* in LV Studio.
