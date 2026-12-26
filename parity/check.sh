#!/usr/bin/env bash
# Plays a scenario in Chrome and in GPUI and compares them:
#   parity/check.sh <cargo feature> <story>...
# Chrome's images are kept, and taken again when the scenario, story or player changed or with FRESH=1.
set -euo pipefail
cd "$(dirname "$0")/.."
feature=$1; shift
cargo build -q -p beui-gallery --no-default-features --features "$feature"
bin="${CARGO_TARGET_DIR:-target}/debug/beui-gallery"
mkdir -p parity/out
if ! curl -sf -o /dev/null http://127.0.0.1:4173/; then
  nohup node parity/chrome/serve.mjs > parity/out/serve.log 2>&1 &
  for _ in $(seq 60); do curl -sf -o /dev/null http://127.0.0.1:4173/ && break; sleep 0.5; done
fi
for story in "$@"; do
  scenario="parity/scenarios/$story.json" custom="parity/stories/$story.tsx" stamp="parity/out/$story/chrome.stamp"
  if [ -n "${FRESH:-}" ] || [ ! -e "$stamp" ] || [ "$scenario" -nt "$stamp" ] || [ parity/chrome/player.mjs -nt "$stamp" ] || [ parity/chrome/web/main.tsx -nt "$stamp" ] || { [ -e "$custom" ] && [ "$custom" -nt "$stamp" ]; }; then
    rm -rf "parity/out/$story"
    node parity/chrome/player.mjs "$story"
    touch "$stamp"
  fi
  "$bin" play "$story"
  echo "== $story"
  "$bin" compare "$story"
done
