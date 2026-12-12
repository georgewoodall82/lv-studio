## What's new in 0.3.1

**Fonts are cut down on export.** A custom TTF used to be exported whole, so a single font could add hundreds of
kilobytes (a CJK font, several megabytes) to your firmware. Now the exported font keeps only the glyphs for the
characters in your UI's text (labels, dropdown and roller options, tab names, format strings, variable start values)
plus printable ASCII, so text your code builds at run time still works. Inter goes from 877 KB to a few kilobytes.
Kerning is kept. Existing projects get this automatically.

* In the Assets tab, a font has an **Export only the characters used** switch and an **Extra characters** field for
  non-ASCII text your own code sets at run time (for example `äöüß`). Turn the switch off to export the whole file.
* MCP: `add_asset` takes `subset` and `keep_chars`, and the new `set_asset` tool changes them later.
* A font that cannot be cut down (such as a `.ttc` collection) is exported whole, with a warning.
* The preview still draws with the whole font, so text using a character you did not list in *Extra characters* looks
  right in the editor but is blank on the device.

**How well is it tested?** A test renders text in real LVGL with the whole font and with the cut-down font and the
pixels are identical; the generated C still compiles for every LVGL version. As in 0.3.0, the new boards have been
compiled but not run on real hardware (only the CrowPanel Advance 7.0″ has).

---

Installers for Linux, macOS and Windows. See the [install instructions](https://github.com/georgewoodall82/lv-studio#install) for details.

| Platform | File |
|---|---|
| Linux | `LV-Studio-x86_64.AppImage`, `lv-studio-linux-x86_64.deb`, `lv-studio-linux-x86_64.rpm` |
| macOS (Apple silicon) | `LV-Studio-macOS-arm64.dmg` |
| macOS (Intel) | `LV-Studio-macOS-x86_64.dmg` |
| Windows (64-bit) | `LV-Studio-Windows-x64-setup.exe` |

**The macOS and Windows installers are not code-signed**, so macOS Gatekeeper and Windows SmartScreen will warn on first launch. The install instructions explain how to open them. SHA-256 checksums are in `SHA256SUMS.txt`.

**Platform status:** developed and tested on Linux. The Windows and macOS builds are compiled and smoke-tested in CI (command line export and render) but have had little testing with the graphical editor on real machines. Please open an issue for anything that misbehaves.
