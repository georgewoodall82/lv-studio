#include "touch_gt911.h"

#include <Wire.h>

#include "board_pins.h"

static const uint16_t GT911_REG_STATUS = 0x814E; // bit 7: data ready, bits 0-3: number of touches
static const uint16_t GT911_REG_POINT1 = 0x8150; // x low, x high, y low, y high

static bool read_regs(uint16_t reg, uint8_t *out, uint8_t len)
{
    Wire.beginTransmission(TOUCH_I2C_ADDR);
    Wire.write(reg >> 8);
    Wire.write(reg & 0xFF);
    if (Wire.endTransmission(false) != 0) {
        return false;
    }
    if (Wire.requestFrom((uint8_t)TOUCH_I2C_ADDR, len) != len) {
        return false;
    }
    for (uint8_t i = 0; i < len; i++) {
        out[i] = Wire.read();
    }
    return true;
}

bool touch_gt911_read(uint16_t *x, uint16_t *y)
{
    uint8_t status = 0;
    if (!read_regs(GT911_REG_STATUS, &status, 1)) {
        return false;
    }
    bool touched = false;
    uint8_t d[4];
    if ((status & 0x80) && (status & 0x0F) > 0 && read_regs(GT911_REG_POINT1, d, sizeof d)) {
        *x = d[0] | (d[1] << 8);
        *y = d[2] | (d[3] << 8);
        touched = true;
    }
    if (status & 0x80) {
        // tell the controller we have read it
        Wire.beginTransmission(TOUCH_I2C_ADDR);
        Wire.write(GT911_REG_STATUS >> 8);
        Wire.write(GT911_REG_STATUS & 0xFF);
        Wire.write(0);
        Wire.endTransmission();
    }
    return touched;
}
