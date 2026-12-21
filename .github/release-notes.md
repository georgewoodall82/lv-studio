## LV Studio 0.6.2

- Project settings ▸ Hardware has a Board picker now, with all the catalog boards grouped by vendor (including the Sunton ESP32-4848S040) and a Custom display option. Board projects show their preset hardware straight away and the first edit saves a custom copy, with Reset to board preset to go back. There's also a Hardware entry in the Project menu now.
- The ESPHome init sequence box takes multiple lines properly now. It was resetting the draft every frame so pressing Enter never stuck a new line.
- Changing the display preset clears old custom hardware instead of leaving it attached, and board/custom hardware plus the init sequence stay put when you save and reopen a project.
- ESPHome image exports use the new `image: - platform: file` format, so the deprecation warning is gone.
- MCP has a `list_boards` tool and `set_display` takes `board` now.
- Thanks to @ageurtse for the reports!
