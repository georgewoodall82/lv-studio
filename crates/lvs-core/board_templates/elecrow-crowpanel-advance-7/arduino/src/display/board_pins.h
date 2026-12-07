/*
 * Wiring of the CrowPanel Advance 7.0" (hardware revisions V1.3, V1.4 and V1.5).
 * Source: Elecrow's schematics and example code (github.com/Elecrow-RD).
 */
#pragma once

/* ---- RGB parallel LCD (16 bit, RGB565) ------------------------------------------------------------------------ */
#define LCD_PIN_DE      42
#define LCD_PIN_VSYNC   41
#define LCD_PIN_HSYNC   40
#define LCD_PIN_PCLK    39
/* Data lines in the order esp_lcd wants them: B0..B4, G0..G5, R0..R4 */
#define LCD_PINS_DATA   21, 47, 48, 45, 38, 9, 10, 11, 12, 13, 14, 7, 17, 18, 3, 46

#define LCD_PIXEL_CLOCK_HZ   (16 * 1000 * 1000)
#define LCD_HSYNC_PULSE      4
#define LCD_HSYNC_BACK       8
#define LCD_HSYNC_FRONT      8
#define LCD_VSYNC_PULSE      4
#define LCD_VSYNC_BACK       8
#define LCD_VSYNC_FRONT      8

/* ---- I2C bus: touch controller and the backlight chip --------------------------------------------------------- */
#define I2C_PIN_SDA     15
#define I2C_PIN_SCL     16
#define I2C_SPEED_HZ    400000

/* GT911 touch controller. Its interrupt line is wired to GPIO1, which is also used to pick its I2C address. */
#define TOUCH_I2C_ADDR  0x5D
#define TOUCH_PIN_INT   1

/* A small helper chip (STC8H1K28) at I2C address 0x30 runs the backlight and resets the touch controller.
 * It takes one byte: 0 = full brightness ... 244 = dimmest, 245 = backlight off, 250 = reset the touch controller. */
#define BOARD_MCU_I2C_ADDR     0x30
#define BOARD_MCU_BL_OFF       245
#define BOARD_MCU_BL_DIMMEST   244
#define BOARD_MCU_TOUCH_RESET  250
