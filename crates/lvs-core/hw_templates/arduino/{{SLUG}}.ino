/*
 * {{NAME}}
 *
 * THIS IS THE FILE FOR YOUR OWN CODE.
 * The screen, the touch panel and LVGL are set up in src/display/; the user interface you design in LV Studio is
 * exported into src/ui/. You do not need to edit either of those.
 */
#include "src/display/display.h" // display_init(), display_update()
#include "src/ui/ui.h"           // ui_init(): builds the screens designed in LV Studio

void setup()
{
    Serial.begin(115200);

    // 1. Start the screen, the touch panel and LVGL.
    display_init();

    // 2. Show the UI from LV Studio.
    ui_init();

    // 3. Your setup code goes here (pins, Wi-Fi, sensors ...).
}

void loop()
{
    // Keep this line: it lets LVGL draw the screen and read the touch panel.
    // Avoid long delay() calls in loop(): the screen only updates while loop() is running.
    display_update();

    // Your code goes here. Example: change a label from your own code
    //
    //     lv_label_set_text(ui_my_label, "Hello");
    //
    // Buttons you drew in LV Studio can call your own C functions: see src/ui/ui_events.c.
}
