//! Text served to agents: server instructions, the design guide resource and prompts.

pub const INSTRUCTIONS: &str = "\
LV Studio is a visual UI designer for LVGL 9 (embedded GUI library). You edit a project made of \
screens containing a tree of widgets, then export C code. Pixels are rendered by the real LVGL \
library, so `render_screen` shows exactly what the device will show.\n\
\n\
Workflow: 1) `get_project` to see the display size, screens, styles and variables. 2) `get_catalog` \
(optionally with `kind`) to learn a widget's properties and enum values. 3) Build the UI with \
`add_widget` / `update_widget` / `set_style`, or send many edits atomically with `batch`. \
4) ALWAYS check your work with `render_screen` and iterate. 5) `validate`, then `export_code`.\n\
\n\
Widgets are referenced by name (unique, a C identifier) or numeric id. Colors are \"#RRGGBB\". \
Sizes are pixels, \"50%\" or \"content\". Positions are relative to the parent's content area; \
`align` (e.g. \"center\", \"top_right\") plus x/y offsets position a widget inside its parent. \
Containers can use flex or grid layouts (`layout`), which then control children positions.\n\
Read the `lvstudio://guide` resource for design conventions.";

pub const GUIDE: &str = r#"# LV Studio design guide for agents

## Model
* A **project** has a display (width x height, optionally round), a theme (LVGL default theme with primary/secondary colour, dark or light), **screens**, shared **styles**, **variables** (LVGL subjects), **assets** (images, TTF fonts), **animations** and **components**.
* A **screen** is the root widget of a tree. Children are positioned relative to their parent's content area (inside padding).
* A navigation or status bar that belongs on every screen goes in the **shared layer** (`add_screen` with `shared_layer: true`), not in each screen. Give nav buttons `current_on` = the screen they open, and style their `checked` state.
* Every widget has: `name`, `kind`, `x`, `y`, `w`, `h`, `align`, `props` (widget specific), `styles` (local style per `part[:state]` selector), `style_refs` (shared styles), `flags`, `states`, `layout`, `events`, `bindings`, `children`.

## Styling
* Style properties: see `get_catalog` -> `style_properties` (bg_color, radius, border_*, shadow_*, pad_*, text_color, text_font, arc_*, ...).
* Selector `main` is the widget body, `indicator`, `knob`, `items`, `selected`, `cursor`, `scrollbar` are parts. Add states with a colon: `main:pressed`, `indicator:checked`, `knob:pressed+focused`.
* A shared style has a base block (`properties`, selector `main`) plus optional selector blocks (`blocks`, e.g. `main:pressed`, `items:checked`). `create_style` and `update_style` take an optional `selector` to edit a block; `apply_style` with selector `main` applies the base and all blocks together and removes matching widget-local overrides (returned as `removed`).
* The LVGL default theme already styles every widget; only override what you want to change.
* Fonts: `montserrat_8..48` (even sizes), `unscii_8`, `unscii_16`, or a TTF asset as `ttf:<asset>:<px>`.
* Symbols (icons) are glyphs of the built-in Montserrat fonts. In `text` use the private-use characters returned by `get_catalog` -> `symbols` (name list) via the `{name}` token form: writing `"text": "{wifi} Network"` is converted automatically.

## Layout
* `layout: {kind: "flex", flow: "row"|"column"|"row_wrap"..., main: "space_between", cross: "center", track: "auto"}`; child `cell: {grow: 1}` makes it expand.
* `layout: {kind: "grid", cols: ["100","1fr","2fr"], rows: ["content","1fr"]}`; child `cell: {col, row, col_span, row_span, x_align: "stretch", y_align: "center"}`.
* Children of a flex/grid container ignore `x`/`y` unless they have the `floating` flag.
* `cross` alone is enough to centre a single row/column across its size: `track` defaults to `"auto"`, which follows `cross` (and is `start` for wrapped flows). Set `track` explicitly only for wrapped flows or unusual cases.
* `cross: "baseline"` lines up the text baselines of the labels in a row (LVGL has no native baseline alignment; it is emulated, so avoid hand-tuned bottom margins).
* Gauges: arc `display_only: true` hides the knob and ignores touch, `show_indicator: false` draws only the background track. Charts: `show_points: false` hides the dot on every data point.
* Use `"w": "100%"` for responsive sizing. Containers (`container`) are transparent only if you set `bg_opa: 0` and `border_width: 0`.
* Disable scrolling on containers that hold fixed layouts: `flags: {scrollable: false}`.

## Interaction
* Events: `add_event` with a trigger (`clicked`, `value_changed`, `screen_loaded`...) and an action (`change_screen`, `set_text`, `set_value`, `show`, `hide`, `toggle_visibility`, `add_state`, `set_variable`, `increment_variable`, `play_animation`, `call_function`).
* Variables are `int`, `float` (three decimal places; use it for steps like 0.5) or `string`. `increment_variable` takes a number `delta`, fractional only for a float.
* Variables bind to widgets (`bind`): label `text` (printf format e.g. `"%d%%"`), `value` of arc/slider/roller/dropdown, `checked` state.
* For ESPHome exports, set a widget's `home_assistant_action` (`{"action": "scene.turn_on", "entity": "scene.movie_night"}`) to call a Home Assistant action on click, or `null` to clear it (`scene.activate` is accepted as an alias for `scene.turn_on`).
* `simulate` clicks widgets in the real runtime and returns a screenshot, which is the best way to test navigation.

## Good practice
* Design for the project's display size; check bounds with `render_screen` (it also returns widget bounds).
* Keep widget names meaningful (`btn_start`, `lbl_temperature`): they become C identifiers `ui_<name>`.
* Prefer shared styles (`create_style` + `apply_style`) for anything used more than twice.
* Use `batch` for multi-step edits: it is atomic and a single undo step.
"#;

pub fn design_screen_prompt(description: &str, screen: &str) -> String {
    format!(
        "Design the LVGL screen `{screen}` in the open LV Studio project.\n\nBrief: {description}\n\n\
Steps: call `get_project` for the display size and existing styles, then `get_catalog` for any widget you are unsure about. \
Build the screen with `batch` (one atomic call is best), render it with `render_screen`, and refine until it looks polished: \
consistent spacing (multiples of 4 or 8 px), a clear visual hierarchy, readable contrast and nothing clipped. \
Finish with `validate`."
    )
}
