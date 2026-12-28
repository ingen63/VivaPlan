#!/usr/bin/env bash
# #498: Builds the web version: a folder of static files for any web server (`make web`).
#
# Usage:  tools/build-web.sh [folder]     default: target/web
#
# Contents: the user interface (crates/app/ui), the engine as WebAssembly module and its workers (crates/web/www). Needs
# `rustup target add wasm32-unknown-unknown` and python3. The folder is replaced; one named
# on the command line only if it is a web version, empty or does not exist. target/web is build output: the cache of the CI
# brings back parts of it (#501).
set -euo pipefail
cd "$(dirname "$0")/.."
target="${CARGO_TARGET_DIR:-target}"
out="${1:-$target/web}"
if [ -n "${1:-}" ] && [ -e "$out" ] && [ ! -e "$out/vivaplan.wasm" ] && [ -n "$(ls -A "$out")" ]; then
  echo "$out exists and is not a web version of VivaPlan" >&2
  exit 1
fi
cargo build --quiet --release -p vivaplan-web --target wasm32-unknown-unknown
rm -rf "$out"
mkdir -p "$out"
cp -R crates/app/ui/. "$out/"
cp crates/web/www/*.js crates/web/www/*.png crates/web/www/manifest.json "$out/"
cp crates/app/icons/icon.png "$out/icon-512.png"
cp "$target/wasm32-unknown-unknown/release/vivaplan_web.wasm" "$out/vivaplan.wasm"
find "$out" -name .DS_Store -delete
# The page loads web.js first, and the browser refuses every address except those of the page itself.
# #502: version (tools/web_offline.py), manifest and icon for the home screen
head='<meta name="vivaplan-build" content=""><link rel="manifest" href="manifest.json"><link rel="apple-touch-icon" href="apple-touch-icon.png">'
csp="default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self'; manifest-src 'self'; connect-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; base-uri 'none'; form-action 'none'"
sed -e "s|<meta charset=\"utf-8\">|&<meta http-equiv=\"Content-Security-Policy\" content=\"$csp\">$head|" \
  -e 's|<script src="api.js"></script>|<script src="web.js"></script>&|' \
  -e 's|small.js start.js help.js"|small.js files.js series.js offline.js start.js help.js"|' crates/app/ui/index.html > "$out/index.html"
if [ "$(grep -c -e 'Content-Security-Policy' -e '<script src="web.js"></script><script src="api.js">' -e ' files.js series.js offline.js start.js ' "$out/index.html")" != 3 ]; then
  echo "crates/app/ui/index.html has changed: web.js, files.js, series.js, offline.js or the security policy could not be inserted" >&2
  exit 1
fi
python3 tools/web_offline.py "$out" # last: checksums of all files
echo "Web version: $out ($(du -sh "$out" | cut -f1))"
