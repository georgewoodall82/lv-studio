## LV Studio 0.4.4

- Fixed ESPHome builds failing with "'lv_arc_class' was not declared in this scope" (and the same for slider and bar). `ui_helpers.h` now only touches the widgets ESPHome has switched on, so a UI with animations or toggles but no arc, slider or bar compiles.
