#include "display.h"

#include "driver/gpio.h"
#include "driver/i2c_master.h"
#include "esp_heap_caps.h"
#include "esp_lcd_panel_ops.h"
#include "esp_lcd_panel_rgb.h"
#include "esp_log.h"
#include "esp_timer.h"
#include "freertos/FreeRTOS.h"
#include "freertos/semphr.h"
#include "freertos/task.h"

#include "board_pins.h"
#include "touch_gt911.h"

static const char *TAG = "display";

/* Rows of pixels LVGL draws at a time. Two buffers of this size are kept in PSRAM. */
#define LVGL_BUFFER_ROWS 40

static i2c_master_bus_handle_t s_i2c_bus;
static i2c_master_dev_handle_t s_mcu_dev;
i2c_master_dev_handle_t g_touch_dev; /* used by touch_gt911.c */
static esp_lcd_panel_handle_t s_panel;
static SemaphoreHandle_t s_lvgl_mutex;

/* ---- backlight and touch reset (helper chip on the I2C bus) --------------------------------------------------- */

static esp_err_t mcu_send(uint8_t value)
{
    return i2c_master_transmit(s_mcu_dev, &value, 1, 100);
}

void display_set_backlight(uint8_t percent)
{
    if (percent > 100) {
        percent = 100;
    }
    /* the chip counts the other way round: 0 is brightest, 244 dimmest, 245 off */
    uint8_t value = percent == 0 ? BOARD_MCU_BL_OFF : (uint8_t)((100 - percent) * BOARD_MCU_BL_DIMMEST / 100);
    mcu_send(value);
}

static void i2c_and_power_up(void)
{
    i2c_master_bus_config_t bus_cfg = {
        .i2c_port = I2C_NUM_0,
        .sda_io_num = I2C_PIN_SDA,
        .scl_io_num = I2C_PIN_SCL,
        .clk_source = I2C_CLK_SRC_DEFAULT,
        .glitch_ignore_cnt = 7,
        .flags.enable_internal_pullup = true,
    };
    ESP_ERROR_CHECK(i2c_new_master_bus(&bus_cfg, &s_i2c_bus));
    i2c_device_config_t mcu_cfg = {.dev_addr_length = I2C_ADDR_BIT_LEN_7, .device_address = BOARD_MCU_I2C_ADDR, .scl_speed_hz = I2C_SPEED_HZ};
    ESP_ERROR_CHECK(i2c_master_bus_add_device(s_i2c_bus, &mcu_cfg, &s_mcu_dev));
    i2c_device_config_t touch_cfg = {.dev_addr_length = I2C_ADDR_BIT_LEN_7, .device_address = TOUCH_I2C_ADDR, .scl_speed_hz = I2C_SPEED_HZ};
    ESP_ERROR_CHECK(i2c_master_bus_add_device(s_i2c_bus, &touch_cfg, &g_touch_dev));

    vTaskDelay(pdMS_TO_TICKS(50));
    /* Wake the touch controller. If the helper chip or the controller does not answer yet, nudge it again. */
    for (int attempt = 0; attempt < 20; attempt++) {
        if (i2c_master_probe(s_i2c_bus, BOARD_MCU_I2C_ADDR, 50) == ESP_OK && i2c_master_probe(s_i2c_bus, TOUCH_I2C_ADDR, 50) == ESP_OK) {
            break;
        }
        mcu_send(BOARD_MCU_TOUCH_RESET);
        gpio_set_direction(TOUCH_PIN_INT, GPIO_MODE_OUTPUT); /* INT low while the controller starts selects address 0x5D */
        gpio_set_level(TOUCH_PIN_INT, 0);
        vTaskDelay(pdMS_TO_TICKS(120));
        gpio_set_direction(TOUCH_PIN_INT, GPIO_MODE_INPUT);
        vTaskDelay(pdMS_TO_TICKS(100));
    }
    display_set_backlight(100);
}

/* ---- the screen ----------------------------------------------------------------------------------------------- */

static void panel_init(void)
{
    esp_lcd_rgb_panel_config_t cfg = {
        .clk_src = LCD_CLK_SRC_DEFAULT,
        .timings = {
            .pclk_hz = LCD_PIXEL_CLOCK_HZ,
            .h_res = DISPLAY_WIDTH,
            .v_res = DISPLAY_HEIGHT,
            .hsync_pulse_width = LCD_HSYNC_PULSE,
            .hsync_back_porch = LCD_HSYNC_BACK,
            .hsync_front_porch = LCD_HSYNC_FRONT,
            .vsync_pulse_width = LCD_VSYNC_PULSE,
            .vsync_back_porch = LCD_VSYNC_BACK,
            .vsync_front_porch = LCD_VSYNC_FRONT,
            .flags.pclk_active_neg = 1,
        },
        .data_width = 16,
        .bits_per_pixel = 16,
        .num_fbs = 1,
        .bounce_buffer_size_px = DISPLAY_WIDTH * 10, /* keeps the picture steady while the CPU also uses PSRAM */
        .dma_burst_size = 64,
        .hsync_gpio_num = LCD_PIN_HSYNC,
        .vsync_gpio_num = LCD_PIN_VSYNC,
        .de_gpio_num = LCD_PIN_DE,
        .pclk_gpio_num = LCD_PIN_PCLK,
        .disp_gpio_num = -1,
        .data_gpio_nums = {LCD_PINS_DATA},
        .flags.fb_in_psram = 1,
    };
    ESP_ERROR_CHECK(esp_lcd_new_rgb_panel(&cfg, &s_panel));
    ESP_ERROR_CHECK(esp_lcd_panel_reset(s_panel));
    ESP_ERROR_CHECK(esp_lcd_panel_init(s_panel));
}

/* ---- LVGL ----------------------------------------------------------------------------------------------------- */

static void flush_cb(lv_display_t *disp, const lv_area_t *area, uint8_t *px_map)
{
    esp_lcd_panel_draw_bitmap(s_panel, area->x1, area->y1, area->x2 + 1, area->y2 + 1, px_map);
    lv_display_flush_ready(disp);
}

static void touch_read_cb(lv_indev_t *indev, lv_indev_data_t *data)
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

static uint32_t tick_cb(void)
{
    return (uint32_t)(esp_timer_get_time() / 1000);
}

static void lvgl_task(void *arg)
{
    for (;;) {
        display_lock();
        uint32_t wait_ms = lv_timer_handler();
        display_unlock();
        if (wait_ms < 5) {
            wait_ms = 5;
        } else if (wait_ms > 50) {
            wait_ms = 50;
        }
        vTaskDelay(pdMS_TO_TICKS(wait_ms));
    }
}

void display_lock(void)
{
    xSemaphoreTakeRecursive(s_lvgl_mutex, portMAX_DELAY);
}

void display_unlock(void)
{
    xSemaphoreGiveRecursive(s_lvgl_mutex);
}

void display_init(void)
{
    s_lvgl_mutex = xSemaphoreCreateRecursiveMutex();
    i2c_and_power_up();
    panel_init();

    lv_init();
    lv_tick_set_cb(tick_cb);

    lv_display_t *disp = lv_display_create(DISPLAY_WIDTH, DISPLAY_HEIGHT);
    lv_display_set_color_format(disp, LV_COLOR_FORMAT_RGB565);
    size_t buf_size = DISPLAY_WIDTH * LVGL_BUFFER_ROWS * 2;
    void *buf1 = heap_caps_malloc(buf_size, MALLOC_CAP_SPIRAM | MALLOC_CAP_8BIT);
    void *buf2 = heap_caps_malloc(buf_size, MALLOC_CAP_SPIRAM | MALLOC_CAP_8BIT);
    if (!buf1 || !buf2) {
        ESP_LOGE(TAG, "not enough PSRAM for the drawing buffers (is PSRAM enabled?)");
        abort();
    }
    lv_display_set_buffers(disp, buf1, buf2, buf_size, LV_DISPLAY_RENDER_MODE_PARTIAL);
    lv_display_set_flush_cb(disp, flush_cb);

    lv_indev_t *touch = lv_indev_create();
    lv_indev_set_type(touch, LV_INDEV_TYPE_POINTER);
    lv_indev_set_read_cb(touch, touch_read_cb);

    xTaskCreatePinnedToCore(lvgl_task, "lvgl", 12 * 1024, NULL, 2, NULL, 1);
    ESP_LOGI(TAG, "display ready (%dx%d)", DISPLAY_WIDTH, DISPLAY_HEIGHT);
}
