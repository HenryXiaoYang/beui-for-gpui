<!-- Written by parity/pages.mjs -->
# Casino

[Motion](motion.md) · [Micro interactions](micro-interactions.md) · [Blocks](blocks.md) · [Agents and chat](agents.md) · [Charts](charts.md) · **Casino** · [Sounds](sounds.md)

This library is on the left, beUI in Chrome on the right. Click a picture to play it. The numbers are
[explained here](../../README.md#how-close-it-is).

## Crash

A crash game: a paper plane flies the multiplier up a curve, banking with its slope through a speed field that streams faster as it climbs, until the round crashes at a fair random point. Cash out by hand or at an auto target and a parachute pops open at the cash point while the plane flies on, so you see where it would have crashed. On a crash the plane tumbles out of the sky in a burst of paper shreds, milestones pulse the readout, and recent rounds slide into a history strip. Server-decided crash points, optional synthesized sound, reduced-motion safe.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/casino/crash.still.webp" width="640" alt="Crash, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/casino/crash.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/casino/crash.webp) · `beui::crash` · feature `crash` · difference 0.16, at worst 0.90

```rust
use beui::{crash::Crash, prelude::*};
Crash::new("crash")
    .default_auto_cash_out(2.)
    .on_cash_out(|multiplier, _, _| println!("out at {multiplier}"))
    .on_crash(|point, _, _, _| println!("crashed at {point}"));
```

## Mines

A mines board: pick tiles to find gems, each one raising the multiplier, and cash out before you hit a mine. Each gem you find is numbered in pick order, an odds ring shows the chance the next pick is safe, and the round's end reveals every tile in a ripple from your last pick before a ticket-stub result card rises with the outcome, stats and a miniature of your run. Distinct synthesized sounds for gems, streaks, mines and cash outs; keyboard playable, reduced-motion safe.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/casino/mines.still.webp" width="640" alt="Mines, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/casino/mines.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/casino/mines.webp) · `beui::mines` · feature `mines` · difference 0.17, at worst 0.68

```rust
use beui::{mines::Mines, prelude::*};
Mines::new("mines")
    .default_mines(5)
    .on_cash_out(|multiplier, gems, _, _| println!("{gems} gems pay {multiplier}"));
```

> Mines and Plinko let the app decide the result. beUI decides by chance in the browser; that stays the default.

## Plinko

A Plinko board where balls drop through rows of pegs, bounce left or right off each one and land in a slot. Pegs flash when hit, the slot pulses on landing, several balls can fall at once, and reduced motion lands a ball instantly.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/casino/plinko.still.webp" width="640" alt="Plinko, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/casino/plinko.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/casino/plinko.webp) · `beui::plinko` · feature `plinko` · difference 0.12, at worst 0.15

```rust
use beui::{plinko::Plinko, prelude::*};
Plinko::new("plinko")
    .rows(8)
    .on_land(|slot, value, _, _| println!("slot {slot} pays {value}"));
```

> Mines and Plinko let the app decide the result. beUI decides by chance in the browser; that stays the default.

## Slide

A slide game: set a bet and a target, then a reel of colour-coded multiplier cards races past two tabs at the center of the stage, turning in 3D as they pass, slows through the last few and clicks the round's result into place between them. Cards that would beat your target carry a pip, the tabs turn primary on a win and red on a miss, and recent rounds collect in a history strip. Server-decided results, optional tick and win sounds, reduced-motion safe.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/casino/slide-game.still.webp" width="640" alt="Slide, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/casino/slide-game.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/casino/slide-game.webp) · `beui::slide_game` · feature `slide-game` · difference 0.21, at worst 0.68

```rust
use beui::{prelude::*, slide_game::SlideGame};
SlideGame::new("slide")
    .default_bet(5.)
    .on_result(|result, target, bet, _, _| {
        let won = if result >= target {
            bet * (target - 1.)
        } else {
            -bet
        };
        println!("{won}");
    });
```

> Slide Action Button stops under the pointer when its thumb is caught on the way back. In Chrome the thumb slides on although motion asks it to stop.
