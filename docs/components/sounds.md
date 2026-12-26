<!-- Written by parity/pages.mjs -->
# Sounds

[Motion](motion.md) · [Micro interactions](micro-interactions.md) · [Blocks](blocks.md) · [Agents and chat](agents.md) · [Charts](charts.md) · [Casino](casino.md) · **Sounds** · [All components by purpose](README.md)

This library is on the left, beUI in Chrome on the right. Click a picture to play it. The numbers are
[explained here](../../README.md#how-close-it-is).

"All options" has everything public in the component's module. Methods return the component unless
something else is written. The [guide](../GUIDE.md) says how to use a value or a handler from your view.

## Sounds

Fifty short sounds for an interface. Components play theirs with `.sound(true)`.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/sounds/sounds.still.webp" width="640" alt="Sounds, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/sounds/sounds.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/sounds/sounds.webp) · `beui::sounds` · feature `sounds` · difference 0.12, at worst 0.20

```rust
use beui::{button::Button, prelude::*, sounds};
Button::new("send")
    .label("Send")
    .on_click(|_, _, cx| sounds::CHIME.play(cx));
```

<details><summary>All options</summary>

- `BELL: Sound`: A resonant brass bell chime with rich natural partials, for alarms, timers and reminders.
- `BUBBLE: Sound`: A rounded liquid droplet pop, for incoming chat bubbles, reactions and comments.
- `BURST: Sound`: A celebratory triple-pop sparkle, for rewards, confetti celebrations and level-ups.
- `BUZZ: Sound`: A short low haptic buzz, for rejected input, validation errors or boundary collisions.
- `CAMERA: Sound`: A two-stroke camera shutter: an initial mirror-flip click and a second curtain strike.
- `CHECK: Sound`: A crisp tactile stroke and warm upward acoustic knock, for checking off a task.
- `CHIME: Sound`: A three-note ascending arpeggio on tuned bells, for milestones and completions.
- `CLOSE: Sound`: The open whoosh falling and a little quicker, settling with a soft low tap, for things closing.
- `COIN: Sound`: A bright metallic coin chime with a high contact ping and long ringing overtone.
- `COLLAPSE: Sound`: An inward folding tone settling into a soft tap, for collapsing panels and closing drawers.
- `CONNECT: Sound`: A positive two-step connection chord, for connecting integrations, wallets and devices.
- `COPY: Sound`: Two quick rising glass ticks, like a small duplicate, for copying to the clipboard.
- `DELETE: Sound`: A short paper crumple that drops away, for removing or trashing an item.
- `DISCONNECT: Sound`: A gentle downward release pop, for unlinking accounts or disconnecting devices.
- `DISMISS: Sound`: A quick airy flick that drops away, for dismissing toasts and notifications.
- `DOCK: Sound`: A cushioned magnetic dock thump, for pinning side panels and minimizing windows.
- `DROP: Sound`: A soft thud with a small bounce, like an item settling on a desk, for dropping a dragged item into place.
- `ERROR: Sound`: Two dull wooden knocks falling, with a soft beat in each, for a failed action.
- `EXPAND: Sound`: A gentle blooming whoosh opening outward, for expanding accordions, cards and sheets.
- `HEART: Sound`: A warm two-beat acoustic pulse, for likes, favorites and bookmark interactions.
- `LIFT: Sound`: A soft lift click with rising resonance, for picking up or starting to drag an item.
- `LOCK: Sound`: A solid mechanical latch engaging with a tumbler click and deep lock body thump.
- `NAVIGATE: Sound`: A quick airy slide, like a page passing under a hand, for moving between pages, steps or slides.
- `NOTIFY: Sound`: A small struck bell with a slow shimmer, for a new message or toast.
- `OPEN: Sound`: A soft rising whoosh that lands with a light glass touch, for menus, popovers and dialogs opening.
- `PING: Sound`: A pure high crystalline bell ring, for mentions, badges and live activity alerts.
- `POP: Sound`: A rounded bubbly pop sweeping quickly upward, for chips, badges and notifications.
- `PRESS: Sound`: A physical button: a switch click that settles twice over a soft thump and a little casing ring.
- `RECEIVE: Sound`: Two soft descending mallet notes, for incoming chat messages and replies.
- `REFRESH: Sound`: A springy upward swirl with a soft release chime, for pull-to-refresh and feed updates.
- `REVEAL: Sound`: A soft upward glass flourish, for revealing hidden content, passwords and secret keys.
- `SELECT: Sound`: A crisp detent, like a dial clicking into a notch, for tabs, segmented controls and menu choices.
- `SEND: Sound`: An upward airy whoosh with a clean release tap, for sending messages and emails.
- `SHUTTER: Sound`: A rapid mechanical aperture leaf snap with metallic body ring, for camera snapshots.
- `SNAP: Sound`: A sharp mechanical latch click, for magnets, grid snapping and docking into place.
- `STAR: Sound`: A bright crystalline sparkle chime, for starring repositories and bookmarks.
- `SUCCESS: Sound`: Two soft mallet notes on a wooden bar, rising a fifth, for a saved or completed action.
- `SWIPE: Sound`: An airy whoosh with subtle friction contact, for gesture swipes, carousels and page turns.
- `SWITCH: Sound`: A tactile hardware rocker switch with a double micro-click, for toggle switches.
- `TAP: Sound`: A fingertip on glass: a crisp contact, a small glass ring and a soft knock under it.
- `TICK: Sound`: A tiny dry metal tick, for counters, sliders, pickers and loading steps.
- `TIMER: Sound`: A dry hollow woodblock pulse, for countdown timers, metronomes and turn-counters.
- `TOGGLE_ON: Sound`: A two-stage snap rising into place, for switching something on.
- `TOGGLE_OFF: Sound`: The same snap falling into place, for switching something off.
- `TRASH: Sound`: A hollow wooden-metallic drop with a short textured rustle, for discarding an item.
- `TYPE: Sound`: A keystroke: the key's click, its spring, and a soft thock as it bottoms out.
- `UNLOCK: Sound`: Two quick rising metal clicks, like a mechanical tumbler releasing, for unlocking.
- `WARNING: Sound`: Two even taps on a small glass block, for a heads-up that needs a look.
- `WHISPER: Sound`: An ultra-soft acoustic puff, for subtle hover hints, tooltips and micro-badges.
- `ALL: &[Sound]`: Every sound, by name.

</details>
