#!/usr/bin/env bash
# #498: Builds the web version: a folder of static files for any web server (`make web`).
#
# Usage:  tools/build-web.sh [folder]     default: target/web
#
# Contents: the user interface (crates/app/ui), the engine as WebAssembly module and its workers (crates/web/www). Needs
# `rustup target add wasm32-unknown-unknown`. The folder is replaced, but only if it is a web version or does not exist.
set -euo pipefail
cd "$(dirname "$0")/.."
target="${CARGO_TARGET_DIR:-target}"
out="${1:-$target/web}"
if [ -e "$out" ] && [ ! -e "$out/vivaplan.wasm" ] && [ -n "$(ls -A "$out")" ]; then
  echo "$out exists and is not a web version of VivaPlan" >&2
  exit 1
fi
cargo build --quiet --release -p vivaplan-web --target wasm32-unknown-unknown
rm -rf "$out"
mkdir -p "$out"
cp -R crates/app/ui/. "$out/"
cp crates/web/www/*.js "$out/"
cp "$target/wasm32-unknown-unknown/release/vivaplan_web.wasm" "$out/vivaplan.wasm"
find "$out" -name .DS_Store -delete
# The page loads web.js first, and the browser refuses every address except those of the page itself.
csp="default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self'; connect-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; base-uri 'none'; form-action 'none'"
sed -e "s|<meta charset=\"utf-8\">|&<meta http-equiv=\"Content-Security-Policy\" content=\"$csp\">|" \
  -e 's|<script src="api.js"></script>|<script src="web.js"></script>&|' \
  -e 's|small.js start.js help.js"|small.js files.js start.js help.js"|' crates/app/ui/index.html > "$out/index.html"
if [ "$(grep -c -e 'Content-Security-Policy' -e '<script src="web.js"></script><script src="api.js">' -e ' files.js start.js ' "$out/index.html")" != 3 ]; then
  echo "crates/app/ui/index.html has changed: web.js, files.js or the security policy could not be inserted" >&2
  exit 1
fi
echo "Web version: $out ($(du -sh "$out" | cut -f1))"
