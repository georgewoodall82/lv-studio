/*
 * Display, touch screen and LVGL for the Elecrow CrowPanel Advance 7.0" (800 x 480, ESP32-S3).
 *
 * You normally never need to edit the files in this folder. Put your own code in the .ino file.
 */
#pragma once

#include <Arduino.h>
#include <lvgl.h>

#define DISPLAY_WIDTH  800
#define DISPLAY_HEIGHT 480

// Starts the backlight, the screen, the touch controller and LVGL. Call it once, first thing in setup().
void display_init();

// Lets LVGL draw and read the touch panel. Call it in every loop().
void display_update();

// Backlight brightness: 0 (off) to 100 (full).
void display_set_backlight(uint8_t percent);
