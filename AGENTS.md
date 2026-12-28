# beui for GPUI

A Rust library of 161 components for [GPUI](https://gpui.rs), a port of [beUI](https://beui.dev).

## Use it in an app

Read these instead of the source, in this order:

1. [README.md](README.md#use-it): the dependencies and a whole app.
2. [docs/components/README.md](docs/components/README.md): all components by what they are for, with module and
   feature.
3. The component's section in `docs/components/<category>.md`: example, all options with their types, and traps.
   The files are long. This prints one section:
   `awk -v name=Tabs '/^## /{show = ($0 == "## " name)} show' docs/components/motion.md`
4. [docs/GUIDE.md](docs/GUIDE.md): state and handlers, forms, layout, theme, streaming chat, keyboard,
   accessibility, own components, windows, tests, and what errors mean.

What goes wrong most often:

- Start with `beui::application()`, call `beui::init(cx)` before the first window, wrap the root view in
  `interaction::browser_focus`, and put a `Toaster` in it for toasts.
- `gpui` has to be exactly `=0.3.0`.
- An id has to be unique within the nearest element around it that has an id. State is kept under it.
- `default_value` lets the component keep its state. `value` needs `on_change`, which changes your copy and calls
  `cx.notify()`. The same goes for `checked` and `open`.
- `cx.listener` is for handlers that get a reference, `cx.processor` for those that get a value such as `bool`.
- A component's own `height`, `max_height` or `size` wins over GPUI's `h` and `size`.
- Charts take `f64`, not `f32`.
- Text is `text("..")`, not a bare string. Colors come from `cx.theme()`, icons from `lucide::NAME`.
- With `default-features = false` every component needs its feature, which is its module with `-` for `_`.

## Work on this repository

| Folder | What is in it |
| --- | --- |
| `crates/beui/src/components` | The components, one module each |
| `crates/beui/src` | What they are made of: motion, text, theme, focus, overlays, sound |
| `crates/enhance` | The renderer for blur, masks, transforms and shaders: `compositor.rs` for all systems, `metal`, `d3d11` and `linux` below it |
| `crates/shaders` | Translates and compiles the shaders, for `crates/enhance` and the build scripts |
| `crates/gallery` | The app that shows them, and the player for comparisons |
| `parity` | The comparison with beUI in Chrome, and what writes the pages: [parity/README.md](parity/README.md) |
| `scripts` | Generators of code |
| `docs` | The guides, the generated pages, and the catalog that the scripts read |

```sh
cargo test --workspace                                      # with the examples in the documentation
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
cargo test -p beui --no-default-features --features tabs    # one component, much faster
scripts/check-alone.sh tabs                                 # lints it as an app builds it alone
parity/audit.sh tabs                                        # its stories with a screen reader connected
cargo run --release -p beui-gallery -- measure motion/tabs     # what its frames cost, without a name for all
node parity/pages.mjs && node parity/check-docs.mjs         # after a change to documentation or options
xvfb-run cargo test -p beui-enhance --test window -- --ignored # on Linux: a real window, on a screen nobody sees
```

GitHub runs the lints and the tests on macOS, Windows and Linux, and `check-alone.sh` for all components, on every push:
[checks.yml](.github/workflows/checks.yml). Its version of Rust is fixed, so raise it there after an update.

`cargo run -p beui-gallery` and the `hello` example open a window, which takes the keyboard from whoever works on
this computer. Tests, `parity/check.sh` and `parity/audit.sh` don't.

### Generated files

Change the source or the script, never the file:

| File | Written by |
| --- | --- |
| `docs/components/*.md`, and `README.md` between the `clips` marks | `node parity/pages.mjs`, from the `///` comments, `docs/purposes.json` and `parity/clips` |
| `docs/catalog.json`, the features in `Cargo.toml`, `components.rs`, `shared.rs`, `stories.rs` | `bun scripts/gen-catalog.ts` |
| `components/sounds.rs` | `bun scripts/gen-sounds.ts` |
| `icon/lucide.rs`, `palette.rs` | `node scripts/gen-assets.mjs parity/upstream` |
| `line_break/table.rs` | `node scripts/gen-line-breaks.mjs` |
| `motion_reference.rs` | `node scripts/motion-reference.mjs parity/upstream` |
| `crates/beui/assets/fonts` | `python3 scripts/gen-fonts.py parity/upstream` |
| `crates/enhance/src/platform/delegate.rs` | `python3 scripts/gen-platform.py`, after an update of GPUI |

All but the first and the last need `parity/setup.sh` before. `pages.mjs` needs the numbers of the clips; its header
says how to fetch them.

### Rules

- [docs/CONTRIBUTING.md](docs/CONTRIBUTING.md) has the rules for the API of a component, how Chrome and GPUI differ,
  and how to compare the two. Read it before you change a component.
- beUI decides which components there are, and how they look, move and behave.
- Every public item has a `///` comment whose first paragraph makes sense alone, because it goes on the component's
  page.
- A new component needs a story, a scenario, a clip, a line in `docs/purposes.json` and a place in
  `crates/beui/tests/pairs.rs`, which puts two of each side by side.
- Rust in `README.md` and `docs/GUIDE.md` is compiled by `cargo test`. Write it without lines hidden by `#`, which show
  on GitHub.
- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org).
