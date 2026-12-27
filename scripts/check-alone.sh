#!/usr/bin/env bash
# Lints every component with only its own feature, as an app that uses just that one builds it:
#   scripts/check-alone.sh [component]...
# JOBS sets how many run at a time. Each has a build folder of its own. Fails if one of them does.
set -uo pipefail
cd "$(dirname "$0")/.."
jobs=${JOBS:-4}
target=${CARGO_TARGET_DIR:-target}/alone
units=("$@")
if [ $# -eq 0 ]; then
  units=($(node -p 'require("./docs/catalog.json").units.map((unit) => unit.slug).join(" ")'))
fi
workers=()
for ((job = 0; job < jobs; job++)); do
  {
    failed=0
    for ((i = job; i < ${#units[@]}; i += jobs)); do
      result=$(CARGO_TARGET_DIR="$target/$job" cargo clippy -q -p beui --no-default-features \
        --features "${units[i]}" --message-format short -- -D warnings 2>&1) || {
        failed=1
        echo "${units[i]}"$'\n'"$(grep -E '^crates|^error' <<< "$result" | head -5)"
      }
    done
    exit $failed
  } &
  workers+=($!)
done
failed=0
for worker in "${workers[@]}"; do wait "$worker" || failed=1; done
echo "checked ${#units[@]}"
exit $failed
