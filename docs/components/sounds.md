<!-- Written by parity/pages.mjs -->
# Sounds

[Motion](motion.md) · [Micro interactions](micro-interactions.md) · [Blocks](blocks.md) · [Agents and chat](agents.md) · [Charts](charts.md) · [Casino](casino.md) · **Sounds**

This library is on the left, beUI in Chrome on the right. Click a picture to play it. The numbers are
[explained here](../../README.md#how-close-it-is).

## Sounds

Interface sounds for React, synthesized live with Web Audio: tap, press, type, select, toggle, open, close, success, error, notify and more. No audio files, copy-paste source.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/sounds/sounds.still.webp" width="640" alt="Sounds, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/sounds/sounds.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/sounds/sounds.webp) · `beui::sounds` · feature `sounds` · difference 0.12, at worst 0.20

```rust
use beui::{button::Button, prelude::*, sounds};
Button::new("send")
    .label("Send")
    .on_click(|_, _, cx| sounds::CHIME.play(cx));
```
