## LV Studio 0.6.1

- Shared styles can hold separate values for each part/state now, like a button style with base, pressed and checked blocks (similar to the ESPHome theme YAML). The shared style editor has Part and State chips and lists the blocks you've made, and applying the style applies all of its blocks.
- The widget Style tab is clearer about states too: it lists the state blocks the widget has, marks the chips that already have values, and shows `+ Set` on unset properties. Default is the base look and other states are separate blocks.
- Shared styles on states/parts now export to ESPHome as nested `pressed:`/`checked:`/`items:` blocks instead of being skipped. Theme and component bundles carry the state blocks too.
- MCP `create_style` and `update_style` take an optional `selector` now.
- Thanks to @ageurtse for the feedback!
