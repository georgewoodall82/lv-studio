## LV Studio 0.4.9

- Stop the editor losing the **Send changes to Home Assistant** tick when you edit a link. Changing the entity, the attribute or clicking the climate Setpoint/Room/Status buttons used to quietly turn it off, so no `ui_send_*` script got generated and nothing was sent. The tick stays put now; if you move a link to something that can't take writes, the editor shows its warning instead of dropping the tick.
- Clearer hint when a writable link is left read-only: "Read only. Tick Send changes to let the panel control it." Light brightness also shows it's 0-100%.
- If you're on 0.4.8 with a brightness or climate link that isn't sending: tick **Send changes to Home Assistant** after setting the entity/attribute, re-export and flash. Thanks to @ageurtse for reporting!
