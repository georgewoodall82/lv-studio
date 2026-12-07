/*
 * LVGL settings for {{NAME}}.
 *
 * IMPORTANT: Arduino only finds this file when it sits in the "libraries" folder, next to the "lvgl" folder.
 * Copy it there (see README.md, step 2). Everything not listed here uses LVGL's defaults.
 */
#ifndef LV_CONF_H
#define LV_CONF_H

#define LV_COLOR_DEPTH 16

/* use the normal C library for memory (big allocations end up in the 8 MB PSRAM) */
#define LV_USE_STDLIB_MALLOC  LV_STDLIB_CLIB
#define LV_USE_STDLIB_STRING  LV_STDLIB_CLIB
#define LV_USE_STDLIB_SPRINTF LV_STDLIB_CLIB

#define LV_DPI_DEF {{DPI}}

/* print LVGL warnings and errors to the Serial Monitor */
#define LV_USE_LOG 1
#define LV_LOG_LEVEL LV_LOG_LEVEL_WARN
#define LV_LOG_PRINTF 1

/* features the UI from LV Studio can use */
#define LV_USE_OBSERVER 1
#define LV_USE_QRCODE 1
#define LV_USE_TINY_TTF 1

/* fonts (a generous list on purpose; unused fonts are not linked into your program) */
#define LV_FONT_MONTSERRAT_12 1
#define LV_FONT_MONTSERRAT_16 1
#define LV_FONT_MONTSERRAT_18 1
#define LV_FONT_MONTSERRAT_20 1
#define LV_FONT_MONTSERRAT_22 1
#define LV_FONT_MONTSERRAT_24 1
#define LV_FONT_MONTSERRAT_28 1
#define LV_FONT_MONTSERRAT_32 1
#define LV_FONT_MONTSERRAT_36 1
#define LV_FONT_MONTSERRAT_40 1
#define LV_FONT_MONTSERRAT_48 1

#endif
