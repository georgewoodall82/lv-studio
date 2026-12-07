// Minimal driver for the GT911 capacitive touch controller (one finger).
#pragma once

#include <Arduino.h>

// Reads the current touch. Returns true and fills x / y (screen pixels) while a finger is on the screen.
bool touch_gt911_read(uint16_t *x, uint16_t *y);
