<!-- Written by parity/pages.mjs -->
# Casino

[Motion](motion.md) · [Micro interactions](micro-interactions.md) · [Blocks](blocks.md) · [Agents and chat](agents.md) · [Charts](charts.md) · **Casino** · [Sounds](sounds.md) · [All components by purpose](README.md)

This library is on the left, beUI in Chrome on the right. Click a picture to play it. The numbers are
[explained here](../../README.md#how-close-it-is).

"All options" has everything public in the component's module. Methods return the component unless
something else is written. The [guide](../GUIDE.md) says how to use a value or a handler from your view.

## Crash

A multiplier that climbs until it crashes, in three designs.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/casino/crash.still.webp" width="640" alt="Crash, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/casino/crash.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/casino/crash.webp) · `beui::crash` · feature `crash` · difference 0.16, at worst 0.90

```rust
use beui::{crash::Crash, prelude::*};
Crash::new("crash")
    .default_auto_cash_out(2.)
    .on_cash_out(|multiplier, _, _| println!("out at {multiplier}"))
    .on_crash(|point, _, _, _| println!("crashed at {point}"));
```

<details><summary>All options</summary>

**`Crash`** A crash game: a paper plane flies the multiplier up a curve until it crashes. Cash out before
it does. The flight goes on after a cash out, so the player sees what was left on the table.

The app may decide where each round crashes, with `get_crash_point`
or, for a server that keeps it secret, `crash_at`. `CrashBalloon` and
`CrashTower` are the same game in other pictures.

Takes GPUI's style methods.

- `Crash::new(id: impl Into<ElementId>)`: A game that waits for its first round, up to 448px wide, silent and without an automatic cash out. The round and its history are kept under `id`, so it must be unique among its siblings.
- `.auto_cash_out(Option<f64>)`: The multiplier to cash out at by itself, or `None` to play by hand, when the caller keeps that. Applies from the next round on.
- `.default_auto_cash_out(f64)`: The multiplier to cash out at by itself at first. Off by default.
- `.on_auto_cash_out_change(impl Fn(Option<f64>, &mut Window, &mut App))`: Called when another target is picked from the menu.
- `.get_crash_point(impl Fn(&mut Window, &mut App) -> Task<Result<f64>>)`: Decides where each round crashes, once as it starts: a server's answer, or `Task::ready(Ok(2.5))`. The main button says that the round is starting until it is there, for as long as that takes, and an error goes back to the start. The request is dropped if the game goes away. Anything below 1 plays as 1.
- `.crash_at(Option<CrashReveal>)`: Plays live rounds, for a server that keeps the crash point secret until it happens. Pass `None` until then, and afterwards the round that `on_start` was given with its crash point.
- `.on_start(impl Fn(u64, &mut Window, &mut App))`: Called as the player starts a round, before its crash point is known, with the round's number. No other game in the app has the same.
- `.on_cash_out(impl Fn(f64, &mut Window, &mut App))`: Called with the multiplier when the player cashes out, by hand or not. In a live round that waits for the crash point, so it is only called for one that stands.
- `.on_crash(impl Fn(f64, Option<f64>, &mut Window, &mut App))`: Called when the round crashes, with the crash point and the cash out, or `None` if the player was still in.
- `.sound(bool)`: Whether milestones chime, cashing out plays an arpeggio and the crash blasts, when the caller keeps that.
- `.default_sound(bool)`: Whether the sound is on at first. It is off by default.
- `.on_sound_change(impl Fn(bool, &mut Window, &mut App))`: Called when the sound button is pressed.
- `.labels(CrashLabels)`: Replaces the English texts.

**`CrashBalloon`** `Crash` as a hot-air balloon by an altimeter: the multiplier is the altitude. Cash out to
bail before the envelope pops.

Takes GPUI's style methods.

- `CrashBalloon::new(id: impl Into<ElementId>)`: A game that waits for its first round, up to 448px wide, silent and without an automatic cash out. The round and its history are kept under `id`, so it must be unique among its siblings.
- `.auto_cash_out(Option<f64>)`: The multiplier to cash out at by itself, or `None` to play by hand, when the caller keeps that. Applies from the next round on.
- `.default_auto_cash_out(f64)`: The multiplier to cash out at by itself at first. Off by default.
- `.on_auto_cash_out_change(impl Fn(Option<f64>, &mut Window, &mut App))`: Called when another target is picked from the menu.
- `.get_crash_point(impl Fn(&mut Window, &mut App) -> Task<Result<f64>>)`: Decides where each round crashes, once as it starts: a server's answer, or `Task::ready(Ok(2.5))`. The main button says that the round is starting until it is there, for as long as that takes, and an error goes back to the start. The request is dropped if the game goes away. Anything below 1 plays as 1.
- `.crash_at(Option<CrashReveal>)`: Plays live rounds, for a server that keeps the crash point secret until it happens. Pass `None` until then, and afterwards the round that `on_start` was given with its crash point.
- `.on_start(impl Fn(u64, &mut Window, &mut App))`: Called as the player starts a round, before its crash point is known, with the round's number. No other game in the app has the same.
- `.on_cash_out(impl Fn(f64, &mut Window, &mut App))`: Called with the multiplier when the player cashes out, by hand or not. In a live round that waits for the crash point, so it is only called for one that stands.
- `.on_crash(impl Fn(f64, Option<f64>, &mut Window, &mut App))`: Called when the round crashes, with the crash point and the cash out, or `None` if the player was still in.
- `.sound(bool)`: Whether milestones chime, cashing out plays an arpeggio and the crash blasts, when the caller keeps that.
- `.default_sound(bool)`: Whether the sound is on at first. It is off by default.
- `.on_sound_change(impl Fn(bool, &mut Window, &mut App))`: Called when the sound button is pressed.
- `.labels(CrashLabels)`: Replaces the English texts.

**`CrashTower`** `Crash` as a tower: a block stacks on at every 8% more, and the tower sways harder the
taller it gets, until the crash topples it.

Takes GPUI's style methods.

- `CrashTower::new(id: impl Into<ElementId>)`: A game that waits for its first round, up to 448px wide, silent and without an automatic cash out. The round and its history are kept under `id`, so it must be unique among its siblings.
- `.auto_cash_out(Option<f64>)`: The multiplier to cash out at by itself, or `None` to play by hand, when the caller keeps that. Applies from the next round on.
- `.default_auto_cash_out(f64)`: The multiplier to cash out at by itself at first. Off by default.
- `.on_auto_cash_out_change(impl Fn(Option<f64>, &mut Window, &mut App))`: Called when another target is picked from the menu.
- `.get_crash_point(impl Fn(&mut Window, &mut App) -> Task<Result<f64>>)`: Decides where each round crashes, once as it starts: a server's answer, or `Task::ready(Ok(2.5))`. The main button says that the round is starting until it is there, for as long as that takes, and an error goes back to the start. The request is dropped if the game goes away. Anything below 1 plays as 1.
- `.crash_at(Option<CrashReveal>)`: Plays live rounds, for a server that keeps the crash point secret until it happens. Pass `None` until then, and afterwards the round that `on_start` was given with its crash point.
- `.on_start(impl Fn(u64, &mut Window, &mut App))`: Called as the player starts a round, before its crash point is known, with the round's number. No other game in the app has the same.
- `.on_cash_out(impl Fn(f64, &mut Window, &mut App))`: Called with the multiplier when the player cashes out, by hand or not. In a live round that waits for the crash point, so it is only called for one that stands.
- `.on_crash(impl Fn(f64, Option<f64>, &mut Window, &mut App))`: Called when the round crashes, with the crash point and the cash out, or `None` if the player was still in.
- `.sound(bool)`: Whether milestones chime, cashing out plays an arpeggio and the crash blasts, when the caller keeps that.
- `.default_sound(bool)`: Whether the sound is on at first. It is off by default.
- `.on_sound_change(impl Fn(bool, &mut Window, &mut App))`: Called when the sound button is pressed.
- `.labels(CrashLabels)`: Replaces the English texts.

**`CrashReveal`** Where a live round crashed.

- `round: u64`: The round `on_start` was given. A reveal for any other is ignored.
- `value: f64`: The multiplier it crashes at, such as 2.5 for 2.5×.
- `CrashReveal::new(round: u64, value: f64)`: `round` is the number that `on_start` was called with, and `value` the multiplier it crashes at.
- `format_multiplier(multiplier: f64) -> String`: A multiplier as the casino games show it: 2.50×, or shortened when large, as 12.5K× and 1.4e20×.
- `crash_point(draw: f64, house_edge: f64) -> f64`: A crash point from one draw of chance, from 0 up to 1: the round reaches `m` with a probability of `(1 - house_edge) / m`, floored to two decimals and at most 1,000,000. An edge of 0 is a fair game.

**`CrashLabels`** The texts of the Crash games, for translation. Names in braces are filled in.

- `region: SharedString`: "Crash" by default.
- `recent_crashes: SharedString`: "Recent crashes" by default.
- `recent_empty: SharedString`: "Recent rounds show here" by default.
- `sound: SharedString`: "Sound" by default.
- `auto: SharedString`: "Auto" by default.
- `auto_off: SharedString`: "Off" by default.
- `start: SharedString`: "Start" by default.
- `starting: SharedString`: "Starting…" by default.
- `cash_out: SharedString`: "Cash out {multiplier}" by default.
- `crashing: SharedString`: "Crashing…" by default.
- `skip: SharedString`: "Skip to crash" by default.
- `waiting: SharedString`: "Waiting for crash" by default.
- `play_again: SharedString`: "Play again" by default.
- `state_ready: SharedString`: "Ready" by default.
- `state_starting: SharedString`: "Starting" by default.
- `state_flying: SharedString`: "In flight" by default.
- `state_cashed_out: SharedString`: "Cashed out" by default.
- `state_crashed: SharedString`: "Crashed" by default.
- `status_idle: SharedString`: "Start a round" by default.
- `status_flying: SharedString`: "Cash out before it crashes" by default.
- `status_auto: SharedString`: "Auto cash out at {multiplier}" by default.
- `status_close_call: SharedString`: "Crashed at {multiplier}, a close call" by default.
- `status_flew_on: SharedString`: "It flew on to {multiplier}" by default.
- `status_short: SharedString`: "Short of your {target} target" by default.
- `status_still_in: SharedString`: "You were still in" by default.
- `cashed_badge: SharedString`: "Cashed out {multiplier}" by default.
- `announce_starting: SharedString`: "Starting round." by default.
- `announce_started: SharedString`: "Round started." by default.
- `announce_started_auto: SharedString`: "Round started. Auto cash out at {multiplier}." by default.
- `announce_start_failed: SharedString`: "The round couldn't start. Try again." by default.
- `announce_cashed_out: SharedString`: "Cashed out at {multiplier}." by default.
- `announce_crashed: SharedString`: "Crashed at {multiplier}." by default.
- `announce_lost: SharedString`: "Crashed at {multiplier}. The round is lost." by default.
- `result: SharedString`: "Round result" by default.
- `hide_result: SharedString`: "Hide result and show the flight" by default.
- `crashed_at: SharedString`: "Crashed at" by default.
- `flight: SharedString`: "Flight" by default.
- `seconds: SharedString`: "{seconds}s" by default.
- `odds_beaten: SharedString`: "Odds beaten" by default.
- `odds: SharedString`: "1 in {odds}" by default.
- `left_at: SharedString`: "You left at" by default.
- `auto_target: SharedString`: "Auto target" by default.
- `auto_mark: SharedString`: "Auto {multiplier}" by default.
- `target_mark: SharedString`: "target" by default.
- `target_mark_value: SharedString`: "target {multiplier}" by default.
- `last_mark: SharedString`: "Last {multiplier}" by default.
- `target_mark_tower: SharedString`: "Target {multiplier}" by default.

</details>

## Mines

A board of tiles with gems and mines.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/casino/mines.still.webp" width="640" alt="Mines, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/casino/mines.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/casino/mines.webp) · `beui::mines` · feature `mines` · difference 0.17, at worst 0.68

```rust
use beui::{mines::Mines, prelude::*};
Mines::new("mines")
    .default_mines(5)
    .on_cash_out(|multiplier, gems, _, _| println!("{gems} gems pay {multiplier}"));
```

> Mines and Plinko let the app decide the result. beUI decides by chance in the browser; that stays the default.

<details><summary>All options</summary>

**`Mines`** A mines board: pick tiles to find gems, each of which raises the multiplier, and cash out
before you hit a mine. The end of a round reveals every tile.

It places the mines itself, by chance, as each round starts, unless the app does with
`get_mines`. Arrow keys, Home and End move between the tiles.

Takes GPUI's style methods.

- `Mines::new(id: impl Into<ElementId>)`: A board of 5 by 5 tiles with 3 mines, on which the player starts a round. `id` is unique among its siblings, and the round is kept under it.
- `.size(usize)`: Tiles per side, 5 by default and at least 2. Changing it ends the round.
- `.mines(usize)`: Mines on the board, when the caller keeps that. From 1 to one less than there are tiles, and in effect from the next round on.
- `.default_mines(usize)`: Mines on the board at first, 3 by default.
- `.on_mines_change(impl Fn(usize, &mut Window, &mut App))`: Called when the number of mines is changed between rounds.
- `.get_mines(impl Fn(usize, &mut Window, &mut App) -> Task<Result<Vec<usize>>>)`: Decides where the mines are, once as each round starts: a server's answer, or `Task::ready(Ok(vec![3, 7, 12]))`. It gets how many the player chose. Tiles count from 0, row by row, and the payout follows the mines that are really there.
- `.on_reveal(impl Fn(usize, MinesTile, f64, &mut Window, &mut App))`: Called for every tile picked, counted from 0, with the multiplier so far. A mine has multiplier 0 and ends the round.
- `.on_cash_out(impl Fn(f64, usize, &mut Window, &mut App))`: Called with the multiplier and the number of gems when the player cashes out, or has found every gem.
- `.sound(bool)`: Whether gems chime, mines blast and cashing out plays an arpeggio, when the caller keeps that.
- `.default_sound(bool)`: Whether the sound is on at first. It is off by default.
- `.on_sound_change(impl Fn(bool, &mut Window, &mut App))`: Called when the sound button is pressed.
- `.show_result(bool)`: Whether a ticket sums up each round. It does by default.
- `.labels(MinesLabels)`: Replaces the English texts.
- `format_multiplier(multiplier: f64) -> String`: A multiplier as the casino games show it: 2.50×, or shortened when large, as 12.5K× and 1.4e20×.
- `mines_multiplier(tiles: usize, mines: usize, gems: usize) -> f64`: The fair payout after `gems` safe picks on a board of `tiles` with `mines`: the inverse of the chance of picking that many gems in a row. Always finite: at least one tile counts as safe, and no more gems than there are.

**`MinesTile`** What was under a tile.

- `Gem`: Nothing dangerous. It raises the multiplier.
- `Mine`: A mine, which ends the round.

**`MinesLabels`** The texts of a `Mines` board, for translation. Names in braces are
filled in.

- `label: SharedString`: "Mines" by default.
- `mine_count: SharedString`: "Mine count" by default.
- `mine_one: SharedString`: "{count} mine" by default.
- `mine_many: SharedString`: "{count} mines" by default.
- `multiplier: SharedString`: "Multiplier" by default.
- `multiplier_lost: SharedString`: "Multiplier lost" by default.
- `odds_next: SharedString`: "{percent}% safe · next {multiplier}" by default.
- `odds_first: SharedString`: "First pick {percent}% safe" by default.
- `tiles: SharedString`: "Tiles" by default.
- `tile: SharedString`: "Row {row}, column {column}, {state}" by default.
- `tile_hidden: SharedString`: "hidden" by default.
- `tile_gem_not_picked: SharedString`: "gem, not picked" by default.
- `tile_mine_not_picked: SharedString`: "mine, not picked" by default.
- `tile_gem_picked: SharedString`: "gem, pick {pick}" by default.
- `tile_mine_hit: SharedString`: "mine, hit" by default.
- `start: SharedString`: "Start" by default.
- `cash_out: SharedString`: "Cash out {multiplier}" by default.
- `play_again: SharedString`: "Play again" by default.
- `sound: SharedString`: "Sound" by default.
- `announce_start_failed: SharedString`: "The round couldn't start. Try again." by default.
- `round_started: SharedString`: "Round started with {mines}." by default.
- `gem_found: SharedString`: "Gem. {multiplier}." by default.
- `mine_found: SharedString`: "Mine. The round is over." by default.
- `cashed_out_at: SharedString`: "Cashed out at {multiplier}." by default.
- `hide_result: SharedString`: "Hide result and show the board" by default.
- `round_result: SharedString`: "Round result" by default.
- `cashed_out: SharedString`: "Cashed out" by default.
- `mine_hit: SharedString`: "Mine hit" by default.
- `gems: SharedString`: "Gems" by default.
- `gems_of: SharedString`: "{gems} of {total}" by default.
- `mines: SharedString`: "Mines" by default.
- `odds_beaten: SharedString`: "Odds beaten" by default.
- `odds_beaten_value: SharedString`: "1 in {odds}" by default.
- `lost_on_pick: SharedString`: "Lost on pick" by default.

</details>

## Plinko

Balls that fall through pegs.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/casino/plinko.still.webp" width="640" alt="Plinko, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/casino/plinko.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/casino/plinko.webp) · `beui::plinko` · feature `plinko` · difference 0.12, at worst 0.15

```rust
use beui::{plinko::Plinko, prelude::*};
Plinko::new("plinko")
    .rows(8)
    .on_land(|slot, value, _, _| println!("slot {slot} pays {value}"));
```

> Mines and Plinko let the app decide the result. beUI decides by chance in the browser; that stays the default.

<details><summary>All options</summary>

**`Plinko`** A Plinko board: balls drop through rows of pegs, bounce left or right off each one and land in a
slot. Pegs flash when hit and the slot pulses on landing. Chance decides where a ball goes,
unless the app does with `get_slot`.

Optional sound clicks on every peg and lands with a thunk that brightens toward the rarer edge
slots. With reduced motion a ball lands at once.

Takes GPUI's style methods.

- `Plinko::new(id: impl Into<ElementId>)`: A board of 12 rows whose slots pay from 1 in the middle to 100 at the ends. `id` is unique among its siblings, and the balls are kept under it.
- `.rows(usize)`: Rows of pegs, 12 by default, with the slots of `plinko_slots`.
- `.slots(impl IntoIterator<Item = V>) where V: Into<PlinkoValue>`: Slot values, left to right, in place of `rows`: n slots get n - 1 rows of pegs. Fewer than 2 slots draw nothing.
- `.get_slot(impl Fn(&mut Window, &mut App) -> Task<Result<usize>>)`: Decides the slot of each ball, counted from 0, once as it is dropped: a server's answer, or `Task::ready(Ok(3))`. The ball enters when the answer comes, and counts as in flight until then. A number too high stands for the last slot. An error drops none.
- `.on_land(impl Fn(usize, &PlinkoValue, &mut Window, &mut App))`: Called with the slot, from 0, and its value when a ball lands. Balls in flight when the board changes its size or goes away never do.
- `.max_balls(usize)`: Balls allowed in flight at once, 12 by default.
- `.peg_flash(bool)`: Whether each peg flashes as a ball hits it, when the caller keeps that. Its button is hidden with reduced motion, where no pegs are hit.
- `.default_peg_flash(bool)`: Whether pegs flash at first. They do by default.
- `.on_peg_flash_change(impl Fn(bool, &mut Window, &mut App))`: Called when the peg flash button is pressed.
- `.sound(bool)`: Whether every peg hit and landing clicks, when the caller keeps that.
- `.default_sound(bool)`: Whether the sound is on at first. It is off by default.
- `.on_sound_change(impl Fn(bool, &mut Window, &mut App))`: Called when the sound button is pressed.
- `.labels(PlinkoLabels)`: Replaces the English texts.
- `plinko_slots(rows: usize, center: f64, edge: f64) -> Vec<f64>`: Slot values for a board of `rows`: `center` in the middle, growing geometrically to `edge` at both ends, where landing is rarest. beUI's board goes from 1 to 100.

**`PlinkoValue`** What a slot of a `Plinko` board says.

Made from `f64`, `i32`, `&str`, `SharedString` with `.into()`.

- `Number(f64)`: A number, shown as it is: 0.5 or 100.
- `Text(SharedString)`: Any other text, for which `number` is `None`.
- `.number() -> Option<f64>`: Its number, unless it is text.

**`PlinkoLabels`** The texts of a `Plinko` board, for translation. Names in braces are filled in.

- `board: SharedString`: Name of the board for screen readers. "Plinko board" by default.
- `drop: SharedString`: On the button that drops a ball. "Drop ball" by default.
- `peg_flash: SharedString`: Tooltip and name of the button that turns the flashing of pegs on and off. "Peg flash" by default.
- `sound: SharedString`: Tooltip and name of the button that turns the sound on and off. "Sound" by default.
- `landed: SharedString`: Announced for each ball by screen readers. "Ball {ball} landed in slot {slot}: {value}" by default.
- `failed: SharedString`: Announced by screen readers when `Plinko::get_slot` fails. "The ball couldn't drop. Try again." by default.

</details>

## Slide

A reel of multipliers that stops at one.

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

<details><summary>All options</summary>

**`SlideGame`** A slide game: set a bet and a target, then a reel of multiplier cards races past two tabs in the
middle of the stage, turning in 3D as they pass, slows through the last few and clicks the
result into place between them. At or above the target wins.

The result comes from `get_result`, so a server can decide it and the reel
only plays it back.

Takes GPUI's style methods.

- `SlideGame::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: the bet, the target and the last rounds are kept under it. It starts with a bet of 1 and a target of 2.
- `.target(f64)`: The multiplier to reach, when the caller keeps that. Applies from the next round on, and is at least 1.01.
- `.default_target(f64)`: The target at first, 2 by default.
- `.on_target_change(impl Fn(f64, &mut Window, &mut App))`: Called when another target is picked from the menu.
- `.targets(impl IntoIterator<Item = f64>)`: The targets in the menu: 1.5, 2, 3, 5, 10, 25 and 100 by default. Those below 1.01 are left out.
- `.bet(f64)`: The bet, when the caller keeps that.
- `.default_bet(f64)`: The bet at first, 1 by default.
- `.on_bet_change(impl Fn(f64, &mut Window, &mut App))`: Called when the bet changes, with 0 while the field holds no amount.
- `.currency(impl Into<SharedString>)`: The sign before the bet and the profit, "$" by default.
- `.format_amount(impl Fn(f64) -> S) where S: Into<SharedString>`: Writes the profit. By default that is the currency and two decimals: $1.50.
- `.get_result(impl Fn(&mut Window, &mut App) -> Task<Result<f64>>)`: Decides the result of each round, once as it starts: a server's answer, or `Task::ready(Ok(2.5))`. The button says that the round is starting until it is there, for as long as that takes, and an error cancels the round. The request is dropped if the game goes away. Anything below 1 plays as 1.
- `.on_result(impl Fn(f64, f64, f64, &mut Window, &mut App))`: Called when the reel stops, with the result, the round's target and its bet. The round wins if the result is at least the target. Not called for a round that is still sliding when the game goes away.
- `.duration(Duration)`: How long a slide takes: 4 seconds by default.
- `.sound(bool)`: Whether cards tick as they pass and a win chimes, when the caller keeps that.
- `.default_sound(bool)`: Whether the sound is on at first. It is off by default.
- `.on_sound_change(impl Fn(bool, &mut Window, &mut App))`: Called when the sound button is pressed.
- `.labels(SlideGameLabels)`: Replaces the English texts.
- `format_multiplier(multiplier: f64) -> String`: A multiplier as the casino games show it: 2.50×, or shortened when large, as 12.5K× and 1.4e20×.
- `slide_result(draw: f64, house_edge: f64) -> f64`: A result from one draw of chance, from 0 up to 1: the reel reaches `m` or more with a probability of `(1 - house_edge) / m`, floored to two decimals and at most 1,000,000.

**`SlideGameLabels`** The texts of a `SlideGame`, for translation. Names in braces are
filled in.

- `label: SharedString`: "Slide" by default.
- `bet_amount: SharedString`: "Bet amount" by default.
- `halve_bet: SharedString`: "Halve bet" by default.
- `double_bet: SharedString`: "Double bet" by default.
- `target: SharedString`: "Target" by default.
- `win_chance: SharedString`: "Win chance" by default.
- `profit_on_win: SharedString`: "Profit on win" by default.
- `slide: SharedString`: "Slide" by default.
- `starting: SharedString`: "Starting…" by default.
- `sliding: SharedString`: "Sliding…" by default.
- `enter_bet: SharedString`: "Enter a bet" by default.
- `slide_again: SharedString`: "Slide again" by default.
- `recent_slides: SharedString`: "Recent slides" by default.
- `recent_empty: SharedString`: "Recent rounds show here" by default.
- `sound: SharedString`: "Sound" by default.
- `state_starting: SharedString`: "Starting" by default.
- `state_sliding: SharedString`: "Sliding · needs {target}" by default.
- `state_won: SharedString`: "Won · beat {target}" by default.
- `state_missed: SharedString`: "Missed · needed {target}" by default.
- `state_idle: SharedString`: "{chance} chance of {target} · marked cards win" by default.
- `announce_sliding: SharedString`: "Sliding. Target {target}." by default.
- `announce_failed: SharedString`: "Couldn't start the round. Try again." by default.
- `announce_win: SharedString`: "Landed on {result}. Win, target {target}." by default.
- `announce_loss: SharedString`: "Landed on {result}. Loss, target {target}." by default.

</details>
