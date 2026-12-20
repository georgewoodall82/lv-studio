## LV Studio 0.5.2

- ESPHome display sleep now wakes on the touchscreen `on_release` trigger instead of `on_touch`, so the tap that wakes the screen doesn't also click whatever widget was under your finger. That's what the ESPHome cookbook recommends and the reason is LVGL ignores touches while paused. Thanks to @BenWhite27 for spotting it!
