#include "touch_gt911.h"

#include "driver/i2c_master.h"

#include "board_pins.h"

/* The I2C device handle is created in display.c. */
extern i2c_master_dev_handle_t g_touch_dev;

#define GT911_REG_STATUS 0x814E /* bit 7: data ready, bits 0-3: number of touches */
#define GT911_REG_POINT1 0x8150 /* x low, x high, y low, y high */

bool touch_gt911_read(uint16_t *x, uint16_t *y)
{
    uint8_t reg[2] = {GT911_REG_STATUS >> 8, GT911_REG_STATUS & 0xFF};
    uint8_t status = 0;
    if (i2c_master_transmit_receive(g_touch_dev, reg, sizeof reg, &status, 1, 20) != ESP_OK) {
        return false;
    }
    bool touched = false;
    if ((status & 0x80) && (status & 0x0F) > 0) {
        uint8_t p[2] = {GT911_REG_POINT1 >> 8, GT911_REG_POINT1 & 0xFF};
        uint8_t d[4];
        if (i2c_master_transmit_receive(g_touch_dev, p, sizeof p, d, sizeof d, 20) == ESP_OK) {
            *x = (uint16_t)(d[0] | (d[1] << 8));
            *y = (uint16_t)(d[2] | (d[3] << 8));
            touched = true;
        }
    }
    if (status & 0x80) {
        /* tell the controller we have read it */
        uint8_t clear[3] = {GT911_REG_STATUS >> 8, GT911_REG_STATUS & 0xFF, 0};
        i2c_master_transmit(g_touch_dev, clear, sizeof clear, 20);
    }
    return touched;
}
