## LV Studio 0.4.7

- On/off Home Assistant links now pick up the entity's current state as soon as the panel connects after boot. The exported `binary_sensor` sets `trigger_on_initial_state: true`, so the switch shows Home Assistant's state straight away instead of staying at its local default until the entity gets toggled once. Thanks to @ageurtse for testing!
- On/off links (`switch.*`, `light.*`, `input_boolean.*`, `fan.*`) now send `turn_on` / `turn_off` straight away with no 450 ms wait. Sliders, arcs and the numeric links (`input_number`, `climate` temperature) still wait 450 ms so dragging and repeated presses only send one action.
- Docs: added a note that using a **Button** as an on/off switch needs **Checkable** ticked under Behavior ▸ Flags or it won't toggle its checked state.
