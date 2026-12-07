#include "display.h"

#include <Wire.h>
#include <esp_heap_caps.h>
#include <esp_lcd_panel_ops.h>
#include <esp_lcd_panel_rgb.h>

#include "board_pins.h"
#include "touch_gt911.h"

// Rows of pixels LVGL draws at a time. Two buffers of this size are kept in PSRAM.
#define LVGL_BUFFER_ROWS 40

static esp_lcd_panel_handle_t s_panel;

// ---- backlight and touch reset (helper chip on the I2C bus) ------------------------------------------------------

static bool mcu_send(uint8_t value)
{
    Wire.beginTransmission(BOARD_MCU_I2C_ADDR);
    Wire.write(value);
    return Wire.endTransmission() == 0;
}

static bool i2c_present(uint8_t addr)
{
    Wire.beginTransmission(addr);
    return Wire.endTransmission() == 0;
}

void display_set_backlight(uint8_t percent)
{
    if (percent > 100) {
        percent = 100;
    }
    // the chip counts the other way round: 0 is brightest, 244 dimmest, 245 off
    mcu_send(percent == 0 ? BOARD_MCU_BL_OFF : (uint8_t)((100 - percent) * BOARD_MCU_BL_DIMMEST / 100));
}

static void i2c_and_power_up()
{
    Wire.begin(I2C_PIN_SDA, I2C_PIN_SCL, I2C_SPEED_HZ);
    delay(50);
    // Wake the touch controller. If the helper chip or the controller does not answer yet, nudge it again.
    for (int attempt = 0; attempt < 20; attempt++) {
        if (i2c_present(BOARD_MCU_I2C_ADDR) && i2c_present(TOUCH_I2C_ADDR)) {
            break;
        }
        mcu_send(BOARD_MCU_TOUCH_RESET);
        pinMode(TOUCH_PIN_INT, OUTPUT); // INT low while the controller starts selects address 0x5D
        digitalWrite(TOUCH_PIN_INT, LOW);
        delay(120);
        pinMode(TOUCH_PIN_INT, INPUT);
        delay(100);
    }
    display_set_backlight(100);
}

// ---- the screen --------------------------------------------------------------------------------------------------

static void panel_init()
{
    esp_lcd_rgb_panel_config_t cfg = {};
    cfg.clk_src = LCD_CLK_SRC_DEFAULT;
    cfg.timings.pclk_hz = LCD_PIXEL_CLOCK_HZ;
    cfg.timings.h_res = DISPLAY_WIDTH;
    cfg.timings.v_res = DISPLAY_HEIGHT;
    cfg.timings.hsync_pulse_width = LCD_HSYNC_PULSE;
    cfg.timings.hsync_back_porch = LCD_HSYNC_BACK;
    cfg.timings.hsync_front_porch = LCD_HSYNC_FRONT;
    cfg.timings.vsync_pulse_width = LCD_VSYNC_PULSE;
    cfg.timings.vsync_back_porch = LCD_VSYNC_BACK;
    cfg.timings.vsync_front_porch = LCD_VSYNC_FRONT;
    cfg.timings.flags.pclk_active_neg = 1;
    cfg.data_width = 16;
    cfg.bits_per_pixel = 16;
    cfg.num_fbs = 1;
    cfg.bounce_buffer_size_px = DISPLAY_WIDTH * 10; // keeps the picture steady while the CPU also uses PSRAM
    cfg.dma_burst_size = 64;
    cfg.hsync_gpio_num = LCD_PIN_HSYNC;
    cfg.vsync_gpio_num = LCD_PIN_VSYNC;
    cfg.de_gpio_num = LCD_PIN_DE;
    cfg.pclk_gpio_num = LCD_PIN_PCLK;
    cfg.disp_gpio_num = -1;
    const int data_pins[16] = {LCD_PINS_DATA};
    for (int i = 0; i < 16; i++) {
        cfg.data_gpio_nums[i] = data_pins[i];
    }
    cfg.flags.fb_in_psram = 1;
    ESP_ERROR_CHECK(esp_lcd_new_rgb_panel(&cfg, &s_panel));
    ESP_ERROR_CHECK(esp_lcd_panel_reset(s_panel));
    ESP_ERROR_CHECK(esp_lcd_panel_init(s_panel));
}

// ---- LVGL --------------------------------------------------------------------------------------------------------

static void flush_cb(lv_display_t *disp, const lv_area_t *area, uint8_t *px_map)
{
    esp_lcd_panel_draw_bitmap(s_panel, area->x1, area->y1, area->x2 + 1, area->y2 + 1, px_map);
    lv_display_flush_ready(disp);
}

static void touch_read_cb(lv_indev_t *, lv_indev_data_t *data)
{
    uint16_t x, y;
    if (touch_gt911_read(&x, &y)) {
        data->point.x = x;
        data->point.y = y;
        data->state = LV_INDEV_STATE_PRESSED;
    } else {
        data->state = LV_INDEV_STATE_RELEASED;
    }
}

void display_init()
{
    i2c_and_power_up();
    panel_init();

    lv_init();
    lv_tick_set_cb([]() -> uint32_t { return millis(); });

    lv_display_t *disp = lv_display_create(DISPLAY_WIDTH, DISPLAY_HEIGHT);
    lv_display_set_color_format(disp, LV_COLOR_FORMAT_RGB565);
    size_t buf_size = DISPLAY_WIDTH * LVGL_BUFFER_ROWS * 2;
    void *buf1 = heap_caps_malloc(buf_size, MALLOC_CAP_SPIRAM | MALLOC_CAP_8BIT);
    void *buf2 = heap_caps_malloc(buf_size, MALLOC_CAP_SPIRAM | MALLOC_CAP_8BIT);
    if (!buf1 || !buf2) {
        Serial.println("Not enough PSRAM for the drawing buffers. In the Arduino IDE set Tools > PSRAM to \"OPI PSRAM\".");
        while (true) {
            delay(1000);
        }
    }
    lv_display_set_buffers(disp, buf1, buf2, buf_size, LV_DISPLAY_RENDER_MODE_PARTIAL);
    lv_display_set_flush_cb(disp, flush_cb);

    lv_indev_t *touch = lv_indev_create();
    lv_indev_set_type(touch, LV_INDEV_TYPE_POINTER);
    lv_indev_set_read_cb(touch, touch_read_cb);
}

void display_update()
{
    lv_timer_handler();
    delay(5);
}
