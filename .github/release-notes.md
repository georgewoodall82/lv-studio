Installers for Linux, macOS and Windows. See the [install instructions](https://github.com/georgewoodall82/lv-studio#install) for details.

| Platform | File |
|---|---|
| Linux | `LV-Studio-x86_64.AppImage`, `lv-studio-linux-x86_64.deb`, `lv-studio-linux-x86_64.rpm` |
| macOS (Apple silicon) | `LV-Studio-macOS-arm64.dmg` |
| macOS (Intel) | `LV-Studio-macOS-x86_64.dmg` |
| Windows (64-bit) | `LV-Studio-Windows-x64-setup.exe` |

**The macOS and Windows installers are not code-signed**, so macOS Gatekeeper and Windows SmartScreen will warn on first launch. The install instructions explain how to open them. SHA-256 checksums are in `SHA256SUMS.txt`.

**Platform status:** developed and tested on Linux. The Windows and macOS builds are compiled and smoke-tested in CI (command line export and render) but have had little testing with the graphical editor on real machines. Please open an issue for anything that misbehaves.
