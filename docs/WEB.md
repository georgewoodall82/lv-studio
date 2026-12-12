# LV Studio in the browser

The whole editor also runs as a web page: the same egui editor, with the **real LVGL 9.6** compiled to WebAssembly as
the preview. Nothing is sent to a server; the page only downloads the editor once and then works offline-style on
files you hand it.

## What works

Everything except the AI-agent (MCP) server, which needs a process that listens for connections:

* the design canvas, inspector, outline, styles, variables, animations, components, undo/redo;
* the live simulator (**Run**) with clicks, drags, scrolling and keyboard, rendered by LVGL in the page;
* the New project catalog with all boards, the hardware editor, and **starter projects** (the project is built in
  memory and downloaded as a zip);
* **Export C code** (a zip of the generated files) and **Export screen as PNG**;
* importing images and fonts (button, or drag and drop onto the page), including font subsetting on export;
* opening and saving projects.

## Files in the browser

A page has no disk, so files go in and out like this:

| action | what happens |
|---|---|
| Open project… / drop a file | `.lvstudio`, `.json` or a `.zip` bundle is read into a virtual folder (`lvs_core::vfs`) and opened |
| Save (Ctrl+S) | downloads `<name>.lvstudio`, or `<name>.zip` (the project file plus `assets/`) when the project has images or fonts |
| Export C code (Ctrl+E) | downloads `<name>-ui.zip` |
| Create starter project | downloads `<name>-<framework>.zip` |
| autosave | the project (without its images and fonts) is kept in the browser's local storage every minute; *File ▸ Recover last session* brings it back |

The browser asks before the tab is closed while there are unsaved changes. Projects are the same files as on the desktop:
Save here, open there (or the other way round).

## Hosting

`.github/workflows/pages.yml` builds it on every push to `main` that touches the code and publishes it with the
website: the site is at the root, the editor in `/app/` (`https://<user>.github.io/lv-studio/app/`). Pull requests build
it without deploying. The workflow downloads the wasi-sdk (pinned by SHA-256, cached) and installs the
`wasm-bindgen-cli` that matches `Cargo.lock`. GitHub Pages must be set to "GitHub Actions" as its source (Settings ▸
Pages), which the existing site already uses.

## Building it

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version <the wasm-bindgen version in Cargo.lock>
# wasi-sdk supplies the C compiler front end and wasi-libc (headers, malloc, string functions, vsnprintf, libm)
# that LVGL needs: https://github.com/WebAssembly/wasi-sdk/releases
WASI_SDK=/path/to/wasi-sdk-35.0-x86_64-linux web/build.sh
python3 -m http.server -d web/dist          # open http://localhost:8000
```

`cargo` must use a rustc that has the wasm target (with a distro rustc next to a rustup install, put the rustup
toolchain's `bin` first on `PATH`). The result in `web/dist` is a static site: `index.html`, `lv-studio.js`,
`lv-studio_bg.wasm` (about 15 MB, 6 MB gzipped) and the bundled examples.

## How it works

* **One codebase.** `lv-studio` builds for the desktop and for `wasm32-unknown-unknown`; the differences are small
  `cfg(target_arch = "wasm32")` branches in `app.rs`, `dialogs.rs`, `newproject.rs`, `preview.rs`, `settings.rs`, plus
  `web.rs` (start-up, file picker, download, local storage, unload guard). The desktop-only parts are the MCP server
  (`lvs-mcp`), `rfd` (native dialogs), `dirs`, the CLI and the worker process.
* **The simulator runs in the page.** On the desktop LVGL runs in a child process (`lvs-sim::client`). A browser has
  no processes or threads here, so `lvs-sim::local::Sim` has the same interface but calls the `Engine` directly (a
  render takes a few milliseconds). `Preview` renders on the spot instead of on a thread.
* **LVGL's C code builds with wasi-sdk's clang and wasi-libc** (`CC_wasm32_unknown_unknown`, linked into the Rust
  module). The libc's WASI imports (stdio, sleep) are never reached; `web/build.sh` replaces them with a stub, because
  wasm-bindgen would otherwise emit bare module imports a browser cannot resolve.
* **`lvgl-sys/build.rs` passes `-fvisibility=default` to bindgen.** clang makes symbols hidden on wasm targets and
  bindgen silently skips functions that are not visible, which left the bindings without any `lv_*` function.
* **Virtual files (`lvs_core::vfs`).** Every read and write of project, asset and export files goes through it:
  `std::fs` natively, an in-memory tree in the browser. Opened projects live in `/open/<n>`, the untitled one in
  `/project`, starter projects are built in `/starter` and zipped. Keep new file access on `vfs`.
* **Clocks.** `std::time::Instant`/`SystemTime` panic on `wasm32-unknown-unknown`; the crates use `web-time`.

## Limits

* No MCP server (agents can use the desktop app or `lv-studio mcp` on a file).
* Images and fonts are not in the autosave snapshot (only in the Save download).
* The first load downloads about 6 MB; later visits come from the browser cache.
* Starter projects and exports are downloads, so there is no "export folder" setting in the browser.
* Only tried in Chromium so far (the built-in browser of the development setup); Firefox and Safari are untested.
