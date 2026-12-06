<h1 align="center"><span>LV</span> Studio</h1>

<p align="center"><b>A visual UI designer for <a href="https://lvgl.io">LVGL</a> — in Rust.</b><br>
Drag, style and wire up embedded UIs on a canvas that is rendered by the <i>real</i> LVGL library,<br>
then export clean C code. Comes with an MCP server so AI agents can design alongside you.</p>

<p align="center"><img src="docs/screenshots/editor-dark.png" alt="LV Studio editing a 3D printer UI" width="900"></p>

## Why

SquareLine Studio and EEZ Studio are the tools people reach for to design LVGL UIs. LV Studio is an open, scriptable
alternative built around one idea: **the preview must never lie**.

* The canvas is drawn by **LVGL 9.6 itself** (compiled in, run in a sandboxed worker process) — same fonts, same
  anti-aliasing, same flex/grid layout, same theme, same pixels as on your device.
* The **code generator and the preview execute the same instruction list**. What you see is literally the sequence of
  `lv_*` calls that gets written to your `.c` files.
* Everything the GUI can do, an **AI agent can do over MCP** — on the very document you have open.

## Features

| | |
|---|---|
| **Design** | Infinite canvas with rulers, grid, snapping guides, zoom/pan, resize handles, multi-select, align & distribute, in-place text editing, drag-and-drop from the widget palette, reorder by dragging in the hierarchy |
| **Widgets** | 27 LVGL 9 widgets (plus list items, tabs and tiles): container, label, button, image, line, switch, checkbox, slider, dropdown, roller, text area, spinbox, keyboard, button matrix, arc, bar, LED, spinner, scale, chart, table, QR code, calendar, list, tab view, tile view, message box … |
| **Layout** | Absolute positioning with 9-point alignment, **flex** and **grid** layouts, percent/content sizing, per-child grow & cells |
| **Styling** | Full LVGL style model — 69 properties, every part (`main`, `indicator`, `knob`, …) × state (`pressed`, `checked`, `disabled`, …), gradients, shadows, outlines, transforms; **shared styles**; Material palette picker; custom TTF fonts |
| **Behaviour** | Events → actions (change screen with transition, set text/value, show/hide, add/clear state, play animation, call your C function), **variables** with data bindings (LVGL subjects), **animations** |
| **Reuse** | Components (linked prefabs), copy/paste, duplicate, wrap in container |
| **Assets** | PNG/JPG/BMP/GIF/WebP → LVGL image arrays (ARGB8888, RGB565, RGB565A8, RGB888, L8, A8) or files; TTF/OTF via tiny_ttf |
| **Simulate** | Press **F5**: the real LVGL runtime runs inside the editor — click, drag, type, switch screens, watch animations |
| **Export** | LVGL 9 C: `ui.c/h`, one file per screen, styles, images, fonts, helpers, CMake, and a user-owned `ui_events.c` that is never overwritten |
| **Devices** | 21 display presets (round, portrait, 7″ …) or any custom size, light/dark LVGL theme, RGB565/ARGB preview formats |
| **AI** | MCP server: 50+ tools, a design guide, prompts. Agents render screenshots, click through the UI, validate and export |
| **Quality of life** | Undo/redo, command palette (Ctrl+K), crash isolation (the renderer lives in its own process), recovery snapshots, light & dark editor themes |

<p align="center"><img src="docs/screenshots/gallery.png" alt="Widget gallery rendered by LVGL" width="760"><br>
<sub>examples/widget-gallery.lvstudio — every widget, rendered by LVGL itself</sub></p>

<p align="center"><img src="docs/screenshots/printer-screens.png" alt="3D printer example, five screens" width="900"><br>
<sub>examples/printer.lvstudio — five linked screens with live bindings, presets and a pulsing status LED</sub></p>

<p align="center"><img src="docs/screenshots/editor-light.png" alt="Light editor theme" width="900"><br>
<sub>Light and dark editor themes; the canvas always shows LVGL's own rendering</sub></p>

<p align="center">
<img src="docs/screenshots/shot2.png" width="440"> <img src="docs/screenshots/shot3.png" width="440">
</p>
<p align="center">
<img src="docs/screenshots/shot5.png" width="440"> <img src="docs/screenshots/shot4.png" width="440">
</p>

## Install

LV Studio is built from source with Rust; there is nothing else to install, because LVGL is vendored and compiled
by the build. The first build takes a few minutes. You need three things on every platform: a **Rust toolchain**, a
**C compiler**, and **libclang** (used by `bindgen`).

### Linux

```bash
# Rust (any distro)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Debian / Ubuntu
sudo apt install build-essential pkg-config libclang-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev libx11-dev libxcursor-dev libxi-dev libxrandr-dev
# Fedora
sudo dnf install gcc clang-devel libxkbcommon-devel wayland-devel mesa-libGL-devel libX11-devel libXcursor-devel libXi-devel libXrandr-devel
# Arch
sudo pacman -S base-devel clang libxkbcommon wayland libx11 libxcursor libxi libxrandr
```

### macOS

```bash
xcode-select --install                 # compiler + libclang
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Windows

In PowerShell:

```powershell
winget install Rustlang.Rustup                       # Rust (MSVC toolchain)
winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
winget install LLVM.LLVM                             # libclang
[Environment]::SetEnvironmentVariable("LIBCLANG_PATH", "C:\Program Files\LLVM\bin", "User")
```

Open a new terminal afterwards so the environment variable is picked up.

### Build and run

```bash
git clone https://github.com/georgewoodall82/lv-studio.git
cd lv-studio
cargo install --path crates/lv-studio --locked    # installs `lv-studio` into ~/.cargo/bin (Windows: %USERPROFILE%\.cargo\bin)
lv-studio                                         # open the editor
```

Or run it straight from the checkout without installing:

```bash
cargo run --release                                      # open the editor
cargo run --release -- examples/thermostat.lvstudio      # multi-screen dark UI with bindings & animation
cargo run --release -- examples/printer.lvstudio         # 3D printer touch UI: 5 screens, 800 × 480
cargo run --release -- examples/widget-gallery.lvstudio  # every widget on four screens
```

The editor is an [egui](https://github.com/emilk/egui) app (X11 or Wayland on Linux). The command line and the MCP
server also run headless. LVGL v9.6.0 (MIT) lives in `third_party/lvgl`, so no system LVGL is needed.

> **Platform status:** developed and tested on Linux. The Windows and macOS steps above are what the build needs on
> paper, but they have not been verified on those systems yet. If something fails there, please open an issue with
> the error output.

### Command line

```bash
lv-studio                                    # editor
lv-studio PROJECT.lvstudio                   # open a project
lv-studio export PROJECT -o ui/              # generate C code
lv-studio render PROJECT --screen home -o home.png --scale 2
lv-studio validate PROJECT
lv-studio new "My UI" --size 800x480 --template thermostat   # or: blank, hello, printer
lv-studio mcp [PROJECT] [--http 7421]        # MCP over stdio (headless)
```

## Using the generated code

```c
#include "ui.h"

lv_init();
/* ... create your display and input devices ... */
ui_init();                       /* builds every screen and loads the first one */
lv_label_set_text(ui_temp_label, "22°");   /* widgets are globals: ui_<name> */
lv_subject_set_int(ui_var_target_temp, 23); /* variables drive bound widgets (LVGL 9.6: pointer; before 9.6: &ui_var_target_temp) */
```

* Add the output folder to your build (a `CMakeLists.txt` is included; ESP-IDF projects can export a component instead)
  and apply the `lv_conf.h` options listed in the generated `README.md` (for example `LV_USE_OBSERVER` for bindings
  and `LV_USE_TINY_TTF` for custom fonts).
* **Choose your LVGL version per project** (*Project ▸ Export settings ▸ LVGL version*, 9.0 – 9.6). The exported
  code then uses exactly the API of that release: no deprecated calls on 9.6, the older names on 9.1 – 9.5. Variables and
  bindings need 9.1+. The preview always runs the bundled LVGL 9.6.
* Pick the display **colour format** (e.g. RGB565) under *Project ▸ Display & device*: the preview renders in it, so gradients
  show the banding your device will have.
* `ui_events.c` is created once and then belongs to you: put the bodies of your `Call C function` actions there. Prefer your own files (or a `main.cpp`)? Turn off *Event stubs* in Project settings; the prototypes stay in `ui_events.h`.

## AI agents (MCP)

Start the editor and connect any MCP client to `http://127.0.0.1:7421/mcp`:

```bash
claude mcp add --transport http lv-studio http://127.0.0.1:7421/mcp
```

or run it headless: `lv-studio mcp project.lvstudio`. Agents can read the project, add and restyle widgets (atomic
`batch` edits, one undo step), **render screenshots with the real LVGL**, drive the simulator to test navigation, validate
and export. See [docs/MCP.md](docs/MCP.md) for the full tool reference. The server only accepts local connections.

## How it works

```
 project (.lvstudio, JSON) ──► lvs-core ── emit ──► IR: a list of lv_* calls
                                   │                     │
                                   │                     ├─► codegen ─► C files for your firmware
                                   │                     └─► lvs-sim  ─► real LVGL (child process) ─► pixels + widget bounds
                                   ▼
                      egui editor  ◄─────────────►  MCP server (stdio / HTTP)   both edit the same Session
```

| crate | role |
|---|---|
| `crates/lvgl-sys` | Builds the vendored LVGL, generates bindings and a name→function dispatcher from them |
| `crates/lvs-core` | Document model, widget/style catalog, editing operations, undo, IR emission, C generation, validation |
| `crates/lvs-sim` | Runs the IR against LVGL in a worker process; frames, hit-testing rectangles, live input |
| `crates/lvs-mcp` | MCP server (JSON-RPC over stdio and loopback HTTP) |
| `crates/lv-studio` | The egui application and the CLI |

Because LVGL is C with global state, it runs in `lv-studio --sim-worker` (the editor re-executes itself); if a
widget configuration ever crashes LVGL the editor shows a message, restarts the worker and keeps your work.

The project file is plain JSON, see [docs/PROJECT_FORMAT.md](docs/PROJECT_FORMAT.md).

## Tests

```bash
cargo test --workspace -- --test-threads=1
```

includes end-to-end checks that every widget renders without LVGL errors, that every call the generator can emit exists
in LVGL, that the **generated C compiles** against the LVGL headers with `-Wall -Wextra`, that clicks in the simulator
change state and navigate, and a scripted MCP session.

## Status

LV Studio is young. It covers the day-to-day LVGL design workflow end to end, but a few things are not there yet:
LVGL's `menu`, `win`, `span`, `canvas`, `animimg` and `imagebutton` widgets, styling of sub-objects such as the drop-down
list popup, translations and MicroPython output. Windows and macOS builds have not been verified yet. Issues and pull
requests are welcome.

## License

MIT for LV Studio. LVGL (MIT), Inter and JetBrains Mono (SIL OFL 1.1) and the Lucide icons (ISC) are bundled — see
[THIRD_PARTY.md](THIRD_PARTY.md).
