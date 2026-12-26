# parity

Compares this library with the original beUI in Chrome. Both sides play the same clicks, drags and keys
on a clock that moves in steps of 16 ms, and are photographed at the same moments.

`parity/setup.sh` comes first. It fetches the version of beUI that this library follows, and needs `bun`,
`node` and Chrome. The clips also need `ffmpeg` and `webp`, `zoom.py` needs Pillow.

| Command | What it does |
| --- | --- |
| `parity/check.sh <component> <story>` | Compares one story and prints how far each picture is off |
| `parity/all.sh <component,..>` or `all` | Compares many stories and prints the worst picture of each |
| `parity/zoom.py <picture> <x> <y> <w> <h>` | Enlarges a part of both pictures and their difference |
| `parity/audit.sh <component,..>` or `all` | Plays stories with a screen reader connected |
| `node parity/sounds.mjs` | Compares every sound sample by sample |
| `node parity/film.mjs [component]..` | Films the clips for the documentation |
| `node parity/pages.mjs` | Writes `docs/components` and the clips in `README.md` |
| `node parity/check-docs.mjs` | Finds broken links, and public methods that are on no page |
| `parity/publish.sh` | Puts the clips on the branch `media` |

| Folder | What is in it |
| --- | --- |
| `scenarios` | What happens in each comparison, one file per story |
| `stories` | Previews for states that beUI's own previews don't show |
| `clips` | What happens in each clip, and what differs from beUI on purpose, one file per component |
| `neutral` | Pictures that stand in for sports logos in the clips |
| `chrome` | The Chrome side: the player and the page that shows beUI |

Everything else here is made by these commands and not committed: `upstream`, `node_modules`, `out`,
`photos` and `film`.
