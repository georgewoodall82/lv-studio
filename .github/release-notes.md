## LV Studio 0.4.6

- Linking an Integer variable to a Home Assistant on/off entity (`switch.*`, `light.*`, `input_boolean.*`, `fan.*` or `binary_sensor.*`) with no attribute now reads it as a real on/off `binary_sensor`, so switches on the panel follow Home Assistant instead of getting a numeric sensor that can't read `on`/`off`.
- On/off links can be two-way now. Tick **Send changes to Home Assistant** and flipping the switch on the display sends `switch.turn_on` / `switch.turn_off` (or the entity domain's equivalent) after the usual 450 ms pause, and Home Assistant's new state comes back to the panel. `binary_sensor` entities and attribute links like a light's brightness stay read-only.
- Thanks to @ageurtse for the report and the YAML!
