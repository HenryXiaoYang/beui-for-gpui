# beui for GPUI

[beUI](https://beui.dev) in Rust, for apps built with [GPUI](https://gpui.rs). It has all 161 open
source components, with the same look, motion and sounds.

[Compare](#side-by-side) · [Use it](#use-it) · [How it works](#how-it-works) · [Platforms](#platforms) · [License](#license)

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

All 161 components, [by what they are for](docs/components/README.md) or by page:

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

The typical difference of the middle component is 0.14. In 124 of 161 clips even the worst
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
this library does what they say. The component pages name each one.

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
    interaction::browser_focus,
    prelude::*,
};
use gpui::{Bounds, Context, Render, WindowBounds, WindowOptions};

struct Hello;

impl Render for Hello {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let root = div()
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
            .child(Toaster::new("toasts"));
        browser_focus(root, window, cx)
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

An app needs four things:

- Start with `beui::application()`. It is GPUI's own application plus a renderer for effects.
- Call `beui::init(cx)` once, before opening a window. It loads the fonts and picks the light or dark
  theme.
- Give the root view beUI's font and the theme's colors, and wrap it in `browser_focus`. GPUI doesn't move
  the focus with Tab by itself.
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

The names follow one pattern: `value`, `default_value` and `on_change`. Boxes and switches have `checked`
and `default_checked` instead of the first two, and what opens has `open`, `default_open` and
`on_open_change`. Some handlers get a value instead of a reference, and then it is `cx.processor` instead of
`cx.listener`: [the guide](docs/GUIDE.md#values-and-handlers) shows each kind. `label` is text that is shown,
`aria_label` a name for screen readers.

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

[This list](docs/components/README.md) has them by what they are for. It leads to a page with a picture, an
example and all options of each. The gallery shows them running:

```sh
cargo run -p beui-gallery                  # all of them
cargo run -p beui-gallery motion/tabs      # one of them
```

[The guide](docs/GUIDE.md) goes on from here: forms, layout, theme, a chat that streams, keyboard, tests, your
own components, and what common errors mean.

Some components deal with money or games of chance. They only show what the app tells them. Check
amounts and results on your server, and read the documentation of `swap`, `prediction_market`,
`wallet_card` and the casino games before you use them for real stakes.

## How it works

```mermaid
flowchart LR
  A[Your view] --> B[beui]
  B --> C[GPUI]
  B -- "blur, masks, 3D" --> D[beui-enhance]
  C --> E[Window]
  D --> E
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

| System | State |
| --- | --- |
| macOS | Developed, tested and compared with Chrome here |
| Windows 11 | All effects, through Direct3D 11. Every push is tested. Text fields have the keys of Chrome on Windows |
| Linux | All effects on Wayland and X11, usually through Vulkan. In WSL it takes X11. Every push is tested, without a graphics card. Not tried yet: GNOME and KDE, input methods, screen readers and sound. Without a suitable driver windows open without effects, and the log says why |

On Windows and Linux letters are drawn in shades of gray and not with colored edges (ClearType), as on macOS,
because layers that move or fade have nothing behind them to mix the colors with.

Building on Windows needs the C++ tools of Visual Studio with the Windows SDK, as GPUI does. On Ubuntu it needs
these packages:

```sh
sudo apt-get install build-essential pkg-config libasound2-dev libfontconfig-dev libwayland-dev libx11-xcb-dev libxkbcommon-x11-dev
```

A virtual machine or a server without a graphics card also needs `mesa-vulkan-drivers`, which draws on the processor.

## Work on it

[AGENTS.md](AGENTS.md) has the layout of the repository, the commands and what is generated, for people and
for coding agents. [docs/CONTRIBUTING.md](docs/CONTRIBUTING.md) explains how a component is built and compared
with Chrome.

## License

[MIT](LICENSE), like beUI. Some files come from other projects and stay under their own licenses, which
are next to them:

| Part | License |
| --- | --- |
| Renderers in `crates/enhance`, derived from GPUI | Apache 2.0, `crates/enhance/LICENSE-APACHE` |
| Paper Shaders | Apache 2.0, `LICENSE` and `NOTICE` in `crates/beui/src/components/shader_background/paper` |
| Fonts Inter, JetBrains Mono, Plus Jakarta Sans | OFL 1.1, `crates/beui/assets/fonts` |
| Lucide icons | ISC, `crates/beui/src/icon/LICENSE-lucide` |
| Syntax grammars from Shiki | MIT, `crates/beui/src/shared/agent/code/LICENSE-shiki` |
