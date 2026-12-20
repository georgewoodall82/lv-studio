## LV Studio 0.4.8

- Light brightness links are two-way now. Link an Integer variable to a `light.*` entity with attribute `brightness` and it reads as 0-100%, scaled from Home Assistant's 0-255, instead of the raw value. The export also follows the light's on/off state, so off shows 0 and the panel picks up the current level as soon as it connects on boot.
- Tick **Send changes to Home Assistant** on a brightness link and moving a Slider or Arc sends `light.turn_on` with `brightness_pct`, or `light.turn_off` at 0, after the usual 450 ms pause. Read-only brightness links work too, they just follow the light. Other attributes like `color_temp` stay read-only. Thanks to @ageurtse for the idea and the YAML!
- Docs updated for brightness links and the old "attributes stay read-only" notes now say light brightness is the exception.
