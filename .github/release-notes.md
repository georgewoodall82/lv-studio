## LV Studio 0.6.3

- Buttons can call a Home Assistant action on press now, so scene buttons are easy: select the button, open Interactions, tick **Call Home Assistant action**, set Action to `scene.turn_on` and Entity ID to your scene (like `scene.movie_night`). It runs when the button is clicked while connected to Home Assistant and works alongside normal click events and Expose tap. Other actions like `script.turn_on` or `light.toggle` work too, and MCP takes `home_assistant_action` on `add_widget` / `update_widget`.
- Fixed shared styles with pressed/checked blocks not properly applying to buttons. Applying a shared style now removes the widget's local style blocks that the shared style replaces, so editing the style's pressed/checked blocks actually changes the button. Creating a shared style from a widget moves all of its state blocks into the new style too, not just the base look.
- If an older project still has local blocks shadowing a shared style, the Style tab shows an "Overrides shared style" warning with a **Use shared style** button to clean it up.
- Thanks to @ageurtse for the reports and the test files!
