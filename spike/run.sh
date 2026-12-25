#!/usr/bin/env bash
# Rebuilds the experiment: patched GPUI vs Chromium. Needs cargo, node with playwright, and
# python3 with fonttools, brotli, pillow and numpy.
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p out patched
for p in gpui gpui_renderer_wgpu; do
  [ -d "patched/$p" ] && continue
  curl -fsSL "https://static.crates.io/crates/$p/$p-0.3.0.crate" | tar xz -C patched
  patch -s -p1 -d "patched/$p-0.3.0" < "$p-0.3.0.patch"
  mv "patched/$p-0.3.0" "patched/$p"
done
if [ ! -f BeInter.ttf ]; then
  npm pack --silent @fontsource-variable/inter@5.3.0 >/dev/null && tar xzf fontsource-variable-inter-5.3.0.tgz
  python3 - <<'PY'
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer
f = instancer.instantiateVariableFont(TTFont("package/files/inter-latin-wght-normal.woff2"), {"wght": 500})
f.flavor = None
for r in f["name"].names:
    if r.nameID in (1, 4, 6, 16): r.string = "BeInter"
    if r.nameID in (2, 17): r.string = "Regular"
f.save("BeInter.ttf")
PY
fi
node shot.js
(cd app && DX=0.09 cargo run)
python3 cmp.py
