#!/usr/bin/env bash
# Fetches the exact beUI version this library is measured against, and Playwright.
set -euo pipefail
cd "$(dirname "$0")"
commit=0820a358bf817735809e2574f9477344df14665a
if [ ! -d upstream ]; then
  git clone -q https://github.com/starc007/ui-components upstream
  git -C upstream checkout -q "$commit"
fi
(cd upstream && bun install --frozen-lockfile --ignore-scripts)
ln -sfn ../../upstream/node_modules chrome/web/node_modules
npm install --silent
