#!/usr/bin/env bash
# Makes build folders for agents that work side by side: parity/lane.sh <count>
# They are copy-on-write clones of a warm target folder on APFS, so they cost little.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p target/lanes
for n in $(seq "$1"); do
  [ -d "target/lanes/$n" ] || { mkdir "target/lanes/$n"; cp -cR target/debug "target/lanes/$n/debug"; }
done
ls target/lanes
