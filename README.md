# beui for GPUI

A port of [beUI](https://beui.dev) to Rust, for apps built with [GPUI](https://gpui.rs). It has all
161 open source components, with the same look, motion and sounds. They are compared with
the original in Chrome by pictures of the same moments, at rest and in motion.

## Use it

```toml
[dependencies]
beui = { git = "https://github.com/HenryXiaoYang/beui-for-gpui" }
gpui = "=0.3.0"
```

GPUI is the published crate, not a fork. The version has to match exactly.

```rust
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

This is `crates/beui/examples/hello.rs`. Run it with `cargo run -p beui --example hello`.

An app needs three things:

- Start with `beui::application()`. It is GPUI's own application plus a renderer for blur, masks and
  3D, which GPUI doesn't have.
- Call `beui::init(cx)` once, before opening a window. It loads the fonts and picks the light or dark
  theme.
- Put a `Toaster` in the root view to show toasts, and a `confetti_layer()` to throw confetti.

Each component has a module of its own with an example in its documentation. `cargo doc -p beui --open`
shows them all.

They share their names. Components keep their own state, starting from `.default_value(..)`,
`.default_open(..)` and so on. To keep it in your app, pass `.value(..)` or `.open(..)` and change it in
`.on_change(..)` or `.on_open_change(..)`. `.label(..)` is text that is shown, `.aria_label(..)` a name for
screen readers. Dates and times are from [jiff](https://docs.rs/jiff), which is `beui::jiff`.

## Look at the components

```sh
cargo run -p beui-gallery                  # all of them
cargo run -p beui-gallery motion/tabs      # one of them
```

## Build only what you need

Every component is a cargo feature, and all are on by default. An app that uses few of them builds
faster like this:

```toml
beui = { git = "https://github.com/HenryXiaoYang/beui-for-gpui", default-features = false, features = ["button", "tabs", "audio"] }
```

`audio` plays the sounds. Without it the components are silent. On Linux it needs ALSA's development
files.

## Platforms

macOS is where the library is developed and tested. The renderer for effects exists only there. On
Windows and Linux components work without blur, masks and transforms, and parts that are drawn by
shaders, such as the sliders, are not visible. Nobody has tested those systems yet.

## Where it differs from beUI

Where beUI does something else than its own code or comments say, this library does what they say.
`docs/decisions.tsv` lists each difference with its evidence.

Some components deal with money or games of chance. They only show what the app tells them. Check
amounts and results on your server, and read the documentation of `swap`, `prediction_market`,
`wallet_card` and the casino games before you use them for real stakes.

## Work on it

- `docs/PORTING.md` explains how components are built.
- `docs/REVIEWING.md` explains how they are checked, and how to compare one with Chrome.
- `cargo test --workspace` runs the tests. `parity/audit.sh all` finds elements that would confuse a
  screen reader.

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
