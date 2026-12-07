/*
 * LVGL settings for {{NAME}}.
 *
 * IMPORTANT: Arduino only finds this file when it sits in the "libraries" folder, next to the "lvgl" folder.
 * Copy it there (see README.md, step 2). Everything not listed here uses LVGL's defaults.
 */
#ifndef LV_CONF_H
#define LV_CONF_H

#define LV_COLOR_DEPTH 16

/* use the normal C library for memory */
#define LV_USE_STDLIB_MALLOC  LV_STDLIB_CLIB
#define LV_USE_STDLIB_STRING  LV_STDLIB_CLIB
#define LV_USE_STDLIB_SPRINTF LV_STDLIB_CLIB

#define LV_DPI_DEF {{DPI}}

/* print LVGL warnings and errors to the Serial Monitor */
#define LV_USE_LOG 1
#define LV_LOG_LEVEL LV_LOG_LEVEL_WARN
#define LV_LOG_PRINTF 1

/* features and fonts the UI can use (fonts you do not use are not linked into your program) */
{{LV_CONF_OPTIONS}}
#endif
