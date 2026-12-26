#!/usr/bin/env bash
# Plays stories with a screen reader connected: parity/audit.sh <cargo features> [story]...
# Finds elements that share an id, which mixes up their clicks and hover, and crashes debug builds
# for people who use a screen reader. JOBS sets how many run at a time.
set -euo pipefail
cd "$(dirname "$0")/.."
features=$1; shift
cargo build -q -p beui-gallery --no-default-features --features "$features"
if [ $# -eq 0 ]; then
  set -- $(node -e '
    const units = require("./docs/catalog.json").units, wanted = process.argv[1].split(",");
    for (const unit of units) if (wanted.includes(unit.slug) || wanted.includes("all"))
      for (const story of unit.stories) if (require("fs").existsSync(`parity/scenarios/${story.key}.json`)) console.log(story.key);
  ' "$features")
fi
printf '%s\n' "$@" | xargs -P "${JOBS:-6}" -I{} bash -c '
  result=$("${CARGO_TARGET_DIR:-target}/debug/beui-gallery" audit "$1" 2>&1) || { echo "$1"; echo "$result" | grep -o "\"source_location\":\"[^\"]*\"\|\"element_id\":\"[^,]*\|\"label\":\"[^\"]*\"\|^Error.*\|^Duplicate.*" | sed "s/^/    /"; }
' _ {}
