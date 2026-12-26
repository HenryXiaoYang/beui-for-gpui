#!/usr/bin/env bash
# Checks many stories at once and prints the worst image of each, for changes to the core:
#   parity/all.sh <cargo features> [story]...        (every story of those components that has a scenario)
# JOBS sets how many run at a time.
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
printf '%s\n' "$@" | xargs -P "${JOBS:-5}" -I{} bash -c '
  result=$(parity/check.sh "$1" "$2" 2>&1) || { printf "%-36s FAILED: %s\n" "$2" "$(echo "$result" | grep -iE "error" | head -1)"; exit 0; }
  printf "%-36s %s\n" "$2" "$(echo "$result" | grep -E "^(light|dark)/" | sort -k2 -rn | head -1)$(grep -q "never comes to rest" <<< "$result" && echo "  NEVER RESTS")"
' _ "$features" {} | sort
