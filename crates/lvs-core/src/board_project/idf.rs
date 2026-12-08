//! ESP-IDF flavor: `esp_lcd` for the panel, the `esp_lcd_touch_*` managed components for touch.
//!
//! The skeleton (`hw_templates/espidf/`) holds the LVGL glue; this file generates the three board-specific blocks of
//! `main/display/display.c` and the files that depend on the hardware. The generated code must define
//! `power_up()`, `display_set_backlight()`, `panel_init()` (sets `s_panel`) and `touch_add()` (returns the LVGL input
//! device or NULL): the skeleton calls exactly those.

use super::{check_helper_bus, pins_header, touch_transform_code, Built, Ctx};
use crate::codegen::GeneratedFile;
use crate::hw::*;

pub(super) fn check(hw: &Hw) -> Result<(), String> {
    check_helper_bus(hw)?;
    let dd = display_driver(&hw.display.driver).ok_or("unknown display driver")?;
    if dd.esp_lcd.is_none() {
        return Err(format!("{} has no esp_lcd support in the generator yet", dd.name));
    }
    match &hw.display.bus {
        Bus::Rgb16(_) => {
            if hw.mcu != "esp32s3" {
                return Err("the RGB panel interface needs an ESP32-S3".into());
            }
        }
        Bus::Spi(_) => {
            if dd.esp_lcd.as_ref().and_then(|e| e.new_fn).is_none() {
                return Err(format!("{} has no esp_lcd panel driver in the generator yet", dd.name));
            }
        }
        Bus::I80(_) => return Err("the 8080 parallel interface is not implemented for ESP-IDF starter projects yet (Arduino works)".into()),
        Bus::Qspi(_) => return Err("the QSPI interface is not implemented for ESP-IDF starter projects yet (Arduino works)".into()),
    }
    if let Some(t) = &hw.touch {
        let td = touch_driver(&t.driver).ok_or("unknown touch driver")?;
        if td.esp_lcd.is_none() {
            return Err(format!("{} has no esp_lcd_touch component in the generator yet", td.name));
        }
        if !matches!(t.bus, TouchBus::I2c { .. }) {
            return Err("only I2C touch controllers are supported in ESP-IDF starter projects yet".into());
        }
    }
    Ok(())
}

pub(super) fn build(ctx: &Ctx) -> Result<Built, String> {
    let hw = ctx.hw;
    check(hw)?;
    let mut vars = vec![];

    // ---- includes -------------------------------------------------------------------------------------------------
    let dd = display_driver(&hw.display.driver).ok_or("unknown display driver")?;
    let mut inc = String::from("#include \"esp_lcd_panel_ops.h\"\n");
    match &hw.display.bus {
        Bus::Rgb16(_) => inc.push_str("#include \"esp_lcd_panel_rgb.h\"\n"),
        Bus::Spi(_) => {
            inc.push_str("#include \"driver/spi_master.h\"\n#include \"esp_lcd_panel_io.h\"\n");
            if let Some(h) = dd.esp_lcd.as_ref().and_then(|e| e.header) {
                inc.push_str(&format!("#include \"{h}\"\n"));
            }
        }
        Bus::I80(_) | Bus::Qspi(_) => return Err("8080 parallel and QSPI displays are not implemented for ESP-IDF".into()),
    }
    if let Backlight::Pwm { .. } = &hw.backlight {
        inc.push_str("#include \"driver/ledc.h\"\n");
    }
    let i2c = matches!(hw.touch.as_ref().map(|t| &t.bus), Some(TouchBus::I2c { .. }));
    if i2c {
        inc.push_str("#include \"driver/i2c_master.h\"\n#include \"esp_lcd_panel_io.h\"\n");
    }
    if let Some(t) = &hw.touch {
        let td = touch_driver(&t.driver).and_then(|d| d.esp_lcd.as_ref()).ok_or("touch driver")?;
        inc.push_str(&format!("#include \"esp_lcd_touch.h\"\n#include \"{}\"\n", td.header));
    }
    vars.push(("HW_INCLUDES".to_string(), inc));

    // ---- body -----------------------------------------------------------------------------------------------------
    let mut b = String::new();
    let helper = !hw.helper_chips().is_empty();
    if i2c {
        b.push_str("/* ---- I2C bus (touch controller and helper chip) ---- */\n\nstatic i2c_master_bus_handle_t s_i2c_bus;\n");
        if matches!(&hw.touch, Some(TouchHw { reset: TouchReset::Pca9557 { .. }, .. })) {
            b.push_str("static i2c_master_dev_handle_t s_expander_dev;\n\n/* PCA9557 I/O expander: register 1 = output levels, register 3 = configuration (a 1 makes the pin an input) */\nstatic void expander_write(uint8_t reg, uint8_t value)\n{\n    uint8_t data[2] = {reg, value};\n    i2c_master_transmit(s_expander_dev, data, 2, 100);\n}\n");
        }
        if helper {
            b.push_str("static i2c_master_dev_handle_t s_helper_dev;\n\nstatic esp_err_t helper_send(uint8_t value)\n{\n    return i2c_master_transmit(s_helper_dev, &value, 1, 100);\n}\n");
        }
        b.push('\n');
    }

    // backlight
    b.push_str("/* ---- backlight ---- */\n\n");
    if let Backlight::Pwm { .. } = &hw.backlight {
        b.push_str("#define BACKLIGHT_PWM_HZ   5000\n#define BACKLIGHT_PWM_MAX  1023 /* 10-bit duty */\n\n");
    }
    b.push_str("void display_set_backlight(uint8_t percent)\n{\n");
    match &hw.backlight {
        Backlight::None => b.push_str("    (void)percent; /* this board has no backlight control */\n"),
        Backlight::Gpio { .. } => b.push_str("    if (percent > 100) {\n        percent = 100;\n    }\n    gpio_set_level(BACKLIGHT_PIN, (percent > 0) == (BACKLIGHT_ACTIVE_HIGH != 0));\n"),
        Backlight::Pwm { .. } => b.push_str("    if (percent > 100) {\n        percent = 100;\n    }\n    ledc_set_duty(LEDC_LOW_SPEED_MODE, LEDC_CHANNEL_0, (uint32_t)percent * BACKLIGHT_PWM_MAX / 100);\n    ledc_update_duty(LEDC_LOW_SPEED_MODE, LEDC_CHANNEL_0);\n"),
        Backlight::Controller { .. } => b.push_str("    (void)percent; /* the display controller sets the brightness (not implemented for ESP-IDF) */\n"),
        Backlight::I2cByte { .. } => b.push_str(
            "    if (percent > 100) {\n        percent = 100;\n    }\n    /* some chips count the other way round (0 = brightest), so work with signed numbers */\n    int value = percent == 0 ? BACKLIGHT_OFF : BACKLIGHT_FULL + (100 - percent) * (BACKLIGHT_DIMMEST - BACKLIGHT_FULL) / 100;\n    helper_send((uint8_t)value);\n",
        ),
    }
    b.push_str("}\n\n");

    // power-up
    b.push_str("/* ---- power-up: bus, backlight, touch reset ---- */\n\nstatic void power_up(void)\n{\n");
    if let Backlight::Gpio { .. } = &hw.backlight {
        b.push_str("    gpio_reset_pin(BACKLIGHT_PIN);\n    gpio_set_direction(BACKLIGHT_PIN, GPIO_MODE_OUTPUT);\n");
    }
    if let Backlight::Pwm { .. } = &hw.backlight {
        b.push_str(
            "    ledc_timer_config_t pwm_timer = {\n        .speed_mode = LEDC_LOW_SPEED_MODE,\n        .duty_resolution = LEDC_TIMER_10_BIT,\n        .timer_num = LEDC_TIMER_0,\n        .freq_hz = BACKLIGHT_PWM_HZ,\n        .clk_cfg = LEDC_AUTO_CLK,\n    };\n    ESP_ERROR_CHECK(ledc_timer_config(&pwm_timer));\n    ledc_channel_config_t pwm_channel = {\n        .gpio_num = BACKLIGHT_PIN,\n        .speed_mode = LEDC_LOW_SPEED_MODE,\n        .channel = LEDC_CHANNEL_0,\n        .timer_sel = LEDC_TIMER_0,\n        .duty = 0,\n        .hpoint = 0,\n        .flags.output_invert = (BACKLIGHT_ACTIVE_HIGH == 0),\n    };\n    ESP_ERROR_CHECK(ledc_channel_config(&pwm_channel));\n",
        );
    }
    if let Some(TouchHw { reset: TouchReset::Pin { .. }, .. }) = &hw.touch {
        // the esp_lcd_touch component toggles the reset pin itself (touch_add)
    }
    if i2c {
        b.push_str(
            "    i2c_master_bus_config_t bus_cfg = {\n        .i2c_port = I2C_PORT,\n        .sda_io_num = I2C_PIN_SDA,\n        .scl_io_num = I2C_PIN_SCL,\n        .clk_source = I2C_CLK_SRC_DEFAULT,\n        .glitch_ignore_cnt = 7,\n        .flags.enable_internal_pullup = true,\n    };\n    ESP_ERROR_CHECK(i2c_new_master_bus(&bus_cfg, &s_i2c_bus));\n",
        );
        if helper {
            b.push_str("    i2c_device_config_t helper_cfg = {.dev_addr_length = I2C_ADDR_BIT_LEN_7, .device_address = HELPER_I2C_ADDR, .scl_speed_hz = I2C_SPEED_HZ};\n    ESP_ERROR_CHECK(i2c_master_bus_add_device(s_i2c_bus, &helper_cfg, &s_helper_dev));\n");
        }
        b.push_str("    vTaskDelay(pdMS_TO_TICKS(50));\n");
    }
    if let Some(TouchHw { reset: TouchReset::Pca9557 { .. }, .. }) = &hw.touch {
        b.push_str(
            "    /* Reset the touch controller through the I/O expander (the controller's reset pin is one of its outputs). */\n    i2c_device_config_t expander_cfg = {.dev_addr_length = I2C_ADDR_BIT_LEN_7, .device_address = EXPANDER_I2C_ADDR, .scl_speed_hz = I2C_SPEED_HZ};\n    ESP_ERROR_CHECK(i2c_master_bus_add_device(s_i2c_bus, &expander_cfg, &s_expander_dev));\n    expander_write(3, 0x00); /* configuration: every pin is an output */\n    expander_write(1, 0x00); /* everything low */\n    vTaskDelay(pdMS_TO_TICKS(20));\n    expander_write(1, 1 << EXPANDER_TOUCH_RESET_IO); /* release the reset */\n    vTaskDelay(pdMS_TO_TICKS(100));\n    expander_write(3, 1 << EXPANDER_TOUCH_INT_IO); /* the interrupt pin becomes an input */\n",
        );
    }
    if let Some(TouchHw { reset: TouchReset::I2cByte { .. }, .. }) = &hw.touch {
        b.push_str(
            "    /* Wake the touch controller through the helper chip. If the chip or the controller does not answer yet,\n     * reset it again. */\n    for (int attempt = 0; attempt < 20; attempt++) {\n        if (i2c_master_probe(s_i2c_bus, HELPER_I2C_ADDR, 50) == ESP_OK && i2c_master_probe(s_i2c_bus, TOUCH_I2C_ADDR, 50) == ESP_OK) {\n            break;\n        }\n        helper_send(HELPER_TOUCH_RESET_VALUE);\n        if (HELPER_TOUCH_RESET_INT_PIN >= 0) {\n            /* the interrupt pin low while the controller starts selects its I2C address */\n            gpio_set_direction(HELPER_TOUCH_RESET_INT_PIN, GPIO_MODE_OUTPUT);\n            gpio_set_level(HELPER_TOUCH_RESET_INT_PIN, 0);\n            vTaskDelay(pdMS_TO_TICKS(120));\n            gpio_set_direction(HELPER_TOUCH_RESET_INT_PIN, GPIO_MODE_INPUT);\n        }\n        vTaskDelay(pdMS_TO_TICKS(100));\n    }\n",
        );
    }
    b.push_str("    display_set_backlight(100);\n}\n\n");

    // panel
    match &hw.display.bus {
        Bus::Rgb16(_) => b.push_str(
            "/* ---- the screen: 16-bit RGB panel ---- */\n\nstatic void panel_init(void)\n{\n    esp_lcd_rgb_panel_config_t cfg = {\n        .clk_src = LCD_CLK_SRC_DEFAULT,\n        .timings = {\n            .pclk_hz = LCD_PIXEL_CLOCK_HZ,\n            .h_res = DISPLAY_WIDTH,\n            .v_res = DISPLAY_HEIGHT,\n            .hsync_pulse_width = LCD_HSYNC_PULSE,\n            .hsync_back_porch = LCD_HSYNC_BACK,\n            .hsync_front_porch = LCD_HSYNC_FRONT,\n            .vsync_pulse_width = LCD_VSYNC_PULSE,\n            .vsync_back_porch = LCD_VSYNC_BACK,\n            .vsync_front_porch = LCD_VSYNC_FRONT,\n            .flags.pclk_active_neg = LCD_PCLK_ACTIVE_NEG,\n            .flags.pclk_idle_high = LCD_PCLK_IDLE_HIGH,\n            .flags.de_idle_high = LCD_DE_IDLE_HIGH,\n        },\n        .data_width = 16,\n        .bits_per_pixel = 16,\n        .num_fbs = 1,\n        .bounce_buffer_size_px = DISPLAY_WIDTH * 10, /* keeps the picture steady while the CPU also uses PSRAM */\n        .dma_burst_size = 64,\n        .hsync_gpio_num = LCD_PIN_HSYNC,\n        .vsync_gpio_num = LCD_PIN_VSYNC,\n        .de_gpio_num = LCD_PIN_DE,\n        .pclk_gpio_num = LCD_PIN_PCLK,\n        .disp_gpio_num = -1,\n        .data_gpio_nums = {LCD_PINS_DATA},\n        .flags.fb_in_psram = 1,\n    };\n    ESP_ERROR_CHECK(esp_lcd_new_rgb_panel(&cfg, &s_panel));\n    ESP_ERROR_CHECK(esp_lcd_panel_reset(s_panel));\n    ESP_ERROR_CHECK(esp_lcd_panel_init(s_panel));\n}\n\n",
        ),
        Bus::I80(_) | Bus::Qspi(_) => return Err("8080 parallel and QSPI displays are not implemented for ESP-IDF".into()),
        Bus::Spi(_) => {
            let f = dd.esp_lcd.as_ref().and_then(|e| e.new_fn).ok_or("display driver")?;
            b.push_str(&format!(
                "/* ---- the screen: SPI panel ---- */\n\nstatic bool on_color_sent(esp_lcd_panel_io_handle_t io, esp_lcd_panel_io_event_data_t *event, void *user_ctx)\n{{\n    /* the picture has been sent: LVGL may draw into the buffer again */\n    if (s_disp) {{\n        lv_display_flush_ready(s_disp);\n    }}\n    return false;\n}}\n\nstatic void panel_init(void)\n{{\n    spi_bus_config_t bus_cfg = {{\n        .sclk_io_num = LCD_PIN_SCLK,\n        .mosi_io_num = LCD_PIN_MOSI,\n        .miso_io_num = LCD_PIN_MISO,\n        .quadwp_io_num = -1,\n        .quadhd_io_num = -1,\n        .max_transfer_sz = DISPLAY_WIDTH * LVGL_BUFFER_ROWS * 2,\n    }};\n    const spi_host_device_t host = (spi_host_device_t)(SPI2_HOST + LCD_SPI_HOST);\n    ESP_ERROR_CHECK(spi_bus_initialize(host, &bus_cfg, SPI_DMA_CH_AUTO));\n\n    esp_lcd_panel_io_handle_t io = NULL;\n    esp_lcd_panel_io_spi_config_t io_cfg = {{\n        .dc_gpio_num = LCD_PIN_DC,\n        .cs_gpio_num = LCD_PIN_CS,\n        .pclk_hz = LCD_SPI_HZ,\n        .lcd_cmd_bits = 8,\n        .lcd_param_bits = 8,\n        .spi_mode = 0,\n        .trans_queue_depth = 10,\n        .on_color_trans_done = on_color_sent,\n    }};\n    ESP_ERROR_CHECK(esp_lcd_new_panel_io_spi((esp_lcd_spi_bus_handle_t)host, &io_cfg, &io));\n\n    esp_lcd_panel_dev_config_t panel_cfg = {{\n        .reset_gpio_num = LCD_PIN_RST,\n        .rgb_ele_order = LCD_BGR ? LCD_RGB_ELEMENT_ORDER_BGR : LCD_RGB_ELEMENT_ORDER_RGB,\n        .bits_per_pixel = 16,\n    }};\n    ESP_ERROR_CHECK({f}(io, &panel_cfg, &s_panel));\n    ESP_ERROR_CHECK(esp_lcd_panel_reset(s_panel));\n    ESP_ERROR_CHECK(esp_lcd_panel_init(s_panel));\n    ESP_ERROR_CHECK(esp_lcd_panel_invert_color(s_panel, LCD_INVERT));\n    ESP_ERROR_CHECK(esp_lcd_panel_mirror(s_panel, LCD_FLIP, LCD_FLIP)); /* turned by 180 degrees */\n    ESP_ERROR_CHECK(esp_lcd_panel_set_gap(s_panel, LCD_GAP_X, LCD_GAP_Y));\n    ESP_ERROR_CHECK(esp_lcd_panel_disp_on_off(s_panel, true));\n}}\n\n"
            ));
        }
    }

    // touch
    match &hw.touch {
        None => b.push_str("/* ---- touch: this board has none ---- */\n\nstatic lv_indev_t *touch_add(void)\n{\n    return NULL;\n}\n"),
        Some(t) => {
            let td = touch_driver(&t.driver).and_then(|d| d.esp_lcd.as_ref()).ok_or("touch driver")?;
            let rst = if let TouchReset::Pin { .. } = t.reset { "TOUCH_PIN_RST" } else { "-1" };
            let convert = if t.needs_transform() { format!("        int32_t x = point[0].x;\n        int32_t y = point[0].y;\n{}        data->point.x = x;\n        data->point.y = y;\n", touch_transform_code(hw, "        ")) } else { "        data->point.x = point[0].x;\n        data->point.y = point[0].y;\n".to_string() };
            let (xmax, ymax) = if t.needs_transform() { ("TOUCH_RAW_X_MAX", "TOUCH_RAW_Y_MAX") } else { ("DISPLAY_WIDTH", "DISPLAY_HEIGHT") };
            b.push_str(&format!(
                "/* ---- touch ---- */\n\nstatic esp_lcd_touch_handle_t s_touch;\n\nstatic void touch_read_cb(lv_indev_t *indev, lv_indev_data_t *data)\n{{\n    esp_lcd_touch_point_data_t point[1];\n    uint8_t count = 0;\n    esp_lcd_touch_read_data(s_touch);\n    if (esp_lcd_touch_get_data(s_touch, point, &count, 1) == ESP_OK && count > 0) {{\n{convert}        data->state = LV_INDEV_STATE_PRESSED;\n    }} else {{\n        data->state = LV_INDEV_STATE_RELEASED;\n    }}\n}}\n\nstatic lv_indev_t *touch_add(void)\n{{\n    esp_lcd_panel_io_handle_t io = NULL;\n    esp_lcd_panel_io_i2c_config_t io_cfg = {io_config}();\n    io_cfg.dev_addr = TOUCH_I2C_ADDR;\n    io_cfg.scl_speed_hz = I2C_SPEED_HZ;\n    ESP_ERROR_CHECK(esp_lcd_new_panel_io_i2c(s_i2c_bus, &io_cfg, &io));\n    esp_lcd_touch_config_t cfg = {{\n        .x_max = {xmax},\n        .y_max = {ymax},\n        .rst_gpio_num = {rst},\n        .int_gpio_num = TOUCH_PIN_INT,\n        .levels = {{.reset = 0, .interrupt = 0}},\n        .flags = {{.swap_xy = 0, .mirror_x = 0, .mirror_y = 0}},\n    }};\n    ESP_ERROR_CHECK({new_fn}(io, &cfg, &s_touch));\n    lv_indev_t *touch = lv_indev_create();\n    lv_indev_set_type(touch, LV_INDEV_TYPE_POINTER);\n    lv_indev_set_read_cb(touch, touch_read_cb);\n    return touch;\n}}\n",
                io_config = td.io_config,
                new_fn = td.new_fn,
            ));
        }
    }
    vars.push(("HW_BODY".to_string(), b));

    // how a finished area reaches the screen, and where LVGL draws
    let psram_fb = matches!(hw.display.bus, Bus::Rgb16(_)) && hw.memory.psram.is_some();
    match &hw.display.bus {
        Bus::Rgb16(_) => vars.push(("HW_FLUSH".to_string(), "    esp_lcd_panel_draw_bitmap(s_panel, area->x1, area->y1, area->x2 + 1, area->y2 + 1, px_map);\n    lv_display_flush_ready(disp);\n".to_string())),
        Bus::I80(_) | Bus::Qspi(_) => return Err("8080 parallel and QSPI displays are not implemented for ESP-IDF".into()),
        Bus::Spi(_) => vars.push((
            "HW_FLUSH".to_string(),
            "    /* LVGL's 16-bit colours are little-endian, the screen wants the high byte first */\n    lv_draw_sw_rgb565_swap(px_map, (area->x2 - area->x1 + 1) * (area->y2 - area->y1 + 1));\n    /* the transfer runs in the background; on_color_sent() tells LVGL when it is done */\n    esp_lcd_panel_draw_bitmap(s_panel, area->x1, area->y1, area->x2 + 1, area->y2 + 1, px_map);\n".to_string(),
        )),
    }
    if psram_fb {
        vars.push(("LVGL_BUFFER_ROWS".to_string(), "40".to_string()));
        vars.push(("LVGL_BUFFER_CAPS".to_string(), "MALLOC_CAP_SPIRAM | MALLOC_CAP_8BIT".to_string()));
        vars.push(("LVGL_BUFFER_NOTE".to_string(), "Two buffers of this size are kept in PSRAM.".to_string()));
        vars.push(("LVGL_BUFFER_ERROR".to_string(), "not enough PSRAM for the drawing buffers (is PSRAM enabled?)".to_string()));
    } else {
        vars.push(("LVGL_BUFFER_ROWS".to_string(), "20".to_string()));
        vars.push(("LVGL_BUFFER_CAPS".to_string(), "MALLOC_CAP_DMA | MALLOC_CAP_INTERNAL".to_string()));
        vars.push(("LVGL_BUFFER_NOTE".to_string(), "Two buffers of this size are kept in the chip's own memory.".to_string()));
        vars.push(("LVGL_BUFFER_ERROR".to_string(), "not enough memory for the drawing buffers (lower LVGL_BUFFER_ROWS)".to_string()));
    }

    // ---- build configuration --------------------------------------------------------------------------------------
    let mut deps = String::new();
    if let Some(t) = &hw.touch {
        let td = touch_driver(&t.driver).and_then(|d| d.esp_lcd.as_ref()).ok_or("touch driver")?;
        deps.push_str(&format!("  {}: \"{}\"\n", td.component, td.version));
    }
    vars.push(("HW_DEPENDENCIES".to_string(), deps));

    let mut sdk = format!("CONFIG_IDF_TARGET=\"{}\"\nCONFIG_ESPTOOLPY_FLASHSIZE_{}MB=y\n", ctx.mcu.idf_target, hw.memory.flash_mb);
    sdk.push_str(&format!("CONFIG_ESPTOOLPY_FLASHMODE_QIO=y\nCONFIG_ESPTOOLPY_FLASHFREQ_80M=y\nCONFIG_ESP_DEFAULT_CPU_FREQ_MHZ_{}=y\n", ctx.mcu.cpu_mhz));
    match hw.memory.psram.as_deref() {
        Some("octal") => sdk.push_str("\n# The screen's frame buffer lives in PSRAM.\nCONFIG_SPIRAM=y\nCONFIG_SPIRAM_MODE_OCT=y\nCONFIG_SPIRAM_SPEED_80M=y\nCONFIG_SPIRAM_USE_MALLOC=y\nCONFIG_ESP32S3_DATA_CACHE_LINE_64B=y\n"),
        Some("quad") => sdk.push_str("\n# The screen's frame buffer lives in PSRAM.\nCONFIG_SPIRAM=y\nCONFIG_SPIRAM_MODE_QUAD=y\nCONFIG_SPIRAM_USE_MALLOC=y\n"),
        _ => {}
    }
    vars.push(("HW_SDKCONFIG".to_string(), sdk));
    vars.push(("IDF_TARGET".to_string(), ctx.mcu.idf_target.to_string()));
    // whatever the UI needs on top of the generous defaults in the skeleton (another font, a widget)
    let mut req: Vec<String> = crate::codegen::required_options(ctx.project);
    req.sort();
    req.dedup();
    vars.push(("LV_REQUIRED".to_string(), req.iter().map(|o| format!("CONFIG_{o}=y\n")).collect()));
    // an app partition that fits the flash: leave 1 MB for the bootloader, nvs and the like, at most 8 MB
    let factory_mb = hw.memory.flash_mb.saturating_sub(1).clamp(1, 8);
    vars.push(("FACTORY_SIZE".to_string(), format!("0x{:X}", factory_mb * 0x100000)));

    let files = vec![GeneratedFile { path: "main/display/board_pins.h".into(), content: pins_header(hw).into_bytes(), overwrite: true }];
    Ok(Built { vars, overlay: None, files })
}
