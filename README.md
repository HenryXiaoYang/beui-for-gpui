# beui for GPUI

[beUI](https://beui.dev) in Rust, for apps built with [GPUI](https://gpui.rs). It has all 161 open
source components, with the same look, motion and sounds.

[Compare](#side-by-side) · [Use it](#use-it) · [How it works](#how-it-works) · [Platforms](#platforms) · [Licence](#licence)

## Side by side

This library is on the left, the original beUI in Chrome on the right.

<!-- clips -->
**Dynamic Island** (difference 0.40, at worst 0.62)

<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/dynamic-island.webp" width="640" alt="Dynamic Island, this library on the left and beUI in Chrome on the right">

**Tabs** (difference 0.06, at worst 0.12)

<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/tabs.webp" width="640" alt="Tabs, this library on the left and beUI in Chrome on the right">

**Drawer** (difference 0.07, at worst 0.27)

<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/drawer.webp" width="640" alt="Drawer, this library on the left and beUI in Chrome on the right">

**Line Chart** (difference 0.59, at worst 0.76)

<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/charts/line-chart.webp" width="640" alt="Line Chart, this library on the left and beUI in Chrome on the right">

**Prompt Input** (difference 0.06, at worst 1.27)

<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/prompt-input.webp" width="640" alt="Prompt Input, this library on the left and beUI in Chrome on the right">

**Bookshelf** (difference 0.34, at worst 0.48)

<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/bookshelf.webp" width="640" alt="Bookshelf, this library on the left and beUI in Chrome on the right">

All 161 components:

| Page | Components |
| --- | --- |
| [Motion](docs/components/motion.md) | 63 |
| [Micro interactions](docs/components/micro-interactions.md) | 28 |
| [Blocks](docs/components/blocks.md) | 27 |
| [Agents and chat](docs/components/agents.md) | 20 |
| [Charts](docs/components/charts.md) | 18 |
| [Casino](docs/components/casino.md) | 4 |
| [Sounds](docs/components/sounds.md) | 1 |

### How close it is

Both sides play the same clicks, drags and keys on a clock that moves in steps of 16 ms, and are
photographed every 32 ms. The numbers are the difference between the two pictures before they are
compressed, averaged over all pixels, on a scale from 0 to 255. The first is a typical moment of the clip, the
second its worst.

The typical difference of the middle component is 0.14. In 123 of 161 clips even the worst
moment stays within 1. These are furthest apart:

| Component | Typical | Worst |
| --- | --- | --- |
| [Infinite Masonry](docs/components/blocks.md#infinite-masonry) | 1.50 | 16.20 |
| [Particle Morph](docs/components/motion.md#particle-morph) | 1.68 | 12.99 |
| [Chat App](docs/components/agents.md#chat-app) | 0.31 | 10.81 |
| [Funnel Chart](docs/components/charts.md#funnel-chart) | 0.36 | 8.36 |
| [Animated Avatar Group](docs/components/motion.md#animated-avatar-group) | 0.20 | 5.04 |
<!-- /clips -->

Some differences are on purpose. Where beUI does something else than its own code or comments say,
this library does what they say. [docs/decisions.tsv](docs/decisions.tsv) lists each one with its
evidence.

## Use it

```toml
[dependencies]
beui = { git = "https://github.com/HenryXiaoYang/beui-for-gpui" }
gpui = "=0.3.0"
```

GPUI is the published crate, not a fork. The version has to match exactly.

This is a whole app, a button that shows a toast:

```rust,no_run
use beui::{
    animated_toast_stack::{Toast, Toaster},
    button::Button,
    prelude::*,
};
use gpui::{Bounds, Context, Render, WindowBounds, WindowOptions};

struct Hello;

impl Render for Hello {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .font_family(beui::font::SANS)
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(Button::new("save").label("Save").on_click(|_, _, cx| {
                Toast::success("Saved").show(cx);
            }))
            .child(Toaster::new("toasts"))
    }
}

fn main() {
    beui::application().run(|cx| {
        beui::init(cx);
        let bounds = Bounds::centered(None, size(px(480.), px(320.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };
        cx.open_window(options, |_, cx| cx.new(|_| Hello))
            .detach_and_log_err(cx);
    });
}
```

It is also in `crates/beui/examples/hello.rs`: `cargo run -p beui --example hello`.

An app needs three things:

- Start with `beui::application()`. It is GPUI's own application plus a renderer for effects.
- Call `beui::init(cx)` once, before opening a window. It loads the fonts and picks the light or dark
  theme.
- Put a `Toaster` in the root view if you show toasts, and a `confetti_layer()` if you throw confetti.

### Components keep their own state, or you do

A component starts from `.default_value(..)` and remembers what the user does:

```rust
use beui::{prelude::*, switch::Switch};

Switch::new("wifi").label("Wi-Fi").default_checked(true);
```

To keep the state in your view, pass it and change it in the handler:

```rust
use beui::{prelude::*, tabs::{Tab, Tabs}};
use gpui::{Context, Render};

struct Settings {
    page: SharedString,
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Tabs::new("pages")
            .tab(Tab::new("general", "General"))
            .tab(Tab::new("account", "Account"))
            .value(self.page.clone())
            .on_change(cx.listener(|this, page: &SharedString, _, cx| {
                this.page = page.clone();
                cx.notify();
            }))
    }
}
```

The names are the same everywhere: `value`, `default_value` and `on_change`, or `open`, `default_open`
and `on_open_change`. `label` is text that is shown, `aria_label` a name for screen readers.

### Things that open

They take what opens them, and need no state in your app:

```rust
use beui::{button::Button, drawer::Drawer, prelude::*};

Drawer::new("settings")
    .aria_label("Settings")
    .trigger(|drawer, _, _| {
        let drawer = drawer.clone();
        Button::new("open")
            .label("Settings")
            .on_click(move |_, window, cx| drawer.toggle(window, cx))
    })
    .p_6()
    .child(text("Settings"));
```

### Theme and sounds

`beui::init` picks light or dark from the system once. Set another theme, or your own colors, at any
time. Everything is drawn again:

```rust
use beui::{Theme, sound::SoundSettings};
use gpui::{App, rgb};

fn customize(cx: &mut App) {
    let theme = Theme {
        primary: rgb(0x4f46e5).into(),
        ..Theme::dark()
    };
    theme.set(cx);
    SoundSettings { enabled: false, ..Default::default() }.set(cx);
}
```

### Build only what you need

Every component is a cargo feature, and all are on by default. An app that uses few of them builds
faster like this:

```toml
beui = { git = "https://github.com/HenryXiaoYang/beui-for-gpui", default-features = false, features = ["button", "tabs", "audio"] }
```

`audio` plays the sounds. Without it components are silent. On Linux it needs ALSA's development files.

### Find a component

Each has a module of its own with an example. `cargo doc -p beui --open` shows them all. The gallery
shows them running:

```sh
cargo run -p beui-gallery                  # all of them
cargo run -p beui-gallery motion/tabs      # one of them
```

Some components deal with money or games of chance. They only show what the app tells them. Check
amounts and results on your server, and read the documentation of `swap`, `prediction_market`,
`wallet_card` and the casino games before you use them for real stakes.

## How it works

```mermaid
flowchart LR
  A["Your view"] --> B["beui: components"]
  B --> C["gpui 0.3: layout, input, text"]
  B -- "effect(..), shader(..)" --> D["beui-enhance: markers"]
  D --> C
  C --> E["Scene of one frame"]
  E --> F["beui-enhance: Metal renderer"]
  F --> G["Window"]
```

- **Components** (`crates/beui`) are ordinary GPUI elements. They keep state in GPUI under the id you
  give them, so nothing else has to be set up.
- **Effects** (`crates/enhance`). GPUI can't blur, mask, blend or transform an element as a whole. This
  crate adds that without changing GPUI: it paints invisible markers around the element, and its own
  renderer, installed by `beui::application()`, reads them and draws what is between them as a layer.
- **Motion** (`beui::motion`) computes springs and easings as the browser and beUI's animation library
  do. A component asks for the next frame only while something moves. If the system asks for reduced
  motion, components follow.
- **Text and fonts**. Letters are drawn without macOS font smoothing and lines break as in Chrome.
- **Accessibility**. Components tell screen readers their role, name, state and changes through GPUI.

You can use the same tools for your own elements:

```rust
use beui::{Transform, prelude::*};

effect(div().size_8().bg(rgb(0x4f46e5)))
    .blur(4.)
    .opacity(0.8)
    .transform(Transform::new().scale(1.2));
```

## Platforms

macOS is where the library is developed and tested, and the only system with the effects renderer. On
Windows and Linux the markers stay invisible: components work without blur, masks and transforms, and
parts that are drawn by shaders, such as the sliders, don't show. Nobody has tested those systems yet.

## Work on it

- `docs/PORTING.md` explains how components are built.
- `docs/REVIEWING.md` explains how they are checked, and how to compare one with Chrome.
- `cargo test --workspace` runs the tests, which also compile the examples on this page.
  `parity/audit.sh all` finds elements that would confuse a screen reader.
- `node parity/film.mjs` films the clips and `node parity/pages.mjs` writes the pages with them.

## Licence

beUI is MIT licensed, and so is what is ported from it. Parts come from other projects under their own
licences, which are included next to them:

| Part | Licence |
| --- | --- |
| `crates/beui`, ported from beUI | MIT, `crates/beui/LICENSE-MIT-beui` |
| `crates/enhance`, partly based on GPUI | Apache 2.0, `crates/enhance/LICENSE-APACHE` |
| Paper Shaders | Apache 2.0, `LICENSE` and `NOTICE` in `crates/beui/src/components/shader_background/paper` |
| Fonts Inter, JetBrains Mono, Plus Jakarta Sans | OFL 1.1, `crates/beui/assets/fonts` |
| Lucide icons | ISC, `crates/beui/src/icon/LICENSE-lucide` |
| Syntax grammars from Shiki | MIT, `crates/beui/src/shared/agent/code/LICENSE-shiki` |
