/*
 * Display, touch screen and LVGL for the Elecrow CrowPanel Advance 7.0" (800 x 480, ESP32-S3).
 *
 * You normally never need to edit the files in this folder. Put your own code in main.c.
 */
#pragma once

#include <stdbool.h>
#include <stdint.h>

#include "lvgl.h"

#ifdef __cplusplus
extern "C" {
#endif

#define DISPLAY_WIDTH  800
#define DISPLAY_HEIGHT 480

/* Starts the backlight, the screen, the touch controller and LVGL (including the task that redraws the screen).
 * Call it once, first thing in app_main(). */
void display_init(void);

/* LVGL is not thread safe and runs in its own task. Hold this lock whenever your own code calls lv_...() functions
 * (the code you design in LV Studio, ui_init() included, needs it too). Locks can be nested.
 * Event handlers (ui_events.c) run inside LVGL and do NOT need it. */
void display_lock(void);
void display_unlock(void);

/* Backlight brightness: 0 (off) to 100 (full). */
void display_set_backlight(uint8_t percent);

#ifdef __cplusplus
}
#endif
