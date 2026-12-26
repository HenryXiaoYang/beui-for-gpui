<!-- Written by parity/pages.mjs -->
# Micro interactions

[Motion](motion.md) · **Micro interactions** · [Blocks](blocks.md) · [Agents and chat](agents.md) · [Charts](charts.md) · [Casino](casino.md) · [Sounds](sounds.md)

This library is on the left, beUI in Chrome on the right. Click a picture to play it. The numbers are
[explained here](../../README.md#how-close-it-is).

## Add to Cart

An add to cart button that morphs into a quantity stepper: the pill resizes, minus and plus open out from the centre, and the count rolls.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/add-to-cart.still.webp" width="640" alt="Add to Cart, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/add-to-cart.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/add-to-cart.webp) · `beui::add_to_cart` · feature `add-to-cart` · difference 0.28, at worst 2.79

```rust
use beui::{add_to_cart::AddToCart, prelude::*};
AddToCart::new("mug")
    .max(10)
    .on_quantity_change(|quantity, _, _| println!("{quantity} mugs"));
```

> Add to Cart, Resend Button and Reaction Picker leave out beUI bugs. The first resize jumps; the first cooldown is full from the start; the reaction's name is cut off; sparks play twice.

## Back To Top

A round back to top button whose ring fills as you scroll; it springs in past a threshold, its arrow turns primary at the end, and on press the arrow launches up and out as the page scrolls smoothly to the top.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/back-to-top.still.webp" width="640" alt="Back To Top, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/back-to-top.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/back-to-top.webp) · `beui::back_to_top` · feature `back-to-top` · difference 0.00, at worst 0.26

```rust
use beui::{back_to_top::BackToTop, prelude::*};
let scroll = gpui::ScrollHandle::new();
div()
    .relative()
    .child(
        div()
            .id("page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&scroll),
    )
    .child(
        BackToTop::new("top", &scroll)
            .absolute()
            .right_3()
            .bottom_3(),
    );
```

## Bookmark Button

A save toggle that drops a filled ribbon into the bookmark from above, cuts a check into it and morphs the label to Saved.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/bookmark-button.still.webp" width="640" alt="Bookmark Button, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/bookmark-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/bookmark-button.webp) · `beui::bookmark_button` · feature `bookmark-button` · difference 0.12, at worst 0.32

```rust
use beui::{bookmark_button::BookmarkButton, prelude::*};
BookmarkButton::new("save")
    .name("Weekly report")
    .on_saved_change(|saved, _, _| println!("saved: {saved}"));
```

## Clap Button

A clap button with a count: each tap smacks the hands together, fans out a small burst of lines and kicks a springy +N streak bubble while the total rolls up; holding claps at a steady rate, and at the cap the hands shake instead.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/clap-button.still.webp" width="640" alt="Clap Button, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/clap-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/clap-button.webp) · `beui::clap_button` · feature `clap-button` · difference 0.14, at worst 0.20

```rust
use beui::{clap_button::ClapButton, prelude::*};
ClapButton::new("clap")
    .default_count(128)
    .on_claps_change(|claps, _, _| println!("clapped {claps} times"));
```

## Click Burst

Wrap any clickable element and each click throws a small burst of stars and dots from the point you click: a moment of delight on a check, a like or a save.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/click-burst.still.webp" width="640" alt="Click Burst, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/click-burst.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/click-burst.webp) · `beui::click_burst` · feature `click-burst` · difference 0.21, at worst 0.34

```rust
use beui::{click_burst::ClickBurst, prelude::*};
ClickBurst::new("save").child(
    div()
        .id("button")
        .on_click(|_, _, _| {})
        .child(text("Save")),
);
```

## Confetti

Confetti for success moments, called like a toast: confetti() from any handler throws a burst from a button or a point, on one canvas that exists only while pieces fall.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/confetti.still.webp" width="640" alt="Confetti, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/confetti.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/confetti.webp) · `beui::confetti` · feature `confetti` · difference 0.03, at worst 0.05

```rust
use beui::{confetti::Confetti, prelude::*};
div().id("done").on_click(|event, window, cx| {
    Confetti::new()
        .origin(event.position())
        .throw(window, cx)
        .detach();
});
```

## Copy Button

Copies text and confirms it: the pill tints, the icon blurs into a check that draws its stroke, and Copy morphs letter by letter into Copied.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/copy-button.still.webp" width="640" alt="Copy Button, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/copy-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/copy-button.webp) · `beui::copy_button` · feature `copy-button` · difference 0.06, at worst 0.33

```rust
use beui::{copy_button::CopyButton, prelude::*};
CopyButton::new("copy", "cargo add beui").show_label(true);
```

## Delete Button

A bin button that opens into a cross and a tick to confirm, then a spinner while it deletes, then a drawn check with Deleted.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/delete-button.still.webp" width="640" alt="Delete Button, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/delete-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/delete-button.webp) · `beui::delete_button` · feature `delete-button` · difference 0.01, at worst 0.37

```rust
use beui::{delete_button::DeleteButton, prelude::*};
use gpui::Task;

DeleteButton::new("delete")
    .on_delete(|_, cx| cx.background_spawn(async { std::fs::remove_file("draft.txt") }));
```

> Delete Button's pill shrinks after a quick cancel. In beUI it stays 68px wide around the bin, against its own comment.

## Download Button

A download where the whole button is the progress bar: colour sweeps across with drifting stripes, the label turns white as the fill passes, then it folds into a round check badge.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/download-button.still.webp" width="640" alt="Download Button, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/download-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/download-button.webp) · `beui::download_button` · feature `download-button` · difference 0.23, at worst 2.51

```rust
use beui::{download_button::DownloadButton, prelude::*};
async fn read_chunk(nth: usize) -> std::io::Result<()> {
    Ok(())
}
DownloadButton::new("download").on_download(|progress, _, cx| {
    cx.spawn(async move |cx| {
        for chunk in 0..20 {
            read_chunk(chunk).await?;
            progress.report((chunk + 1) as f32 / 20., cx);
        }
        Ok::<_, std::io::Error>(())
    })
});
```

> Download Button's stripes run without a jump. beUI restarts them after 16px though they repeat every 11.3px.

## Follow Button

Follow in three beats: the pill closes into a circle with a spinner, a check draws itself in, then it opens into Following.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/follow-button.still.webp" width="640" alt="Follow Button, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/follow-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/follow-button.webp) · `beui::follow_button` · feature `follow-button` · difference 0.03, at worst 1.17

```rust
use beui::{follow_button::FollowButton, prelude::*};
FollowButton::new("follow")
    .name("Ada Lovelace")
    .on_following_change(|following, _, _| println!("following: {following}"));
```

> Follow Button always shows its spinner. In beUI following again after an early cancel skips the spinner and the check.

> Buttons with round ends, such as Follow Button, take the pointer in their whole box. Chrome leaves out the corners beyond the curve; GPUI knows only rectangles.

## Like Button

A heart toggle that pops, throws a ring of sparks and rolls its count up when liked, and drains back quietly when unliked.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/like-button.still.webp" width="640" alt="Like Button, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/like-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/like-button.webp) · `beui::like_button` · feature `like-button` · difference 0.07, at worst 0.15

```rust
use beui::{like_button::LikeButton, prelude::*};
LikeButton::new("like")
    .count(128)
    .on_liked_change(|liked, _, _| println!("liked: {liked}"));
```

## Lock Toggle

A padlock whose shackle drops home with a knock as the body fills solid and the key turns, then pops up and swings open on unlock.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/lock-toggle.still.webp" width="640" alt="Lock Toggle, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/lock-toggle.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/lock-toggle.webp) · `beui::lock_toggle` · feature `lock-toggle` · difference 0.10, at worst 1.02

```rust
use beui::{lock_toggle::LockToggle, prelude::*};
LockToggle::new("lock").on_locked_change(|locked, _, _| println!("locked: {locked}"));
```

## Message Status

Delivery badges for chat: a progress ring closes into a check badge, a second badge slides out from behind it, and both fill blue when read.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/message-status.still.webp" width="640" alt="Message Status, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/message-status.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/message-status.webp) · `beui::message_status` · feature `message-status` · difference 0.07, at worst 0.46

```rust
use beui::{
    message_status::{MessageStatus, MessageStatusValue},
    prelude::*,
};
MessageStatus::new("status", MessageStatusValue::Delivered).show_label(true);
```

> Message Status colors its front badge 0.1s after the back one. beUI wants that, but motion never updates the delay.

## Mute Toggle

A speaker that recoils as its waves fold back in and a slash cuts through it, then pumps the waves back out with a ripple on unmute.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/mute-toggle.still.webp" width="640" alt="Mute Toggle, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/mute-toggle.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/mute-toggle.webp) · `beui::mute_toggle` · feature `mute-toggle` · difference 0.07, at worst 0.15

```rust
use beui::{mute_toggle::MuteToggle, prelude::*};
MuteToggle::new("mute").on_muted_change(|muted, _, _| println!("muted: {muted}"));
```

## Notification Bell

A bell that swings from its top with ring waves and a lagging clapper; the badge pops from its shoulder, bumps on each new count, and tucks back in when read.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/notification-bell.still.webp" width="640" alt="Notification Bell, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/notification-bell.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/notification-bell.webp) · `beui::notification_bell` · feature `notification-bell` · difference 0.04, at worst 0.11

```rust
use beui::{notification_bell::NotificationBell, prelude::*};
let unread = 3;
NotificationBell::new("bell")
    .count(unread)
    .on_count_change(|count, _, _| println!("{count} left"));
```

## Password Reveal

A password input whose eye morphs shut with lashes and springs back open, while each masked dot bursts and its letter bounces in left to right, then squashes back into a dot right to left on hide.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/password-reveal.still.webp" width="640" alt="Password Reveal, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/password-reveal.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/password-reveal.webp) · `beui::password_reveal` · feature `password-reveal` · difference 0.10, at worst 0.89

```rust
use beui::{password_reveal::PasswordReveal, prelude::*};
PasswordReveal::new("password")
    .placeholder("Password")
    .on_change(|password, _, _| println!("{} letters", password.len()));
```

## Pin Button

A pin toggle: pinning lifts and leans the pin, then drops it into place with a bounce while a shadow grows under the tip, a ring pulses where it lands and the head fills; unpinning pops it up and back to the outline, faster.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/pin-button.still.webp" width="640" alt="Pin Button, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/pin-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/pin-button.webp) · `beui::pin_button` · feature `pin-button` · difference 0.05, at worst 0.55

```rust
use beui::{pin_button::PinButton, prelude::*};
PinButton::new("pin")
    .name("Launch checklist")
    .on_pinned_change(|pinned, _, _| println!("pinned: {pinned}"));
```

## Poll Vote

A one-tap poll: your ring fills with a check, your bar leads a wave of bars to their shares, and the percentages and vote total count up.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/poll-vote.still.webp" width="640" alt="Poll Vote, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/poll-vote.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/poll-vote.webp) · `beui::poll_vote` · feature `poll-vote` · difference 0.11, at worst 0.20

```rust
use beui::{
    poll_vote::{PollOption, PollVote},
    prelude::*,
};
PollVote::new("poll")
    .options([
        PollOption::new("springs", "Springs", 42),
        PollOption::new("curves", "Easing curves", 27),
    ])
    .on_change(|id, _, _| println!("voted for {id}"));
```

## Reaction Picker

A reaction button whose tray grows out of it in colour; the one you pick arcs onto the button, which catches it with a burst as the count rolls.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/reaction-picker.still.webp" width="640" alt="Reaction Picker, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/reaction-picker.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/reaction-picker.webp) · `beui::reaction_picker` · feature `reaction-picker` · difference 0.07, at worst 0.51

```rust
use beui::{prelude::*, reaction_picker::Reaction};
Reaction::new("rocket", "Rocket", || {
    div().type_px(20., 20.).child(text("🚀"))
});
```

> Add to Cart, Resend Button and Reaction Picker leave out beUI bugs. The first resize jumps; the first cooldown is full from the start; the reaction's name is cut off; sparks play twice.

## Refresh Button

Arrows that wind back, spin up into a breathing spinner arc, then coast to land upright and hand over to a check as Refresh morphs to Updated.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/refresh-button.still.webp" width="640" alt="Refresh Button, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/refresh-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/refresh-button.webp) · `beui::refresh_button` · feature `refresh-button` · difference 0.11, at worst 0.95

```rust
use beui::{prelude::*, refresh_button::RefreshButton};
RefreshButton::new("refresh").on_refresh(|_, cx| {
    cx.background_spawn(async {
        std::fs::read_to_string("feed.json")?;
        Ok::<_, std::io::Error>(())
    })
});
```

> Refresh Button's arrows come to rest upright when the refresh fails. beUI leaves them at the angle they had.

## Resend Button

A resend code button that is its own timer: a primary tint charges across the pill as the seconds roll down, then it turns solid with a spinning arrow, sends, and pops a check with Code sent.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/resend-button.still.webp" width="640" alt="Resend Button, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/resend-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/resend-button.webp) · `beui::resend_button` · feature `resend-button` · difference 1.89, at worst 2.39

```rust
use beui::{prelude::*, resend_button::ResendButton};
ResendButton::new("resend")
    .seconds(60)
    .on_resend(|_, cx| cx.background_spawn(async { std::fs::write("code.txt", "4096") }));
```

> Add to Cart, Resend Button and Reaction Picker leave out beUI bugs. The first resize jumps; the first cooldown is full from the start; the reaction's name is cut off; sparks play twice.

## Send Button

A send you can watch go: the paper plane winds up and takes off with a contrail, dots bounce while it sends, a check pops in, and the plane loops back.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/send-button.still.webp" width="640" alt="Send Button, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/send-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/send-button.webp) · `beui::send_button` · feature `send-button` · difference 0.09, at worst 0.75

```rust
use beui::{prelude::*, send_button::SendButton};
SendButton::new("send")
    .on_send(|_, cx| cx.background_spawn(async { std::fs::write("outbox.txt", "Hello") }));
```

## Share Button

A round share button that fans its actions out on an arc, names each on hover, and turns the chosen one into a check. You decide what each action does.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/share-button.still.webp" width="640" alt="Share Button, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/share-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/share-button.webp) · `beui::share_button` · feature `share-button` · difference 0.10, at worst 0.33

```rust
use beui::{prelude::*, share_button::ShareButton};
use gpui::{ClipboardItem, Task};

ShareButton::new("share").on_action(|action, _, cx| {
    if action == "copy" {
        cx.write_to_clipboard(ClipboardItem::new_string("https://beui.dev".into()));
    }
    Task::ready(Ok::<_, ()>(()))
});
```

> Share Button stays open when an action of an earlier opening finishes. In beUI that closes it.

## Star Rating

A star rating where a new score waves down the row: stars hop and fill in turn, the chosen one pops with sparks, and lowering it drains back.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/star-rating.still.webp" width="640" alt="Star Rating, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/star-rating.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/star-rating.webp) · `beui::star_rating` · feature `star-rating` · difference 0.09, at worst 0.58

```rust
use beui::{prelude::*, star_rating::StarRating};
StarRating::new("rating")
    .default_value(3)
    .on_change(|stars, _, _| println!("{stars} stars"));
```

## Status Icon

One status icon that morphs instead of swapping: a breathing arc spins while syncing, then sweeps on to close the ring, which fills green, amber or red as a white check, exclamation or cross draws in.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/status-icon.still.webp" width="640" alt="Status Icon, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/status-icon.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/status-icon.webp) · `beui::status_icon` · feature `status-icon` · difference 0.27, at worst 0.41

```rust
use beui::{
    prelude::*,
    status_icon::{Status, StatusIcon},
};
StatusIcon::new("sync", Status::Syncing).size(24.);
```

## Task Check

A to-do row whose round box pops full with a bouncy check and a ripple, then a wavy pen stroke strikes through the task text and springs straight as it dims, retracting faster on undo.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/task-check.still.webp" width="640" alt="Task Check, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/task-check.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/task-check.webp) · `beui::task_check` · feature `task-check` · difference 0.08, at worst 0.30

```rust
use beui::{prelude::*, task_check::TaskCheck};
TaskCheck::new("release")
    .label("Ship the update")
    .on_change(|done, _, _| println!("done: {done}"));
```

> Checkbox, Bottom Sheet, Task Check, Stateful Button and Bounce Sidebar leave out one beUI bug each. The mark stays blurred after a quick re-check; the sheet sticks when its handle is pressed as it opens; every task row has two tab stops; the label is cut off until the font has loaded; the dot starts at the top of the list for a frame.

> Task Check takes one press of Tab. In beUI the label is a stop of its own, probably because of its press animation, and shows the browser outline before the checkbox shows the ring written for it.

## Text Morph

Text that morphs between strings: shared letters glide into place while new ones spring up one by one and old ones drop away. For button states.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/text-morph.still.webp" width="640" alt="Text Morph, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/text-morph.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/text-morph.webp) · `beui::text_morph` · feature `text-morph` · difference 0.03, at worst 2.54

```rust
use beui::{prelude::*, text_morph::TextMorph};
let saved = true;
TextMorph::new("label", if saved { "Saved" } else { "Save" });
```

> Text Morph measures its letters without the scale of what is around it. Its comment says so, but beUI includes it, so letters slide in from the wrong place while a button is pressed.

## Upvote Button

A vote toggle that fills with colour from the bottom as the arrow shoots out the top, a +1 floats away and the count rolls up.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/upvote-button.still.webp" width="640" alt="Upvote Button, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/upvote-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/upvote-button.webp) · `beui::upvote_button` · feature `upvote-button` · difference 0.09, at worst 0.24

```rust
use beui::{prelude::*, upvote_button::UpvoteButton};
UpvoteButton::new("upvote", 482).on_voted_change(|voted, _, _| println!("voted: {voted}"));
```
