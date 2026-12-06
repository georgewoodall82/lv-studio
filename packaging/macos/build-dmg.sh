#!/usr/bin/env bash
# Wraps a release binary into "LV Studio.app" and a drag-to-Applications disk image (macOS only).
#
#   usage: build-dmg.sh VERSION PATH/TO/lv-studio OUT.dmg
#
# The app is ad-hoc signed (no Apple developer account), so macOS asks the user to confirm the first
# launch; see the install instructions.
set -euo pipefail

VERSION=$1; BIN=$2; OUT=$3
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
WORK=$(mktemp -d); trap 'rm -rf "$WORK"' EXIT
APP="$WORK/dmg/LV Studio.app"

mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
install -m755 "$BIN" "$APP/Contents/MacOS/lv-studio"
sed "s/@VERSION@/$VERSION/g" "$ROOT/packaging/macos/Info.plist" > "$APP/Contents/Info.plist"

# .icns from the 1024 px master
ICONSET="$WORK/lv-studio.iconset"; mkdir -p "$ICONSET"
for s in 16 32 128 256 512; do
  sips -z $s $s "$ROOT/packaging/icons/lv-studio-1024.png" --out "$ICONSET/icon_${s}x${s}.png" >/dev/null
  sips -z $((s*2)) $((s*2)) "$ROOT/packaging/icons/lv-studio-1024.png" --out "$ICONSET/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/lv-studio.icns"

mkdir -p "$APP/Contents/Resources/examples"; cp "$ROOT"/examples/*.lvstudio "$APP/Contents/Resources/examples/"
codesign --force --deep --sign - "$APP"

ln -s /Applications "$WORK/dmg/Applications"
mkdir -p "$(dirname "$OUT")"; rm -f "$OUT"
hdiutil create -volname "LV Studio" -srcfolder "$WORK/dmg" -ov -format UDZO "$OUT" >/dev/null
echo "built $OUT"
