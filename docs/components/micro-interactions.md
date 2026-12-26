<!-- Written by parity/pages.mjs -->
# Micro interactions

[Motion](motion.md) · **Micro interactions** · [Blocks](blocks.md) · [Agents and chat](agents.md) · [Charts](charts.md) · [Casino](casino.md) · [Sounds](sounds.md) · [All components by purpose](README.md)

This library is on the left, beUI in Chrome on the right. Click a picture to play it. The numbers are
[explained here](../../README.md#how-close-it-is).

"All options" has everything public in the component's module. Methods return the component unless
something else is written. The [guide](../GUIDE.md) says how to use a value or a handler from your view.

## Add to Cart

Turns into a quantity stepper once pressed.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/add-to-cart.still.webp" width="640" alt="Add to Cart, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/add-to-cart.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/add-to-cart.webp) · `beui::add_to_cart` · feature `add-to-cart` · difference 0.28, at worst 2.79

```rust
use beui::{add_to_cart::AddToCart, prelude::*};
AddToCart::new("mug")
    .max(10)
    .on_quantity_change(|quantity, _, _| println!("{quantity} mugs"));
```

> Add to Cart, Resend Button and Reaction Picker leave out beUI bugs. The first resize jumps; the first cooldown is full from the start; the reaction's name is cut off; sparks play twice.

<details><summary>All options</summary>

**`AddToCart`** An add to cart button that morphs into a quantity stepper: the pill resizes, the label folds
away, and minus and plus open out from the centre around a rolling count. Removing the last item
folds it back.

It keeps its own quantity unless `quantity` is given.

Takes GPUI's style methods.

- `AddToCart::new(id: impl Into<ElementId>)`: Starts with nothing in the cart. `id` must be unique among its siblings.
- `.quantity(u32)`: Items in the cart, when the caller keeps that. 0 shows the add button.
- `.default_quantity(u32)`: Items in the cart to start with, when it keeps its own quantity.
- `.on_quantity_change(impl Fn(u32, &mut Window, &mut App))`: Called with the new quantity when an item is added or removed.
- `.max(u32)`: The most items one cart line can hold. 99 by default.
- `.disabled(bool)`: Blocks adding and stepping, and dims the button.
- `.labels(AddToCartLabels)`: Replaces the text of the button and what screen readers hear, which are in English.
- `.sound(bool)`: Plays a drop on add, a tick per step and a crumple on remove.
- `.morph_width(bool)`: Whether the pill resizes to fit what it shows. On by default. Turn it off and give it a width, for example `w_full()`, to keep one size.

**`AddToCartLabels`** The words of an `AddToCart`. All but `add` are only for assistive technology.

- `add: SharedString`: Text of the button while the cart is empty, "Add to cart" by default.
- `increase: SharedString`: Name of the plus button for screen readers, "Add one" by default.
- `decrease: SharedString`: Name of the minus button for screen readers, "Remove one" by default.
- `remove: SharedString`: Name of the bin that replaces the minus at the last item, "Remove from cart" by default.
- `quantity: SharedString`: Read out when the quantity changes, "{count} in cart" by default.

</details>

## Back To Top

Appears after scrolling, shows how far, and scrolls back.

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

<details><summary>All options</summary>

**`BackToTop`** A round back to top button whose ring fills as something scrolls. It springs in past a
`threshold`, and a press launches its arrow and scrolls smoothly to the top,
unless the user scrolls meanwhile.

Give it the scroll handle of what it scrolls, and put it in the same view, over the content:
`.absolute().right_3().bottom_3()`.

Takes GPUI's style methods.

- `BackToTop::new(id: impl Into<ElementId>, scroll: &ScrollHandle)`: `scroll` is the handle that the content has from `track_scroll`. `id` must be unique among its siblings.
- `.threshold(impl Into<Pixels>)`: How far the content must have scrolled before the button shows, 300px by default.
- `.label(impl Into<SharedString>)`: Its name, "Back to top" by default. A tooltip shows it.
- `.sound(bool)`: Plays a rising lift when pressed.
- `.disabled(bool)`: Fades it, and takes no presses and no focus. It still shows, and its ring still fills.
- `.track_focus(&FocusHandle)`: Uses this handle instead of one of its own, to focus the button from code while it shows.
- `.handle(&ButtonHandle)`: Lets code press the button while it shows.
- `.on_press(impl Fn(&mut Window, &mut App))`: Called on each press, as it starts to scroll.

**`ButtonHandle`** Presses a button from code, as a click would. Keep it with your state and give it to the
button's `handle`.

- `.press(window: &mut Window, cx: &mut App)`: Does nothing while the button is busy, disabled or not there.

</details>

## Bookmark Button

Saves and unsaves.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/bookmark-button.still.webp" width="640" alt="Bookmark Button, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/bookmark-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/bookmark-button.webp) · `beui::bookmark_button` · feature `bookmark-button` · difference 0.12, at worst 0.32

```rust
use beui::{bookmark_button::BookmarkButton, prelude::*};
BookmarkButton::new("save")
    .name("Weekly report")
    .on_saved_change(|saved, _, _| println!("saved: {saved}"));
```

<details><summary>All options</summary>

**`BookmarkButton`** A save toggle. A filled ribbon drops into the bookmark from above, a check cuts into it and the
label morphs into Saved. Unsaving lifts the ribbon back out.

It keeps its own state unless `saved` is given.

Takes GPUI's style methods.

- `BookmarkButton::new(id: impl Into<ElementId>)`: Starts unsaved. `id` must be unique among its siblings.
- `.saved(bool)`: Whether the item is saved, when the caller keeps that.
- `.default_saved(bool)`: Whether it starts saved, when it keeps its own state.
- `.on_saved_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state on each press.
- `.icon_only(bool)`: Shows only the bookmark, without Save or Saved beside it.
- `.name(impl Into<SharedString>)`: What is being saved, for assistive technology.
- `.sound(bool)`: Plays a soft drop on save and a tap on unsave.
- `.labels(BookmarkButtonLabels)`: Its words, for translation.
- `.disabled(bool)`: Dims it and takes it out of the Tab order. It can't be pressed.
- `.track_focus(&FocusHandle)`: Lets the app focus it, with a handle of the app's own.

**`BookmarkButtonLabels`** The words of a `BookmarkButton`.

- `save: SharedString`: Text of the button while it isn't saved, and its name without a `name`, "Save" by default.
- `saved: SharedString`: Text of the button once it is saved, "Saved" by default.
- `save_name: SharedString`: Names the button when it has a `name`, "Save {name}" by default.

</details>

## Clap Button

Counts claps, one for each press or many while it is held.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/clap-button.still.webp" width="640" alt="Clap Button, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/clap-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/clap-button.webp) · `beui::clap_button` · feature `clap-button` · difference 0.14, at worst 0.20

```rust
use beui::{clap_button::ClapButton, prelude::*};
ClapButton::new("clap")
    .default_count(128)
    .on_claps_change(|claps, _, _| println!("clapped {claps} times"));
```

<details><summary>All options</summary>

**`ClapButton`** A clap button with a count. Each tap smacks the hands together, fans out a small burst of lines
and kicks a +N bubble with this streak's claps, while the total rolls up. Holding it claps at a
steady rate. At the cap the hands shake instead and the bubble shows the cap.

It keeps its own numbers unless `count` and `claps` are given.

Takes GPUI's style methods.

- `ClapButton::new(id: impl Into<ElementId>)`: Starts at a count of 0. The claps and the streak are kept under `id`, so it must be unique among its siblings.
- `.count(u64)`: Claps from everyone, the viewer's included, when the caller keeps them.
- `.default_count(u64)`: Claps from everyone to start with, when it keeps its own total.
- `.on_count_change(impl Fn(u64, &mut Window, &mut App))`: Called with the new total after each clap.
- `.claps(u64)`: Claps from this viewer, when the caller keeps them.
- `.default_claps(u64)`: Claps from this viewer to start with, when it keeps them itself.
- `.on_claps_change(impl Fn(u64, &mut Window, &mut App))`: Called with the viewer's new number of claps after each clap.
- `.max_claps(u64)`: The most claps one viewer can give. 50 by default. A press at the cap shakes the hands.
- `.labels(ClapButtonLabels)`: Replaces the texts of the bubble and the name for screen readers, for translation. The count itself is always plain digits.
- `.sound(bool)`: Plays a pop per clap, higher as the streak grows, and a low tap at the cap.
- `.disabled(bool)`: Dims it and stops it from being clapped, by the pointer, by a key and by its `handle`. It is left out of the Tab order.
- `.track_focus(&FocusHandle)`: Uses your focus handle instead of one of its own, to focus the button from code.
- `.handle(&ButtonHandle)`: Lets code press the button.

**`ButtonHandle`** Presses a button from code, as a click would. Keep it with your state and give it to the
button's `handle`.

- `.press(window: &mut Window, cx: &mut App)`: Does nothing while the button is busy, disabled or not there.

**`ClapButtonLabels`** The words of a `ClapButton`.

- `label: SharedString`: Its name for assistive technology, where `{count}` stands for the total. "Clap, {count} claps" by default.
- `label_max: SharedString`: Its name for assistive technology once the viewer can't clap any more, where `{count}` stands for the total. "Clap, {count} claps, limit reached" by default.
- `streak: SharedString`: The bubble during a streak of `{count}`. "+{count}" by default.
- `max: SharedString`: The bubble at the cap of `{max}`. "{max} max" by default.

</details>

## Click Burst

Sparks where its content is pressed.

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

<details><summary>All options</summary>

**`ClickBurst`** Wraps anything that can be clicked and throws a small burst of stars and dots from each click.
What it wraps keeps its own behaviour. With reduced motion nothing is drawn.

It can't tell when what it wraps is disabled: pass that to `disabled` too.

Takes GPUI's style methods and children.

- `ClickBurst::new(id: impl Into<ElementId>)`: Draws nothing by itself; add the button or anything else that is clicked as a child. Its bursts are kept under `id`, so it must be unique among its siblings.
- `.disabled(bool)`: Stops clicks from bursting, for example while they uncheck a task instead of checking it.
- `.origin(BurstOrigin)`: Where bursts start, `BurstOrigin::Pointer` by default.
- `.count(usize)`: How many pieces fly out, 12 by default.
- `.spread(impl Into<Pixels>)`: How far the pieces fly in pixels, 34 by default.
- `.colors(impl IntoIterator<Item = impl Into<Hsla>>)`: The pieces' colors, in turn. Green, amber, sky and the theme's primary color by default.
- `.on_click(impl Fn(&ClickEvent, &mut Window, &mut App))`: Called on each click, whether it bursts or not.

**`BurstOrigin`** Where a `ClickBurst` starts.

- `Pointer` (default): Where it was clicked, or the centre when that was done with the keyboard.
- `Center`: The centre of what is wrapped.

</details>

## Confetti

Confetti from a button or a point.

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

<details><summary>All options</summary>

**`Confetti`** Confetti for success moments. `throw` it from any handler, as often as you like.

It is drawn by the window's `confetti_layer`, which you add to your root view once. With
reduced motion nothing is thrown.

- `Confetti::new()`: 80 pieces thrown upwards from the centre of the window. Nothing happens until `throw`.
- `.origin(Point<Pixels>)`: Where the burst starts, in window coordinates. The centre of the window by default.
- `.from_element(element: &BoundsTracker, cx: &App)`: Starts the burst from the centre of an element.
- `.count(usize)`: How many pieces to throw, 80 by default.
- `.colors(impl IntoIterator<Item = impl Into<Hsla>>)`: The pieces' colors, in turn. The theme's primary color and five accents by default.
- `.angle(f32)`: Where to throw in degrees: 90, the default, is straight up and 0 is right.
- `.spread(f32)`: How wide the throw fans out around its angle, 70 degrees by default.
- `.power(f32)`: Multiplies the launch speed: 0.5 is a small pop, 1.5 a big one.
- `.throw(window: &mut Window, cx: &mut App) -> Task<()>`: Throws a burst. The task is done when the last piece in the window has gone; dropping it doesn't stop the burst. Does nothing in a window without a `confetti_layer`.

**`ConfettiLayer`** The element that `confetti_layer` returns.

- `confetti_layer() -> ConfettiLayer`: Draws the confetti thrown in its window, over everything else. Add one anywhere in the root view. It takes no space and no input, and costs nothing while no piece is in the air.

</details>

## Copy Button

Copies text and shows that it did.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/copy-button.still.webp" width="640" alt="Copy Button, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/copy-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/copy-button.webp) · `beui::copy_button` · feature `copy-button` · difference 0.06, at worst 0.33

```rust
use beui::{copy_button::CopyButton, prelude::*};
CopyButton::new("copy", "cargo add beui").show_label(true);
```

<details><summary>All options</summary>

**`CopyButton`** Copies text and confirms it: the pill tints, the icon blurs into a check that draws itself, and
with a label Copy morphs into Copied.

Takes GPUI's style methods.

- `CopyButton::new(id: impl Into<ElementId>, value: impl Into<SharedString>)`: A button that copies `value`.
- `CopyButton::lazy(id: impl Into<ElementId>, value: impl Fn(&mut Window, &mut App) -> Task<Result<SharedString>>)`: A button that finds the text to copy when it is pressed. It confirms once the task is done and the text is on the clipboard, and stays as it is if the task fails. Another press starts over. The task goes on if the button disappears.
- `.on_copy(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the text once it is on the clipboard.
- `.timeout(Duration)`: How long it says that it has copied, 1.6 seconds by default.
- `.show_label(bool)`: Shows Copy and Copied next to the icon.
- `.sound(bool)`: Plays two quick ticks once the text is copied.
- `.labels(CopyButtonLabels)`: Its words, for translation.
- `.disabled(bool)`: Dims it and takes it out of the Tab order. It can't be pressed.
- `.track_focus(&FocusHandle)`: Lets the app focus it, with a handle of the app's own.

**`CopyButtonLabels`** The words of a `CopyButton`.

- `copy: SharedString`: What it says before a press, "Copy" by default. Without `show_label` only screen readers hear it.
- `copied: SharedString`: What it says once the text is copied, "Copied" by default. Screen readers hear it in any case, and `show_label` shows it.

</details>

## Delete Button

A bin that asks again before it deletes, and shows how that goes.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/delete-button.still.webp" width="640" alt="Delete Button, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/delete-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/delete-button.webp) · `beui::delete_button` · feature `delete-button` · difference 0.01, at worst 0.37

```rust
use beui::{delete_button::DeleteButton, prelude::*};
use gpui::Task;

DeleteButton::new("delete")
    .on_delete(|_, cx| cx.background_spawn(async { std::fs::remove_file("draft.txt") }));
```

> Delete Button's pill shrinks after a quick cancel. In beUI it stays 68px wide around the bin, against its own comment.

<details><summary>All options</summary>

**`DeleteButton`** A delete that asks first. Its bin opens into a cross and a tick. The tick turns into a spinner
while the delete runs, then a drawn check with "Deleted", before the bin comes back. The cross,
Escape or moving the focus away cancels.

Takes GPUI's style methods.

- `DeleteButton::new(id: impl Into<ElementId>)`: Shows a bin that does nothing but play its steps until `on_delete` is set. The step it is at is kept under `id`, so it must be unique among its siblings.
- `.on_delete(impl Fn(&mut Window, &mut App) -> Task<Result<(), E>>) where E: Debug`: Runs when the delete is confirmed. The spinner stays until the task is done, and if it fails the bin comes back; telling the user why is up to you. The task goes on if the button disappears. Return `Task::ready(Ok::<_, ()>(()))` when there is nothing to wait for.
- `.disabled(bool)`: Dims it and stops the bin, the cross and the tick from being pressed, also by its `handle`. A delete that is already running goes on.
- `.labels(DeleteButtonLabels)`: Replaces its texts, for translation. Only `deleted` is ever visible.
- `.sound(bool)`: Plays a tap when it asks, a close when that is cancelled and a crumple once deleted.
- `.handle(&ButtonHandle)`: Lets code press the bin, or the tick while it asks.

**`ButtonHandle`** Presses a button from code, as a click would. Keep it with your state and give it to the
button's `handle`.

- `.press(window: &mut Window, cx: &mut App)`: Does nothing while the button is busy, disabled or not there.

**`DeleteButtonLabels`** The words of a `DeleteButton`. All but `deleted` are only for assistive technology.

- `delete: SharedString`: Name of the bin for screen readers, "Delete" by default.
- `confirm: SharedString`: Name of the tick, which deletes, for screen readers, "Confirm delete" by default.
- `cancel: SharedString`: Name of the cross, which goes back to the bin, for screen readers, "Cancel" by default.
- `deleting: SharedString`: Read out by screen readers while the task of `on_delete` runs, "Deleting" by default.
- `deleted: SharedString`: Shown and read out for a moment once it is deleted, "Deleted" by default.

</details>

## Download Button

A button that is its own progress bar.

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

<details><summary>All options</summary>

**`DownloadButton`** A download where the whole button is the progress bar. Colour sweeps across it, the label
changes colour as the fill passes, and once it is done the pill folds into a round badge with a
check before it opens back into the button.

Takes GPUI's style methods.

- `DownloadButton::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: the state of the download is kept under it.
- `.on_download(impl Fn(DownloadProgress, &mut Window, &mut App) -> Task<Result<(), E>>) where E: Debug`: Runs the download, which says how far it is through the `DownloadProgress` it is given. The check shows once the task is done. If the task fails the button is ready again at once, without the check. The task goes on if the button disappears. Without this a press does nothing.
- `.handle(&ButtonHandle)`: Lets code press the button. The handle does nothing while the button is disabled or busy.
- `.sound(bool)`: Plays a tap on start and a chime when done.
- `.labels(DownloadButtonLabels)`: Its words, for translation.
- `.disabled(bool)`: Dims it and takes it out of the Tab order. It can't be pressed.
- `.track_focus(&FocusHandle)`: Lets the app focus it, with a handle of the app's own.

**`ButtonHandle`** Presses a button from code, as a click would. Keep it with your state and give it to the
button's `handle`.

- `.press(window: &mut Window, cx: &mut App)`: Does nothing while the button is busy, disabled or not there.

**`DownloadProgress`** Tells a `DownloadButton` how far its download is.

- `.report(progress: f32, cx: &mut impl AppContext)`: Moves the fill to `progress`, from 0 to 1. Does nothing once the download is over or the button is gone.

**`DownloadButtonLabels`** The words of a `DownloadButton`.

- `download: SharedString`: Shown while it waits to be pressed, "Download" by default.
- `downloading: SharedString`: Shown before the percentage while the download runs, "Downloading" by default.
- `downloaded: SharedString`: Read out by screen readers when the download is done, "Downloaded" by default. The button shows only a check then.
- `progress: SharedString`: Names the progress for screen readers, "Download progress" by default.

</details>

## Follow Button

Follow and Following, with a spinner while the app works.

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

<details><summary>All options</summary>

**`FollowButton`** A follow toggle in three beats: the pill closes into a circle with a spinner, a check draws
itself in, then it opens into Following. Pointing at that offers Unfollow.

It keeps its own state unless `following` is given.

Takes GPUI's style methods.

- `FollowButton::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: whether the viewer is following is kept under it.
- `.following(bool)`: Whether the viewer is following, when the caller keeps that.
- `.default_following(bool)`: Whether it starts as following, when it keeps its own state.
- `.on_following_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state on each press.
- `.name(impl Into<SharedString>)`: Who is being followed. Only screen readers hear it, in the name of the button.
- `.sound(bool)`: Plays a crisp select on follow, lower on unfollow.
- `.labels(FollowButtonLabels)`: Its words, for translation.
- `.disabled(bool)`: Dims it and takes it out of the Tab order. It can't be pressed.
- `.track_focus(&FocusHandle)`: Lets the app focus it, with a handle of the app's own.

**`FollowButtonLabels`** The words of a `FollowButton`.

- `follow: SharedString`: Shown while the viewer isn't following, "Follow" by default. Also the button's name without a `name`.
- `following: SharedString`: Shown while the viewer is following, "Following" by default.
- `unfollow: SharedString`: Shown in place of `following` while the pointer is on the button, "Unfollow" by default.
- `follow_name: SharedString`: Names the button for screen readers when it has a `name`, "Follow {name}" by default.

</details>

## Like Button

A heart with a count.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/like-button.still.webp" width="640" alt="Like Button, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/like-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/like-button.webp) · `beui::like_button` · feature `like-button` · difference 0.07, at worst 0.15

```rust
use beui::{like_button::LikeButton, prelude::*};
LikeButton::new("like")
    .count(128)
    .on_liked_change(|liked, _, _| println!("liked: {liked}"));
```

<details><summary>All options</summary>

**`LikeButton`** A heart that pops, throws sparks and rolls its count up when liked, and drains when unliked.

It keeps its own state unless `liked` is given.

Takes GPUI's style methods.

- `LikeButton::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: whether it is liked is kept under it.
- `.liked(bool)`: Whether the viewer has liked it, when the caller keeps that.
- `.default_liked(bool)`: Whether it starts liked, when it keeps its own state.
- `.on_liked_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state on each press.
- `.count(u64)`: Likes from everyone else. The viewer's own is added to it. Without it no number shows.
- `.sound(bool)`: Plays a soft tap, higher on like than on unlike.
- `.disabled(bool)`: Fades it, and takes no presses and no focus from Tab.
- `.aria_label(impl Into<SharedString>)`: Its name for assistive technology, "Like" by default.
- `.track_focus(&FocusHandle)`: Uses this handle instead of one of its own, to focus the button from code.

</details>

## Lock Toggle

Locked and unlocked.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/lock-toggle.still.webp" width="640" alt="Lock Toggle, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/lock-toggle.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/lock-toggle.webp) · `beui::lock_toggle` · feature `lock-toggle` · difference 0.10, at worst 1.02

```rust
use beui::{lock_toggle::LockToggle, prelude::*};
LockToggle::new("lock").on_locked_change(|locked, _, _| println!("locked: {locked}"));
```

<details><summary>All options</summary>

**`LockToggle`** A padlock toggle. Its shackle swings over and drops home with a knock, then the body fills
around the keyhole and the key turns. Unlocking pops the shackle up and open.

It keeps its own state unless `locked` is given.

Takes GPUI's style methods.

- `LockToggle::new(id: impl Into<ElementId>)`: A locked padlock with a word beside it. `id` is unique among its siblings, and its own state is kept under it.
- `.locked(bool)`: Whether it is locked, when the caller keeps that.
- `.default_locked(bool)`: Whether it starts locked, when it keeps its own state. It does by default.
- `.on_locked_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state on each press.
- `.icon_only(bool)`: Leaves out the word beside the padlock, "Locked" or "Unlocked".
- `.sound(bool)`: Plays a low press on lock and a light tap on unlock.
- `.labels(LockToggleLabels)`: Its words, for translation.
- `.disabled(bool)`: Dims it and takes it out of the Tab order. It can't be pressed.
- `.track_focus(&FocusHandle)`: Lets the app focus it, with a handle of the app's own.

**`LockToggleLabels`** The words of a `LockToggle`.

- `lock: SharedString`: Names the button for assistive technology, locked or not. "Lock" by default.
- `locked: SharedString`: Stands beside the padlock while it is locked. "Locked" by default.
- `unlocked: SharedString`: Stands beside the padlock while it is open. "Unlocked" by default.

</details>

## Message Status

Sending, sent, delivered and read, for a chat.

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

<details><summary>All options</summary>

**`MessageStatus`** The delivery state of a sent message as round badges. A ring fills while it sends and closes
into a check for Sent, a second badge slides out from behind it for Delivered, and both take
the primary color once it is read.

Takes GPUI's style methods.

- `MessageStatus::new(id: impl Into<ElementId>, status: MessageStatusValue)`: `status` shows as badges without a word. `id` is unique among its siblings: a new status under the same one is animated.
- `.show_label(bool)`: Shows the status as a word next to the badges.
- `.labels(MessageStatusLabels)`: Its words, for translation.

**`MessageStatusValue`** How far a message has come.

- `Sending` (default): A ring that fills slowly and never quite closes.
- `Sent`: One badge with a check.
- `Delivered`: Two badges with checks, one half behind the other.
- `Read`: Two badges in the primary color.

**`MessageStatusLabels`** The words of a `MessageStatus`.

- `sending: SharedString`: The word for a message that is being sent, which screen readers read also while it is hidden. "Sending" by default.
- `sent: SharedString`: The word for a message that was sent, which screen readers read also while it is hidden. "Sent" by default.
- `delivered: SharedString`: The word for a message that was delivered, which screen readers read also while it is hidden. "Delivered" by default.
- `read: SharedString`: The word for a message that was read, which screen readers read also while it is hidden. "Read" by default.

</details>

## Mute Toggle

Sound on and off.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/mute-toggle.still.webp" width="640" alt="Mute Toggle, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/mute-toggle.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/mute-toggle.webp) · `beui::mute_toggle` · feature `mute-toggle` · difference 0.07, at worst 0.15

```rust
use beui::{mute_toggle::MuteToggle, prelude::*};
MuteToggle::new("mute").on_muted_change(|muted, _, _| println!("muted: {muted}"));
```

<details><summary>All options</summary>

**`MuteToggle`** A speaker that recoils when it is muted, folds its waves back in and is cut by a slash. Unmuting
lifts the slash and pumps the waves back out, followed by a ripple.

It keeps its own state unless `muted` is given.

Takes GPUI's style methods.

- `MuteToggle::new(id: impl Into<ElementId>)`: A 40px round button that isn't muted. `id` is unique among its siblings, and its own state is kept under it.
- `.muted(bool)`: Whether sound is muted, when the caller keeps that.
- `.default_muted(bool)`: Whether it starts muted, when it keeps its own state.
- `.on_muted_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state on each press.
- `.aria_label(impl Into<SharedString>)`: Its name for assistive technology, "Mute" by default.
- `.sound(bool)`: Plays a falling snap on mute and a rising one on unmute.
- `.disabled(bool)`: Dims it and takes it out of the Tab order. It can't be pressed.
- `.track_focus(&FocusHandle)`: Uses this handle instead of one of its own, to focus the button from code.

</details>

## Notification Bell

A bell with a count.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/notification-bell.still.webp" width="640" alt="Notification Bell, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/notification-bell.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/notification-bell.webp) · `beui::notification_bell` · feature `notification-bell` · difference 0.04, at worst 0.11

```rust
use beui::{notification_bell::NotificationBell, prelude::*};
let unread = 3;
NotificationBell::new("bell")
    .count(unread)
    .on_count_change(|count, _, _| println!("{count} left"));
```

<details><summary>All options</summary>

**`NotificationBell`** A bell that rings when its unread count goes up. Pressing it clears the count.

It keeps its own count unless `count` is given.

Takes GPUI's style methods.

- `NotificationBell::new(id: impl Into<ElementId>)`: A 40px round button with nothing unread. `id` is unique among its siblings, and its own count is kept under it.
- `.count(usize)`: The unread count, when the caller keeps it.
- `.default_count(usize)`: The unread count it starts with, when it keeps its own.
- `.on_count_change(impl Fn(usize, &mut Window, &mut App))`: Called with 0 when a press clears the count.
- `.max(usize)`: Counts above this show as "9+". 9 by default.
- `.labels(NotificationBellLabels)`: Its words, for translation.
- `.sound(bool)`: Plays a small bell when the count goes up, and a tap when a press clears it.
- `.disabled(bool)`: Dims it and takes it out of the Tab order. It can't be pressed, but still rings when its count goes up.
- `.track_focus(&FocusHandle)`: Uses this handle instead of one of its own, to focus the button from code.

**`NotificationBellLabels`** What a `NotificationBell` is called for assistive technology.

- `notifications: SharedString`: Name of the button for screen readers with nothing unread. "Notifications" by default.
- `unread: SharedString`: Name of the button for screen readers with something unread. `{count}` is how many. "Notifications, {count} unread" by default.

</details>

## Password Reveal

A password field with an eye that shows and hides the text.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/password-reveal.still.webp" width="640" alt="Password Reveal, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/password-reveal.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/password-reveal.webp) · `beui::password_reveal` · feature `password-reveal` · difference 0.10, at worst 0.89

```rust
use beui::{password_reveal::PasswordReveal, prelude::*};
PasswordReveal::new("password")
    .placeholder("Password")
    .on_change(|password, _, _| println!("{} letters", password.len()));
```

<details><summary>All options</summary>

**`PasswordReveal`** A password field with an eye that shows and hides the text. Each dot bursts and its letter
bounces in from left to right, and hiding squashes the letters back into dots. The eye follows
the pointer and glances at the caret while it is open.

It keeps the text itself. To read or change it at any time, create a `Field` and pass it to
`field`. Whether the text shows it keeps to itself too, unless
`visible` is given. It is as wide as its parent.

Takes GPUI's style methods.

- `PasswordReveal::new(id: impl Into<ElementId>)`: An empty field with its text hidden. `id` is unique among its siblings, and the text and whether it shows are kept under it.
- `.field(&Entity<Field>)`: Shows and edits this field instead of one of its own.
- `.value(impl Into<SharedString>)`: The text, for controlled use: it changes only when this does.
- `.default_value(impl Into<SharedString>)`: The text to start with when it isn't controlled. A `field` has its own.
- `.on_change(impl Fn(&str, &mut Window, &mut App))`: Called with the new text on every edit.
- `.placeholder(impl Into<SharedString>)`: Shown while there is no text.
- `.aria_label(impl Into<SharedString>)`: Names the field for assistive technology. "Password" by default.
- `.visible(bool)`: Whether the text shows, when the caller keeps that.
- `.default_visible(bool)`: Whether the text shows at first, when it keeps its own state.
- `.on_visible_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state on each press of the eye.
- `.disabled(bool)`: Fades it, and takes no text, no focus and no press on the eye.
- `.labels(PasswordRevealLabels)`: Its words, for translation.
- `.sound(bool)`: Plays a glassy reveal on show and a light tap on hide.

**`PasswordRevealLabels`** The words of a `PasswordReveal`.

- `password: SharedString`: Names the field for assistive technology, unless `PasswordReveal::aria_label` does. "Password" by default.
- `show: SharedString`: Tooltip of the eye while the text is hidden, and its name for assistive technology in either state. "Show password" by default.
- `hide: SharedString`: Tooltip of the eye while the text shows. "Hide password" by default.

</details>

## Pin Button

Pins and unpins.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/pin-button.still.webp" width="640" alt="Pin Button, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/pin-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/pin-button.webp) · `beui::pin_button` · feature `pin-button` · difference 0.05, at worst 0.55

```rust
use beui::{pin_button::PinButton, prelude::*};
PinButton::new("pin")
    .name("Launch checklist")
    .on_pinned_change(|pinned, _, _| println!("pinned: {pinned}"));
```

<details><summary>All options</summary>

**`PinButton`** A pin toggle. Pinning lifts and leans the pin, then drops it into place with a bounce while a
ring pulses at its tip and the head fills. Unpinning pops it up and back to the outline.

It keeps its own state unless `pinned` is given.

Takes GPUI's style methods.

- `PinButton::new(id: impl Into<ElementId>)`: An unpinned button with a word beside the pin. `id` is unique among its siblings, and its own state is kept under it.
- `.pinned(bool)`: Whether the item is pinned, when the caller keeps that.
- `.default_pinned(bool)`: Whether it starts pinned, when it keeps its own state.
- `.on_pinned_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state on each press.
- `.icon_only(bool)`: Shows its name in a tooltip instead of Pin and Pinned next to the icon.
- `.name(impl Into<SharedString>)`: What is being pinned, for the tooltip and assistive technology.
- `.sound(bool)`: Plays a snap on pin and a soft lift on unpin.
- `.labels(PinButtonLabels)`: Its words, for translation.
- `.disabled(bool)`: Dims it and takes it out of the Tab order. It can't be pressed.
- `.track_focus(&FocusHandle)`: Lets the app focus it, with a handle of the app's own.

**`PinButtonLabels`** The words of a `PinButton`.

- `pin: SharedString`: Stands beside the pin while it is out, and names the button unless it has a `name`. "Pin" by default.
- `pinned: SharedString`: Stands beside the pin while it is in. "Pinned" by default.
- `pin_name: SharedString`: Names the button when it has a `name`, which replaces `{name}`. "Pin {name}" by default.

</details>

## Poll Vote

A poll with one tap to vote, which then shows the shares.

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

<details><summary>All options</summary>

**`PollVote`** A poll you answer with one press. Your ring fills with a check, your bar leads a wave of bars
to their shares, and the percentages and the total count up. Picking another option moves every
bar at once.

It keeps its own vote unless `value` is given.

Takes GPUI's style methods.

- `PollVote::new(id: impl Into<ElementId>)`: A poll without options that nobody has answered. `id` is unique among its siblings, and the viewer's vote is kept under it.
- `.option(PollOption)`: Adds one option below those that are there.
- `.options(impl IntoIterator<Item = PollOption>)`: Adds options, shown from top to bottom. Their shares show once the viewer has voted.
- `.value(Option<impl Into<SharedString>>)`: The id of the viewer's choice, or `None` before they vote, when the caller keeps that.
- `.default_value(impl Into<SharedString>)`: The choice it starts with when it keeps its own.
- `.on_change(impl Fn(&SharedString, &mut Window, &mut App))`: Called with an option's id when the viewer votes for it or moves their vote there.
- `.aria_label(impl Into<SharedString>)`: Names the poll for assistive technology. "Poll" by default.
- `.labels(PollVoteLabels)`: Its words, for translation.
- `.sound(bool)`: Plays a crisp select on a vote.

**`PollOption`** A choice of a `PollVote`.

- `PollOption::new(id: impl Into<SharedString>, label: impl Into<SharedString>, votes: u64)`: `id` must be unique in the poll. `votes` are those before the viewer's, whose own is added.

**`PollVoteLabels`** The words of a `PollVote`. Names in braces are replaced.

- `poll: SharedString`: Names the poll for assistive technology, unless `PollVote::aria_label` does. "Poll" by default.
- `percent: SharedString`: What assistive technology reads for an option once there is a vote. "{label}, {percent}%" by default.
- `voted: SharedString`: Announced by assistive technology after a vote. "You voted for {label}" by default.
- `votes: SharedString`: The total under the options, also for a single vote. "{count} votes" by default.

</details>

## Reaction Picker

A tray of emoji reactions with a count.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/reaction-picker.still.webp" width="640" alt="Reaction Picker, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/reaction-picker.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/reaction-picker.webp) · `beui::reaction_picker` · feature `reaction-picker` · difference 0.07, at worst 0.51

```rust
use beui::{prelude::*, reaction_picker::Reaction};
Reaction::new("rocket", "Rocket", || {
    div().type_px(20., 20.).child(text("🚀"))
});
```

> Add to Cart, Resend Button and Reaction Picker leave out beUI bugs. The first resize jumps; the first cooldown is full from the start; the reaction's name is cut off; sparks play twice.

<details><summary>All options</summary>

**`ReactionPicker`** A reaction button. Pressing it grows a tray out of it with each reaction rising in turn;
hovering one lifts it and shows its name. The one that is picked arcs down onto the button,
which catches it with a burst as the count rolls. Picking it again takes it back.

It keeps its own value unless `value` is given.

```rust
use beui::{prelude::*, reaction_picker::ReactionPicker};
ReactionPicker::new("react")
    .count(24)
    .on_change(|reaction, _, _| println!("reacted with {reaction:?}"));
```

Takes GPUI's style methods.

- `ReactionPicker::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: the picked reaction is kept under it. It has five reactions and a count of 0.
- `.reaction(Reaction)`: Adds one choice. The first one takes the place of the five default ones.
- `.reactions(impl IntoIterator<Item = Reaction>)`: Adds choices in order, in place of the default like, love, haha, fire and party. Their ids must differ.
- `.value(Option<impl Into<SharedString>>)`: The id of the viewer's reaction, when the caller keeps it. `None` for no reaction.
- `.default_value(impl Into<SharedString>)`: The id of the reaction it starts with, when it keeps its own value.
- `.on_change(impl Fn(Option<&SharedString>, &mut Window, &mut App))`: Called with the id of the picked reaction, or `None` when the same one is picked again.
- `.count(u64)`: Reactions from everyone else. The viewer's own is added to it.
- `.labels(ReactionPickerLabels)`: The button's texts and the names of the default reactions in another language. English by default.
- `.sound(bool)`: Plays swishes as the tray opens and closes, and a select on a pick.
- `.handle(&ReactionPickerHandle)`: Lets code open the tray and pick, with a handle that you keep.

**`Reaction`** One choice of a `ReactionPicker`.

- `Reaction::new(id: impl Into<SharedString>, label: impl Into<SharedString>, icon: impl Fn() -> E) where E: IntoElement`: `label` shows above the reaction on hover, and `icon` draws it, 20 pixels large.
- `.color(impl Into<Hsla>)`: The colour of the icon in the tray and of the sparks as it lands.
- `.tint(border: impl Into<Hsla>, background: impl Into<Hsla>, text: impl Into<Hsla>)`: The colours of the button once this is picked.

**`ReactionPickerHandle`** Works a `ReactionPicker` from code. Keep it with your state and give it to
`ReactionPicker::handle`.

- `.toggle(window: &mut Window, cx: &mut App)`: Opens the tray, or closes it when it is open.
- `.is_open(&App) -> bool`: Whether the tray is open.
- `.pick(id: &str, window: &mut Window, cx: &mut App) -> bool`: Picks a reaction from the open tray. Returns whether there was one to pick.

**`ReactionPickerLabels`** The words of a `ReactionPicker`.

- `react: SharedString`: The button's name for assistive technology before a pick, "Add reaction" by default.
- `reacted: SharedString`: The button's name for assistive technology after a pick, "Reacted with {reaction}" by default.
- `reactions: SharedString`: The tray's name for assistive technology, "Reactions" by default.
- `like: SharedString`: Name of the default thumb up, "Like" by default. As the next four, it only counts without `ReactionPicker::reactions`.
- `love: SharedString`: Name of the default heart, "Love" by default.
- `haha: SharedString`: Name of the default laughing face, "Haha" by default.
- `fire: SharedString`: Name of the default flame, "Fire" by default.
- `party: SharedString`: Name of the default party popper, "Party" by default.

</details>

## Refresh Button

Arrows that turn while something is loaded again.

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

<details><summary>All options</summary>

**`RefreshButton`** A refresh whose arrows wind back and spin up into a breathing arc, then coast to land upright
and hand over to a check as Refresh morphs into Updated.

Takes GPUI's style methods.

- `RefreshButton::new(id: impl Into<ElementId>)`: `id` is unique among its siblings. Without `on_refresh` a press only plays the animation.
- `.on_refresh(impl Fn(&mut Window, &mut App) -> Task<Result<(), E>>) where E: Debug`: Runs the refresh. The arrows spin until the task is done, and for 1.1 seconds at least so that a quick refresh reads as one. If the task fails they come to rest and the button is ready again at once, without Updated. The task goes on if the button disappears. Return `Task::ready(Ok::<_, ()>(()))` when there is nothing to wait for.
- `.handle(&ButtonHandle)`: Lets code press the button, with a handle that you keep. See `ButtonHandle`.
- `.sound(bool)`: Plays a tap on refresh and a crisp select once updated.
- `.labels(RefreshButtonLabels)`: Its words, for translation.
- `.disabled(bool)`: Dims it and takes it out of the Tab order. It can't be pressed.
- `.track_focus(&FocusHandle)`: Lets the app focus it, with a handle of the app's own.

**`ButtonHandle`** Presses a button from code, as a click would. Keep it with your state and give it to the
button's `handle`.

- `.press(window: &mut Window, cx: &mut App)`: Does nothing while the button is busy, disabled or not there.

**`RefreshButtonLabels`** The words of a `RefreshButton`.

- `refresh: SharedString`: The text before a press, "Refresh" by default. Also the button's name for assistive technology.
- `refreshing: SharedString`: The text while the refresh runs, "Refreshing" by default.
- `updated: SharedString`: The text for 1.6 seconds after a refresh that worked, "Updated" by default.

</details>

## Resend Button

Sends a code again, once its countdown is over.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/resend-button.still.webp" width="640" alt="Resend Button, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/resend-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/resend-button.webp) · `beui::resend_button` · feature `resend-button` · difference 1.89, at worst 2.39

```rust
use beui::{prelude::*, resend_button::ResendButton};
ResendButton::new("resend")
    .seconds(60)
    .on_resend(|_, cx| cx.background_spawn(async { std::fs::write("code.txt", "4096") }));
```

> Add to Cart, Resend Button and Reaction Picker leave out beUI bugs. The first resize jumps; the first cooldown is full from the start; the reaction's name is cut off; sparks play twice.

<details><summary>All options</summary>

**`ResendButton`** A resend code button that is its own timer. During the cooldown a tint charges across the pill
while the seconds roll down. Fully charged it turns solid, its arrow spins a full turn and the
label morphs. Pressing shows a spinner while the code sends, pops a check, then charges again.

Takes GPUI's style methods.

- `ResendButton::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: the cooldown is kept under it. It starts in a cooldown of 30 seconds.
- `.seconds(u32)`: How long the cooldown takes. 30 seconds by default. A change counts from the next one.
- `.on_resend(impl Fn(&mut Window, &mut App) -> Task<Result<(), E>>) where E: Debug`: Sends the code again. Sending shows until the task is done; if it fails the button is ready again. The task goes on if the button disappears. `Task::ready(Ok::<_, ()>(()))` shows Code sent at once.
- `.start_on_mount(bool)`: Whether it starts in the cooldown, as right after the first code was sent. On by default.
- `.on_available(impl Fn(&mut Window, &mut App))`: Called once the cooldown ends and the button can be pressed again.
- `.labels(ResendButtonLabels)`: The button's texts in another language. English by default.
- `.sound(bool)`: Plays a send on press and a ping once it can resend.
- `.disabled(bool)`: Dims it and takes no presses and no focus from Tab. A cooldown runs on.
- `.track_focus(&FocusHandle)`: Uses this handle instead of one of its own, to focus the button from code.
- `.handle(&ButtonHandle)`: Lets code press the button, with a handle that you keep. See `ButtonHandle`.

**`ButtonHandle`** Presses a button from code, as a click would. Keep it with your state and give it to the
button's `handle`.

- `.press(window: &mut Window, cx: &mut App)`: Does nothing while the button is busy, disabled or not there.

**`ResendButtonLabels`** The words of a `ResendButton`.

- `resend: SharedString`: The text when it can be pressed, "Resend code" by default. Also its name for assistive technology.
- `cooldown: SharedString`: The text during the cooldown, "Resend in {time}" by default. `{time}` is what is left, such as 0:30.
- `sending: SharedString`: The text while the code is sent, "Sending" by default.
- `sent: SharedString`: The text for 1.2 seconds after the code was sent, "Code sent" by default. It is also announced.
- `wait: SharedString`: What assistive technology reads during the cooldown, "Available in {time}" by default.
- `available: SharedString`: Announced when the cooldown ends, "You can resend the code now" by default.

</details>

## Send Button

A paper plane that takes off, and shows sending and sent.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/send-button.still.webp" width="640" alt="Send Button, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/send-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/send-button.webp) · `beui::send_button` · feature `send-button` · difference 0.09, at worst 0.75

```rust
use beui::{prelude::*, send_button::SendButton};
SendButton::new("send")
    .on_send(|_, cx| cx.background_spawn(async { std::fs::write("outbox.txt", "Hello") }));
```

<details><summary>All options</summary>

**`SendButton`** A send you can watch go: the paper plane winds up and takes off with a contrail, dots bounce
while it sends, a check pops in for Sent, and the plane flies back in.

Takes GPUI's style methods.

- `SendButton::new(id: impl Into<ElementId>)`: `id` is unique among its siblings. Without `on_send` a press only plays the animation.
- `.on_send(impl Fn(&mut Window, &mut App) -> Task<Result<(), E>>) where E: Debug`: Runs the send. Sending shows until the task is done, and for a second at least so that the flight reads. If the task fails the button is ready again at once, without Sent. The task goes on if the button disappears. Return `Task::ready(Ok::<_, ()>(()))` when there is nothing to wait for.
- `.handle(&ButtonHandle)`: Lets code press the button, with a handle that you keep. See `ButtonHandle`.
- `.sound(bool)`: Plays a swish as the plane leaves and a chime once sent.
- `.labels(SendButtonLabels)`: Its words, for translation.
- `.disabled(bool)`: Dims it and takes it out of the Tab order. It can't be pressed.
- `.track_focus(&FocusHandle)`: Lets the app focus it, with a handle of the app's own.

**`ButtonHandle`** Presses a button from code, as a click would. Keep it with your state and give it to the
button's `handle`.

- `.press(window: &mut Window, cx: &mut App)`: Does nothing while the button is busy, disabled or not there.

**`SendButtonLabels`** The words of a `SendButton`.

- `send: SharedString`: The text before a press, "Send" by default. Also the button's name for assistive technology.
- `sending: SharedString`: The text while the task runs, "Sending" by default.
- `sent: SharedString`: The text for 1.8 seconds after the task worked, "Sent" by default.

</details>

## Share Button

Opens a fan of actions on an arc.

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

<details><summary>All options</summary>

**`ShareButton`** A round button that fans its actions out on an arc and names the one you are on. The one you
choose turns into a check, and the fan folds back in. Escape or a press outside closes it.

It shares nothing by itself: `on_action` says what each action does.

Takes GPUI's style methods.

- `ShareButton::new(id: impl Into<ElementId>)`: `id` is unique among its siblings. It has the actions "copy", "email" and "message", which only show a check without an `on_action`.
- `.action(ShareAction)`: Adds one action. The first one takes the place of the default ones.
- `.actions(impl IntoIterator<Item = ShareAction>)`: Adds actions, in place of the default ones, whose ids are "copy", "email" and "message".
- `.on_action(impl Fn(&SharedString, &mut Window, &mut App) -> Task<Result<(), E>>) where E: Debug`: Does what the action with the given id stands for. The check shows when the task is done, and if it fails the fan stays open. The task goes on if the button disappears. Return `Task::ready(Ok::<_, ()>(()))` when there is nothing to wait for.
- `.labels(ShareButtonLabels)`: The button's texts and the names of the default actions in another language. English by default.
- `.sound(bool)`: Plays swishes as the fan opens and closes, and a chime when an action is done.
- `.handle(&ShareButtonHandle)`: Lets code open the fan and choose, with a handle that you keep.

**`ShareAction`** One of a `ShareButton`'s actions.

- `ShareAction::new(id: impl Into<SharedString>, label: impl Into<SharedString>, icon: impl IntoElement)`: `id` must be unique in the button and is what `ShareButton::on_action` is given. `label` is shown beside the icon while the action has the pointer or the focus.
- `.done_label(impl Into<SharedString>)`: Replaces the label once the action is done, such as "Copied".

**`ShareButtonHandle`** Works a `ShareButton` from code. Keep it with your state and give it to
`ShareButton::handle`. It does nothing while the button isn't there.

- `.is_open() -> bool`: Whether the fan is open. `false` while the button isn't there.
- `.toggle(window: &mut Window, cx: &mut App)`: Opens the fan, or closes it.
- `.choose(action: impl Into<SharedString>, window: &mut Window, cx: &mut App)`: Runs `ShareButton::on_action` with this id, as pressing the action does. It also does so while the fan is closed, and for an id that no action has.

**`ShareButtonLabels`** The words of a `ShareButton`. The last four belong to its default actions.

- `share: SharedString`: Name of the button for screen readers while the fan is closed, "Share" by default.
- `close: SharedString`: Name of the button for screen readers while the fan is open, "Close" by default.
- `copy: SharedString`: Beside the default action "copy", "Copy link" by default.
- `copied: SharedString`: Beside the default action "copy" once it is done, "Copied" by default.
- `email: SharedString`: Beside the default action "email", "Email" by default.
- `message: SharedString`: Beside the default action "message", "Message" by default.

</details>

## Star Rating

A rating in stars.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/star-rating.still.webp" width="640" alt="Star Rating, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/star-rating.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/star-rating.webp) · `beui::star_rating` · feature `star-rating` · difference 0.09, at worst 0.58

```rust
use beui::{prelude::*, star_rating::StarRating};
StarRating::new("rating")
    .default_value(3)
    .on_change(|stars, _, _| println!("{stars} stars"));
```

<details><summary>All options</summary>

**`StarRating`** A row of stars to rate something with. A new rating travels along it: each star it lights hops
and fills in turn, and the chosen one lands last with a pop and sparks. Lowering it drains the
stars from the right. Arrow keys, Home and End change the rating.

It keeps its own rating unless `value` is given.

Takes GPUI's style methods.

- `StarRating::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: the rating is kept under it. It starts with five empty stars.
- `.value(usize)`: The stars that are lit, 0 for none, when the caller keeps that. Every change of it plays.
- `.default_value(usize)`: The rating it starts with when it keeps its own.
- `.on_change(impl Fn(usize, &mut Window, &mut App))`: Called with the new rating, from 1, when a different star is picked. The user can't go back to none.
- `.max(usize)`: How many stars there are, 5 by default.
- `.read_only(bool)`: Shows the rating without taking input. Tab still reaches it.
- `.disabled(bool)`: Dims the stars and stops input.
- `.size(impl Into<Pixels>)`: The size of a star in pixels, 20 by default.
- `.aria_label(impl Into<SharedString>)`: Says what is rated, for assistive technology. "Rating" by default.
- `.labels(StarRatingLabels)`: Its words, for translation.
- `.sound(bool)`: Plays a select whose pitch rises with the rating.

**`StarRatingLabels`** What the parts of a `StarRating` are called for assistive technology.

- `rating: SharedString`: Name of the row, "Rating" by default. `StarRating::aria_label` replaces it.
- `star: SharedString`: Name of a star, "{value} of {max} stars" by default.

</details>

## Status Icon

One icon for syncing, done, warning and failed.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/status-icon.still.webp" width="640" alt="Status Icon, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/status-icon.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/status-icon.webp) · `beui::status_icon` · feature `status-icon` · difference 0.27, at worst 0.41

```rust
use beui::{
    prelude::*,
    status_icon::{Status, StatusIcon},
};
StatusIcon::new("sync", Status::Syncing).size(24.);
```

<details><summary>All options</summary>

**`StatusIcon`** An icon that morphs from one `Status` to the next. While syncing an arc turns and breathes.
When the work settles the arc sweeps on from where it is to close the ring, which fills with
the result's color as a check, exclamation mark or cross draws in.

Takes GPUI's style methods.

- `StatusIcon::new(id: impl Into<ElementId>, status: Status)`: `id` is unique among its siblings, and stays the same when the status changes: that is what the icon morphs by. It shows at once in its first status.
- `.size(impl Into<Pixels>)`: Width and height in pixels, 20 by default.
- `.decorative(bool)`: Hides the icon from assistive technology, for when text next to it says the same.
- `.aria_label(impl Into<SharedString>)`: Replaces `Status::label`, such as with a translation.

**`Status`** The state of some work, for a `StatusIcon`.

- `Idle` (default): A faint ring.
- `Syncing`: A turning arc.
- `Success`: A check on green.
- `Warning`: An exclamation mark on amber.
- `Error`: A cross on red.
- `.label() -> &str`: What assistive technology is told unless `StatusIcon::aria_label` says otherwise.

</details>

## Task Check

A task that can be ticked off, with a line drawn through it.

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

<details><summary>All options</summary>

**`TaskCheck`** A to-do row. Checking it fills the round box, then strikes a pen stroke through the text.

It keeps its own state, starting from `default_checked`. Pass
`checked` to keep the state yourself.

Takes GPUI's style methods and children.

- `TaskCheck::new(id: impl Into<ElementId>)`: A task that isn't done, with only its round box. `id` is unique among its siblings, as its state is kept under it.
- `.checked(bool)`: Whether the task is done, for controlled use: it then only changes when you pass another value.
- `.default_checked(bool)`: Whether the task starts done when it keeps its own state.
- `.on_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when it is toggled, controlled or not.
- `.label(impl Into<SharedString>)`: The task, cut to one line. It also names the checkbox for assistive technology.
- `.aria_label(impl Into<SharedString>)`: Names a row that has no `label`. "Task" by default.
- `.disabled(bool)`: Fades the row, and takes no presses and no focus from Tab.
- `.sound(bool)`: Plays a check on done and a light tap on undo.
- `.track_focus(&FocusHandle)`: Uses your focus handle, to focus the row from code.

</details>

## Text Morph

Text whose letters move when it changes.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/text-morph.still.webp" width="640" alt="Text Morph, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/text-morph.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/text-morph.webp) · `beui::text_morph` · feature `text-morph` · difference 0.03, at worst 2.54

```rust
use beui::{prelude::*, text_morph::TextMorph};
let saved = true;
TextMorph::new("label", if saved { "Saved" } else { "Save" });
```

> Text Morph measures its letters without the scale of what is around it. Its comment says so, but beUI includes it, so letters slide in from the wrong place while a button is pressed.

<details><summary>All options</summary>

**`TextMorph`** Text that morphs when it changes, also in the middle of the last change. Letters both strings
share glide to their new places, new ones spring up one by one and old ones drop away. The
box springs to the new width, except the first time, when it jumps.

Takes GPUI's style methods.

- `TextMorph::new(id: impl Into<ElementId>, text: impl Into<SharedString>)`: The first `text` is there at once, and any other one after it morphs out of the last. `id` is unique among its siblings and has to stay the same for that.
- `.tracking(f32)`: Space between letters in em, 0 by default: CSS `letter-spacing`.
- `.centered(bool)`: Keeps the text in the middle of its box while the box is still shrinking to fit it. Browsers do that in a `<button>`.
- `.tabular()`: Gives all digits the same width: Tailwind's `tabular-nums`.

</details>

## Upvote Button

An arrow with a count of votes.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/upvote-button.still.webp" width="640" alt="Upvote Button, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/upvote-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/micro-interactions/upvote-button.webp) · `beui::upvote_button` · feature `upvote-button` · difference 0.09, at worst 0.24

```rust
use beui::{prelude::*, upvote_button::UpvoteButton};
UpvoteButton::new("upvote", 482).on_voted_change(|voted, _, _| println!("voted: {voted}"));
```

<details><summary>All options</summary>

**`UpvoteButton`** A vote that rises through the button: colour fills it from the bottom, the arrow shoots out the
top, a +1 floats away and the count rolls up. Taking the vote back runs it all downward.

It keeps its own state unless `voted` is given.

Takes GPUI's style methods.

- `UpvoteButton::new(id: impl Into<ElementId>, count: u64)`: `count` is the votes from everyone else. The viewer's own is added to it.
- `.voted(bool)`: Whether the viewer has voted, when the caller keeps that.
- `.default_voted(bool)`: Whether the viewer starts voted, when it keeps its own state.
- `.on_voted_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when the viewer votes or takes it back.
- `.orientation(UpvoteButtonOrientation)`: How the arrow and the count are placed, `UpvoteButtonOrientation::Vertical` by default.
- `.sound(bool)`: Plays a rising snap on a vote and a falling one when it is taken back.
- `.disabled(bool)`: Fades the button, and takes no votes and no focus from Tab.
- `.aria_label(impl Into<SharedString>)`: Its name for assistive technology, "Upvote" by default.
- `.track_focus(&FocusHandle)`: Uses your focus handle, to focus the button from code.

**`UpvoteButtonOrientation`** How the arrow and the count of an `UpvoteButton` are placed.

- `Vertical` (default): The arrow above the count.
- `Horizontal`: Side by side.

</details>
