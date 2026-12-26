#!/usr/bin/env bash
# Puts the clips from parity/film/media on the branch "media" and pushes it. The branch is made anew
# each time, with one commit, so that old clips don't stay in the repository.
set -euo pipefail
cd "$(dirname "$0")/.."
index=$(mktemp -u)
trap 'rm -f "$index"' EXIT
export GIT_INDEX_FILE=$index
git --work-tree=parity/film/media add -A .
commit=$(git commit-tree "$(git write-tree)" -m "chore: clips of all components")
echo "$(git ls-tree -r "$commit" | wc -l | tr -d ' ') files, $(du -sh parity/film/media | cut -f1)"
git push --force origin "$commit:refs/heads/media"
