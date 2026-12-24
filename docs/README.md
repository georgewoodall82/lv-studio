# LV Studio documentation

LV Studio is a visual designer for LVGL 9 user interfaces. Lay out screens on a canvas rendered by the real LVGL library, wire up behaviour, try it in a built-in simulator, then export code for LVGL C, MicroPython, CircuitPython or ESPHome.

New here? Start with the [getting started guide](GETTING_STARTED.md). It goes from a fresh install to a small thermostat screen running in exported code in about fifteen minutes.

## Guides

| Guide | What it covers |
|---|---|
| **[Getting started](GETTING_STARTED.md)** | Install, create a project, find your way around the editor, build a thermostat screen, save, simulate, export and run the code |
| **[Connect a display to Home Assistant](HOME_ASSISTANT.md)** | Export as ESPHome, link variables to sensors, sliders, switches and thermostats, switch a lamp from the panel, and send button taps to automations |
| **[Export targets](EXPORT_TARGETS.md)** | What each export writes, how widgets, styles, variables and events map, and what is tested |

## Reference

| Page | What it covers |
|---|---|
| [MCP reference](MCP.md) | Every tool, resource and prompt of the AI-agent server |
| [Project format](PROJECT_FORMAT.md) | The `.lvstudio` JSON file: screens, widgets, styles, variables, animations, assets and Home Assistant links |
| [LV Studio in the browser](WEB.md) | The web build: what works, how files go in and out, and how it is hosted |
| [Building from source](BUILDING.md) | Toolchain setup per platform, building, tests and the installers |

## Examples

Three example projects ship with LV Studio. Open them from **File ▸ Open example**, the welcome screen, or the [`examples/`](../examples) folder.

| Example | What is in it |
|---|---|
| [`printer.lvstudio`](../examples/printer.lvstudio) | The Forge X1 3D printer UI: five 800 × 480 screens with one navigation bar on the shared layer, variables, bindings, animations and shared styles |
| [`thermostat.lvstudio`](../examples/thermostat.lvstudio) | A dark, multi-screen thermostat with an arc dial, setpoint buttons, bindings and animations. It is the starting point for the [Home Assistant thermostat recipe](HOME_ASSISTANT.md#try-the-thermostat-climate) |
| [`widget-gallery.lvstudio`](../examples/widget-gallery.lvstudio) | One of every widget across four screens, handy for copying a starting point |

![The five screens of the Forge X1 example](screenshots/printer-screens.png)

## Reading this online

These pages are also on the LV Studio website at [georgewoodall82.github.io/lv-studio/docs/](https://georgewoodall82.github.io/lv-studio/docs/), and the [README](../README.md) has the feature tour, install links and starter project details.

Found something wrong, or a step that did not work? [Open an issue](https://github.com/georgewoodall82/lv-studio/issues). Issues and pull requests are welcome.
