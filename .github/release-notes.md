## LV Studio 0.5.1

- Renaming widgets in the inspector actually works now: type a new name and press Enter or click away (Escape cancels). Before, typed characters got dropped as you went and the rename never stuck. Same fix for shared style names and asset names.
- The LVGL theme in Project ▸ LVGL theme has a Name field now, so you can label your theme. It's optional and saved with the project.
- All LVGL style states are selectable in the Style tab now: alt, checked, focused, focus key, edited, hovered, pressed, scrolled, disabled and user 1-4. They combine with `+` like before, and export to C, MicroPython, CircuitPython and ESPHome (ESPHome takes one state per block, so multi-state selectors keep the first one and warn). Thanks to @ageurtse for the reports!
