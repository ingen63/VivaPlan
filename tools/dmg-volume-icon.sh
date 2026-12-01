#!/usr/bin/env bash
# Replaces the volume icon of a finished macOS disk image. Tauri's bundle_dmg.sh always uses the app icon for the
# volume; VivaPlan shows the app tile on a drive instead (crates/app/icons/dmg-volume.icns, from dmg-volume.svg).
# Usage: tools/dmg-volume-icon.sh <file.dmg> [<icon.icns>]   (macOS: hdiutil, SetFile)
# The image is converted to a writable copy, the icon replaced, and compressed again (UDZO) in place; everything
# else in the image (app, link to /Applications) stays as it is.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
dmg="$1"
icns="${2:-$root/crates/app/icons/dmg-volume.icns}"
[ -f "$dmg" ] || { echo "no disk image: $dmg" >&2; exit 1; }
[ "$(head -c 4 "$icns")" = icns ] || { echo "not an icns file: $icns" >&2; exit 1; }
tmp="$(mktemp -d)"
mnt="$tmp/mnt"
mkdir "$mnt"
cleanup() { hdiutil detach "$mnt" -quiet 2>/dev/null || true; rm -rf "$tmp"; }
trap cleanup EXIT
hdiutil convert "$dmg" -quiet -format UDRW -o "$tmp/rw.dmg"
hdiutil attach "$tmp/rw.dmg" -quiet -nobrowse -noverify -mountpoint "$mnt"
cp "$icns" "$mnt/.VolumeIcon.icns"
SetFile -c icnC "$mnt/.VolumeIcon.icns"
SetFile -a C "$mnt"
sync
hdiutil detach "$mnt" -quiet
hdiutil convert "$tmp/rw.dmg" -quiet -format UDZO -imagekey zlib-level=9 -ov -o "$tmp/out.dmg"
mv "$tmp/out.dmg" "$dmg"
echo "volume icon replaced: $dmg"
