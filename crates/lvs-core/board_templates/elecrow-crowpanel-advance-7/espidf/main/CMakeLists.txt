idf_component_register(
    SRCS "main.c" "display/display.c" "display/touch_gt911.c"
    INCLUDE_DIRS "." "display"
    REQUIRES driver esp_lcd esp_timer ui
)
