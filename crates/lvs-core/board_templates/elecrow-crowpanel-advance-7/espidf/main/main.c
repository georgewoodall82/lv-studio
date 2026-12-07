/*
 * {{NAME}}
 *
 * THIS IS THE FILE FOR YOUR OWN CODE.
 * The screen, the touch panel and LVGL are set up in the display/ folder; the user interface you design in
 * LV Studio is exported into components/ui. You do not need to edit either of those.
 */
#include "esp_log.h"

#include "display.h" /* display_init(), display_lock(), display_unlock() */
#include "ui.h"      /* ui_init(): builds the screens designed in LV Studio */

static const char *TAG = "{{SLUG}}";

void app_main(void)
{
    /* 1. Start the screen, the touch panel and LVGL. */
    display_init();

    /* 2. Show the UI from LV Studio.
     *    LVGL runs in its own task, so wrap your own calls to lv_...() functions in display_lock() / display_unlock(). */
    display_lock();
    ui_init();
    display_unlock();

    ESP_LOGI(TAG, "UI is running");

    /* 3. Your code goes here. app_main() may simply return: the display keeps running in its own task.
     *    Example: change a label from your own code
     *
     *        display_lock();
     *        lv_label_set_text(ui_my_label, "Hello");
     *        display_unlock();
     *
     *    Buttons you drew in LV Studio can call your own C functions: see components/ui/ui_events.c.
     */
}
