/*
 * Display, touch screen and LVGL for {{BOARD}} ({{WIDTH}} x {{HEIGHT}}).
 *
 * You normally never need to edit the files in this folder. Put your own code in the .ino file.
 */
#pragma once

#include <Arduino.h>
#include <lvgl.h>

#define DISPLAY_WIDTH  {{WIDTH}}
#define DISPLAY_HEIGHT {{HEIGHT}}

// Starts the backlight, the screen, the touch controller and LVGL. Call it once, first thing in setup().
void display_init();

// Lets LVGL draw and read the touch panel. Call it in every loop().
void display_update();

// Backlight brightness: 0 (off) to 100 (full).
void display_set_backlight(uint8_t percent);
