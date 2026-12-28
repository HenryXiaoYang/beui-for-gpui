<!-- Written by parity/pages.mjs -->
# Motion

**Motion** · [Micro interactions](micro-interactions.md) · [Blocks](blocks.md) · [Agents and chat](agents.md) · [Charts](charts.md) · [Casino](casino.md) · [Sounds](sounds.md) · [All components by purpose](README.md)

This library is on the left, beUI in Chrome on the right. Click a picture to play it. The numbers are
[explained here](../../README.md#how-close-it-is).

"All options" has everything public in the component's module. Methods return the component unless
something else is written. The [guide](../GUIDE.md) says how to use a value or a handler from your view.

## Action Swap

A button, a text or an icon that changes its content with a blur, for states such as Copy and Copied.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/action-swap.still.webp" width="640" alt="Action Swap, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/action-swap.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/action-swap.webp) · `beui::action_swap` · feature `action-swap` · difference 0.21, at worst 0.40

```rust
use beui::{action_swap::ActionSwapText, prelude::*};
let copied = true;
let label = if copied { "Copied" } else { "Copy" };
ActionSwapText::new("label", label, label).roll();
```

<details><summary>All options</summary>

**`ActionSwapButton`** A button that steps through its items as it is pressed, swapping label and icon while its
width glides to fit.

```rust
use beui::{
    action_swap::{ActionSwapButton, ActionSwapItem},
    prelude::*,
};
ActionSwapButton::new("copy")
    .item(ActionSwapItem::new("copy", "Copy link").icon(lucide::COPY))
    .item(ActionSwapItem::new("copied", "Copied").icon(lucide::CHECK))
    .on_change(|value, _, _| println!("now {value}"));
```

Takes GPUI's style methods.

- `ActionSwapButton::new(id: impl Into<ElementId>)`: `id` must be unique among its siblings. Nothing shows until it has an `item`.
- `.item(ActionSwapItem)`: Adds a state after those it has. A press goes from one to the next.
- `.items(impl IntoIterator<Item = ActionSwapItem>)`: Adds states in the order in which presses go through them.
- `.value(impl Into<SharedString>)`: The id of the shown item. The caller changes it, usually from `on_change`.
- `.default_value(impl Into<SharedString>)`: The item to start with when the button keeps its own value. The first by default.
- `.variant(ActionSwapButtonVariant)`: Its colors and border, `ActionSwapButtonVariant::Secondary` by default.
- `.size(ActionSwapButtonSize)`: Its height, `ActionSwapButtonSize::Md` by default.
- `.animation(SwapAnimation)`: How the old label and icon leave and the new ones arrive, `SwapAnimation::Blur` by default.
- `.roll()`: Rolls the old label and icon up and out while the new ones follow from below.
- `.cascade()`: Rolls the label one letter at a time, and the icon as a whole.
- `.icon_only(bool)`: Hides the label, which still names the button. On by default for `ActionSwapButtonSize::Icon`.
- `.cycle(bool)`: Whether a press moves on to the next item, from the last to the first. On by default.
- `.disabled(bool)`: Fades it, and takes no presses and no focus from Tab.
- `.track_focus(&FocusHandle)`: Uses this handle instead of one of its own, to focus the button from code.
- `.on_change(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the next item's id when a press moves on to it.
- `.on_click(impl Fn(&ClickEvent, &mut Window, &mut App))`: Called for every press, before `on_change`.

**`ActionSwapText`** Text or other inline content that plays a swap whenever `value` changes, also halfway through
the last one. The new content sets the width at once.

Takes GPUI's style methods.

- `ActionSwapText::new(id: impl Into<ElementId>, value: impl Into<SharedString>, content: impl Into<SwapContent>)`: `value` names what is shown. Content that changes under the same value changes in place.
- `.animation(SwapAnimation)`: How old content leaves and new content arrives, `SwapAnimation::Blur` by default.
- `.roll()`: Rolls the old content up and out while the new follows from below, instead of the blur.
- `.cascade()`: Rolls a string one letter at a time. Any other content rolls as a whole.
- `.tracking(f32)`: CSS `letter-spacing` in em, for string content.
- `.tabular()`: Tailwind's `tabular-nums`, for string content.

**`ActionSwapIcon`** An icon that plays a swap whenever `value` changes. Give it a size, or it takes its content's.

```rust
use beui::{action_swap::ActionSwapIcon, prelude::*};
let copied = true;
let (value, icon) = if copied {
    ("check", lucide::CHECK)
} else {
    ("copy", lucide::COPY)
};
ActionSwapIcon::new("icon", value, icon).size_4();
```

Takes GPUI's style methods.

- `ActionSwapIcon::new(id: impl Into<ElementId>, value: impl Into<SharedString>, content: impl Into<SwapContent>)`: `value` names what is shown. Content that changes under the same value changes in place.
- `.animation(SwapAnimation)`: How the old icon leaves and the new one arrives, `SwapAnimation::Blur` by default. An icon is one piece, so a cascade plays as a roll.
- `.roll()`: Rolls the old icon up and out while the new one follows from below, instead of the blur.
- `.cascade()`: The same as `roll`, because an icon has no letters to go one by one.

**`ActionSwapItem`** One state of an `ActionSwapButton`.

- `ActionSwapItem::new(id: impl Into<SharedString>, label: impl Into<SwapContent>)`: `id` is the button's value while this item is shown.
- `.icon(impl Into<SwapContent>)`: Shown before the label, 16 pixels in size.
- `.aria_label(impl Into<SharedString>)`: Names the button for assistive technology while this item is shown. A string label does so by default.

**`SwapContent`** What a swap shows. It is kept, so that it can still be drawn while it leaves.

Strings and icons convert into it; use `SwapContent::new` for the rest.

Made from `SharedString`, `String`, `&str`, `Icon` with `.into()`.

- `SwapContent::new(draw: impl Fn(&mut Window, &mut App) -> E) where E: IntoElement`: Content built anew for every frame.

**`ActionSwapButtonSize`** Height, padding and text size of an `ActionSwapButton`.

- `Sm`: 32px high.
- `Md` (default): 40px high.
- `Lg`: 48px high.
- `Icon`: A round button that shows only the icon.

**`ActionSwapButtonVariant`** Visual style of an `ActionSwapButton`.

- `Primary`: Filled with the primary color.
- `Secondary` (default): A bordered card.
- `Outline`: A border around nothing, tinted while it is hovered.
- `Ghost`: Only its icon and label, in a muted color until it is hovered.

**`SwapAnimation`** How old content leaves and new content arrives.

- `Blur` (default): Shrinks and blurs away as the new content grows into focus.
- `Roll`: Rolls up and out while the new content follows from below.
- `Cascade`: Rolls a label one letter at a time. Anything but a plain string rolls as a whole.

</details>

## Adaptive Stepper

A number with minus and plus.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/adaptive-stepper.still.webp" width="640" alt="Adaptive Stepper, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/adaptive-stepper.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/adaptive-stepper.webp) · `beui::adaptive_stepper` · feature `adaptive-stepper` · difference 0.26, at worst 0.27

```rust
use beui::{adaptive_stepper::AdaptiveStepper, prelude::*};
AdaptiveStepper::new("guests")
    .aria_label("Guests")
    .default_value(2.)
    .max(3.)
    .on_change(|guests, _, _| println!("{guests} guests"));
```

<details><summary>All options</summary>

**`AdaptiveStepper`** A number between a minus and a plus button. At either end of its range the button that has
nothing left to do flows into the number, and the whole keeps its size.

It keeps its own value, starting from `default_value`. Pass
`value` to keep the value yourself.

Takes GPUI's style methods.

- `AdaptiveStepper::new(id: impl Into<ElementId>)`: Goes from 0 to 10 in steps of 1, starting at 0. `id` must be unique among its siblings.
- `.value(f64)`: The value, for controlled use: it then only changes when you pass another one.
- `.default_value(f64)`: The value it starts from when it keeps its own. 0 by default.
- `.on_change(impl Fn(f64, &mut Window, &mut App))`: Called with the new value when a button steps it.
- `.min(f64)`: The lowest value. 0 by default.
- `.max(f64)`: The highest value. 10 by default.
- `.step(f64)`: How much a press adds or removes. A value between two steps goes to the next one. 1 by default.
- `.disabled(bool)`: Dims both buttons and stops them from taking input.
- `.format(impl Fn(f64) -> S) where S: Into<SharedString>`: Writes the value another way. It still rolls when it changes.
- `.render_value(impl Fn(f64, &mut Window, &mut App) -> E) where E: IntoElement`: Shows an element for the value, such as an icon beside it. It fades when the value changes instead of rolling.
- `.format_value_text(impl Fn(f64) -> S) where S: Into<SharedString>`: What assistive technology reads for the value, such as "3 guests".
- `.decrease_icon(impl IntoElement)`: Replaces the minus sign.
- `.increase_icon(impl IntoElement)`: Replaces the plus sign.
- `.aria_label(impl Into<SharedString>)`: Names the stepper for assistive technology. "Quantity" by default.
- `.labels(AdaptiveStepperLabels)`: Replaces the other strings for assistive technology, which are in English.

**`AdaptiveStepperLabels`** Every string of an `AdaptiveStepper` that only assistive technology reads.

- `summary: SharedString`: Describes the whole control, "{label}. Current value: {value}" by default. `{label}` is its `aria_label`.
- `decrease: SharedString`: Name of the minus button for screen readers, "Decrease value" by default.
- `increase: SharedString`: Name of the plus button for screen readers, "Increase value" by default.

</details>

## Animated Alert

A message in the page, with an icon, an action and a close button.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/alert.still.webp" width="640" alt="Animated Alert, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/alert.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/alert.webp) · `beui::alert` · feature `alert` · difference 0.10, at worst 1.93

```rust
use beui::{
    alert::{Alert, AlertVariant},
    prelude::*,
};
Alert::new("saved")
    .variant(AlertVariant::Success)
    .show_icon(true)
    .title("All set")
    .description("Your changes have been saved.")
    .action_with(|alert, _, _| {
        let alert = alert.clone();
        let undo = div().id("undo").child(text("Undo"));
        undo.on_click(move |_, window, cx| alert.dismiss(window, cx))
    })
    .close_button(true);
```

> Alert's icon fades out in place. In beUI it jumps 16px to the right and down.

<details><summary>All options</summary>

**`Alert`** A message in the page that fades in and out, and glides to its new height and color when it
changes.

Takes GPUI's style methods and children.

- `Alert::new(id: impl Into<ElementId>)`: Shows an empty box until it has a `title` or other content. `id` must be unique among its siblings.
- `.variant(AlertVariant)`: Its colors, its icon and how urgent it is, `AlertVariant::Default` by default.
- `.open(bool)`: Controls whether it shows. Without it the component keeps track itself.
- `.default_open(bool)`: Whether it shows at first, when uncontrolled. `true` unless told otherwise.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when it is dismissed or shown.
- `.return_focus(&FocusHandle)`: Takes the focus when the alert closes with the focus in it.
- `.urgent(bool)`: Whether a screen reader is interrupted to read it. By default only for `Warning` and `Destructive`.
- `.show_icon(bool)`: Starts with the variant's icon.
- `.icon(Icon)`: Starts with this icon, in the variant's color.
- `.title(impl Into<SharedString>)`: Heading at the top, in the color of the variant.
- `.description(impl Into<SharedString>)`: Muted text under the title.
- `.action(impl IntoElement)`: Adds a button or link to the row at the bottom.
- `.actions(impl IntoIterator<Item = impl IntoElement>)`: Adds buttons or links to the row at the bottom.
- `.action_with(impl FnOnce(&AlertState, &mut Window, &mut App) -> E) where E: IntoElement`: Like `action`, for one that needs to know the alert's state or dismiss it.
- `.close_button(bool)`: Ends with a button that dismisses it.
- `.close_label(impl Into<SharedString>)`: Names the close button for assistive technology. "Dismiss alert" by default.

**`AlertState`** What a custom part of an `Alert` needs to know and do.

- `open: bool`: Whether the alert is open. `false` while it fades out.
- `variant: AlertVariant`: The variant of the alert, for a part that goes with its color.
- `.set_open(open: bool, window: &mut Window, cx: &mut App)`: Opens or closes the alert, and calls `on_open_change` if that is a change. A controlled alert waits for the app to pass another `open`.
- `.dismiss(window: &mut Window, cx: &mut App)`: Closes the alert, as its close button does.

**`AlertVariant`** The tone of an alert's color and icon.

- `Default` (default): The colors of the page, with an info icon.
- `Info`: Tinted in the primary color, with an info icon.
- `Success`: Green, with a check mark.
- `Warning`: Amber, with a triangle. It interrupts screen readers.
- `Destructive`: Tinted in the destructive color, with an exclamation mark. It interrupts screen readers.

</details>

## Animated Avatar Group

An avatar, or several that overlap and spread on hover.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/avatar-group.still.webp" width="640" alt="Animated Avatar Group, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/avatar-group.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/avatar-group.webp) · `beui::avatar_group` · feature `avatar-group` · difference 0.20, at worst 5.04

```rust
use beui::{
    avatar_group::{Avatar, AvatarSize},
    prelude::*,
};
Avatar::new("maya", "Maya Chen").size(AvatarSize::Lg);
```

<details><summary>All options</summary>

**`AvatarGroup`** Overlapping avatars that part around the one under the pointer, which rises and shows its name.
Those that don't fit are behind a count, which brings them all out when it is pressed.

```rust
use beui::{
    avatar_group::{AvatarGroup, AvatarGroupMember},
    prelude::*,
};
let members = ["Maya Chen", "Leo Hart"].map(|name| AvatarGroupMember::new(name, name));
AvatarGroup::new("members", members)
    .max(4)
    .aria_label("Project members");
```

Takes GPUI's style methods.

- `AvatarGroup::new(id: impl Into<ElementId>, members: impl IntoIterator<Item = AvatarGroupMember>)`: The ids of `members` must differ.
- `.max(usize)`: How many show before the rest becomes a count. 4 by default, and at least 1.
- `.size(AvatarSize)`: The diameter of the avatars and the count, `AvatarSize::Md` by default.
- `.expanded(bool)`: Makes it controlled: all members show exactly while this is `true`.
- `.default_expanded(bool)`: Whether all members show at first.
- `.on_expanded_change(impl Fn(bool, &mut Window, &mut App))`: Called when the count is pressed, with whether all members show then.
- `.aria_label(impl Into<SharedString>)`: Names the group, such as "Project members".
- `.labels(AvatarGroupLabels)`: Replaces all texts.

**`Avatar`** A round picture of someone, or their initials without one or if it can't be loaded.

Takes GPUI's style methods.

- `Avatar::new(id: impl Into<ElementId>, name: impl Into<SharedString>)`: `name` is read out, and shows as initials.
- `.src(impl Into<ImageSource>)`: The picture, cut to a circle. Initials show without one, or if it can't be loaded.
- `.size(AvatarSize)`: Its diameter, `AvatarSize::Md` by default.

**`AvatarGroupMember`** Someone in an `AvatarGroup`.

- `AvatarGroupMember::new(id: impl Into<SharedString>, name: impl Into<SharedString>)`: `id` tells them from the others. The name shows in the tooltip, and as initials.
- `.src(impl Into<ImageSource>)`: Their picture. Initials show without one, or if it can't be loaded.

**`AvatarSize`** How large an avatar is.

- `Sm`: 28px.
- `Md` (default): 36px.
- `Lg`: 44px.

**`AvatarGroupLabels`** What an `AvatarGroup` says, for translation.

- `label: SharedString`: Name of the group for screen readers when it has no `aria_label`, "Members" by default.
- `show_fewer: SharedString`: Name of the count for screen readers while all show, "Show fewer members" by default.
- `show_more: SharedString`: Name of the count for screen readers while some are hidden, "Show {count} more members" by default.

</details>

## Animated Badge

A small label for a state, with an icon or a pulse.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/animated-badge.still.webp" width="640" alt="Animated Badge, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/animated-badge.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/animated-badge.webp) · `beui::animated_badge` · feature `animated-badge` · difference 0.18, at worst 0.35

```rust
use beui::{
    animated_badge::{AnimatedBadge, AnimatedBadgeStatus},
    prelude::*,
};
AnimatedBadge::new("sync")
    .status(AnimatedBadgeStatus::Success)
    .label("Synced");
```

<details><summary>All options</summary>

**`AnimatedBadge`** A status pill whose icon and label roll over when they change, while the pill stretches to fit.

Takes GPUI's style methods.

- `AnimatedBadge::new(id: impl Into<ElementId>)`: Shows only a neutral icon until it has a `label`. `id` must be unique among its siblings.
- `.status(AnimatedBadgeStatus)`: What it reports, `AnimatedBadgeStatus::Neutral` by default. A new one swaps the icon and the colors.
- `.size(AnimatedBadgeSize)`: Its height, `AnimatedBadgeSize::Md` by default.
- `.label(impl Into<SharedString>)`: The text. Without any the badge is only its icon.
- `.icon(Icon)`: An icon in place of the status's own. It doesn't spin while loading.
- `.show_icon(bool)`: Whether there is an icon before the label. On by default.
- `.pulse(bool)`: Whether the background breathes. By default it does while loading.
- `.content_key(impl Into<SharedString>)`: Rolls the label when this changes, instead of when the text does.

**`AnimatedBadgeStatus`** What a badge reports. Sets its colors and its icon.

- `Neutral` (default): Gray, with a circle.
- `Info`: In the primary color, with an info icon.
- `Success`: Green, with a check mark.
- `Warning`: Amber, with a triangle.
- `Danger`: In the destructive color, with a cross.
- `Loading`: Spins its icon and pulses.

**`AnimatedBadgeSize`** Height, padding and text size of an `AnimatedBadge`.

- `Sm`: 24px high.
- `Md` (default): 32px high.

</details>

## Animated Breadcrumb

The path to the current page, with a menu for what doesn't fit.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/breadcrumb.still.webp" width="640" alt="Animated Breadcrumb, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/breadcrumb.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/breadcrumb.webp) · `beui::breadcrumb` · feature `breadcrumb` · difference 0.05, at worst 0.16

```rust
use beui::{
    breadcrumb::{Breadcrumb, BreadcrumbItem},
    prelude::*,
};
fn go(_: &str) {}
Breadcrumb::new("path")
    .item(BreadcrumbItem::link("home", "Home", |_, _| go("home")).icon(lucide::HOUSE))
    .item(BreadcrumbItem::link("docs", "Docs", |_, _| go("docs")))
    .item(BreadcrumbItem::page("intro", "Introduction"));
```

<details><summary>All options</summary>

**`Breadcrumb`** The path to a page, whose steps move softly as it changes. Steps in the middle of a long one
are behind a button, which shows them while the pointer is over it.

It stays in place while pages change: keep its id, and give a step the same key wherever it
appears.

Takes GPUI's style methods.

- `Breadcrumb::new(id: impl Into<ElementId>)`: Starts without steps. Keep the same `id` from page to page, or the steps jump instead of moving. It must be unique among its siblings.
- `.item(BreadcrumbItem)`: Adds one step at the end of the path. The first one added is the outermost and is never left out.
- `.items(impl IntoIterator<Item = BreadcrumbItem>)`: Adds steps at the end of the path, after those that are already there, from the outermost to the page itself.
- `.max_items(usize)`: How many places there are before steps go behind a button, which takes one itself. 4 by default and at least 3; `usize::MAX` shows them all.
- `.separator(impl Fn() -> E) where E: IntoElement`: What is between the steps, instead of a chevron. It is drawn in a faint text color.
- `.labels(BreadcrumbLabels)`: Replaces what screen readers hear for the path and for the button that shows hidden steps. Nothing visible changes.

**`BreadcrumbItem`** A step of a `Breadcrumb`.

- `BreadcrumbItem::link(key: impl Into<SharedString>, label: impl Into<SharedString>, on_click: impl Fn(&mut Window, &mut App))`: A step to go back to. `key` tells it from the others, and which one it is when the path changes.
- `BreadcrumbItem::page(key: impl Into<SharedString>, label: impl Into<SharedString>)`: The page one is on.
- `.icon(Icon)`: Goes before the label.
- `.track_focus(&FocusHandle)`: Uses your focus handle. A page can only take the focus from code: give it to the new page when a link has been followed, or it is lost with the link.

**`BreadcrumbLabels`** What a `Breadcrumb` says for assistive technology.

- `label: SharedString`: Names the whole path. "Breadcrumb" by default.
- `show_hidden: SharedString`: Names the button that shows the steps left out. "Show hidden paths" by default.

</details>

## Animated Collapsible

One part that opens and closes.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/collapsible.still.webp" width="640" alt="Animated Collapsible, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/collapsible.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/collapsible.webp) · `beui::collapsible` · feature `collapsible` · difference 0.01, at worst 0.59

```rust
use beui::{collapsible::*, prelude::*};
Collapsible::new("details")
    .trigger(
        CollapsibleTrigger::new()
            .label("More details")
            .indicator(true),
    )
    .content(
        CollapsibleContent::new()
            .px_3()
            .child(text("Hidden until you need it.")),
    );
```

<details><summary>All options</summary>

**`Collapsible`** A trigger and the content it shows, whose height follows with a spring.

Takes GPUI's style methods.

- `Collapsible::new(id: impl Into<ElementId>)`: Closed, without a trigger or content. Whether it is open is kept under `id`, so it must be unique among its siblings.
- `.open(bool)`: Controls whether the content shows. Without it the component keeps track itself.
- `.default_open(bool)`: Whether the content shows at first, when uncontrolled.
- `.disabled(bool)`: Ignores toggles, so the content stays as it is.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when the trigger asks for a change.
- `.trigger(CollapsibleTrigger)`: The row that is always visible and toggles the content. It takes the place of a `custom_trigger`, and the other way round.
- `.custom_trigger(impl FnOnce(&CollapsibleState, &mut Window, &mut App) -> E) where E: IntoElement`: Uses another element as the trigger, such as a `Button`. It has to call `CollapsibleState::toggle` when clicked.
- `.content(CollapsibleContent)`: What the trigger shows and hides. For a button in it that closes it, keep the state yourself with `open`.

**`CollapsibleState`** What a custom trigger needs to know and do.

- `open: bool`: Whether the content shows, as of this frame.
- `disabled: bool`: Whether the whole `Collapsible` is disabled. `toggle` does nothing then, but dimming a custom trigger is up to you.
- `focus: FocusHandle`: Track it on the trigger, which takes the focus over from content that closes.
- `.set_open(open: bool, window: &mut Window, cx: &mut App)`: Opens or closes the content and calls `Collapsible::on_open_change`. Does nothing while disabled or if it already is like that. A controlled one only reports.
- `.toggle(window: &mut Window, cx: &mut App)`: Opens the content if it is closed and closes it if it is open, as `set_open` does. Call it from the trigger's click.

**`CollapsibleTrigger`** The row that toggles a `Collapsible`.

Takes GPUI's style methods and children.

- `CollapsibleTrigger::new()`: An empty row, at least 40px high. Without a `label` or an `aria_label` it has no name for screen readers.
- `.label(impl Into<SharedString>)`: Adds a text child, and names the trigger for assistive technology.
- `.aria_label(impl Into<SharedString>)`: Names a trigger that has no text.
- `.disabled(bool)`: Stops this trigger only; `Collapsible::disabled` stops every change.
- `.indicator(bool)`: Ends the row with a chevron that turns over when the content opens.
- `.indicator_icon(Icon)`: Like `indicator` with another icon.

**`CollapsibleContent`** What a `Collapsible` shows when open. Its styles, such as padding, are part of the height.

Takes GPUI's style methods and children.

- `CollapsibleContent::new()`: Starts empty and without padding; add children and styles.

</details>

## Animated Color Selector

One of a few given colors.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/color-selector.still.webp" width="640" alt="Animated Color Selector, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/color-selector.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/color-selector.webp) · `beui::color_selector` · feature `color-selector` · difference 0.02, at worst 0.06

```rust
use beui::{
    color_selector::{ColorSelector, ColorSelectorItem},
    prelude::*,
};
ColorSelector::new("accent")
    .label("Accent")
    .default_value("blue")
    .item(ColorSelectorItem::new("blue", rgb(0x3478f6), "Blue"))
    .item(ColorSelectorItem::new("pink", rgb(0xe66aa4), "Pink"))
    .on_change(|color, _, _| println!("picked {color}"));
```

<details><summary>All options</summary>

**`ColorSelector`** Swatches of which one is picked, with a ring that hops to it over a low arc.

Tab reaches the picked color, and the arrow keys move from there and pick as they go.

It keeps its own state, starting from `default_value`. Pass
`value` to keep the state yourself.

Takes GPUI's style methods.

- `ColorSelector::new(id: impl Into<ElementId>)`: A selector without colors and with none picked. The pick is kept under `id`, so it must be unique among its siblings.
- `.value(Option<impl Into<SharedString>>)`: The picked value, for controlled use: it then only changes when you pass another one.
- `.default_value(impl Into<SharedString>)`: The value it starts with when it keeps its own state. None by default.
- `.on_change(impl Fn(&SharedString, &mut Window, &mut App))`: Called with a color's value when another one is picked, controlled or not.
- `.disabled(bool)`: Dims every color and stops them from being picked.
- `.required(bool)`: Has assistive technology say that a color must be picked.
- `.label(impl Into<SharedString>)`: Text above the swatches, which also names them for assistive technology.
- `.aria_label(impl Into<SharedString>)`: Names a selector that has no visible label.
- `.item(ColorSelectorItem)`: Adds one color at the end of the row.
- `.items(impl IntoIterator<Item = ColorSelectorItem>)`: Adds colors at the end of the row, after those that are already there.

**`ColorSelectorItem`** A color of a `ColorSelector`. Styles go to its swatch.

Takes GPUI's style methods.

- `ColorSelectorItem::new(value: impl Into<SharedString>, color: impl Into<Hsla>, label: impl Into<SharedString>)`: `value` is what the selector takes when this is picked, and must be unique in it. `label` is the color's name for assistive technology.
- `.disabled(bool)`: Dims the color and stops it from being picked.

</details>

## Animated Context Menu

A menu on a right click.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/context-menu.still.webp" width="640" alt="Animated Context Menu, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/context-menu.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/context-menu.webp) · `beui::context_menu` · feature `context-menu` · difference 0.23, at worst 0.41

```rust
use beui::{context_menu::*, prelude::*};
ContextMenu::new("file-menu")
    .trigger(|trigger, _, _| {
        trigger
            .attach(div().id("file"))
            .child(text("notes.txt").id("label"))
    })
    .entry(MenuItem::new("open").icon(lucide::EYE).label("Open"))
    .entry(
        MenuItem::new("trash")
            .tone(MenuTone::Destructive)
            .label("Move to trash"),
    );
```

> Context Menu gives focus back after a row and after Tab. beUI leaves it on the page body.

<details><summary>All options</summary>

**`ContextMenu`** A menu that unfolds from the pointer on a right click, a long press, the menu key or
Shift+F10 on its trigger, with the same rows, highlight and keys as
Dropdown Menu. A key opens and closes it at once. As it closes, the focus goes back to where it
was.

`Styled` applies to the menu's panel.

Takes GPUI's style methods.

- `ContextMenu::new(id: impl Into<ElementId>)`: A closed menu without rows; only its `trigger` shows in the page. Whether and where it is open is kept under `id`, so it must be unique among its siblings.
- `.trigger(impl FnOnce(&MenuTrigger, &mut Window, &mut App) -> E) where E: IntoElement`: What the menu belongs to. It can be anything; to open the menu from the keyboard it has to take focus, see `MenuTrigger`.
- `.disabled(bool)`: Stops right clicks, long presses and keys from opening the menu.
- `.entry(impl Into<MenuEntry>)`: Adds a row, or anything else that converts into a `MenuEntry`.
- `.entries(impl IntoIterator<Item = impl Into<MenuEntry>>)`: Adds rows at the bottom of the menu, after those that are already there. For a mix of kinds, turn each into a `MenuEntry` first.
- `.open(bool)`: Whether the menu is open, for controlled use.
- `.default_open(bool)`: Whether the menu starts open when it isn't controlled.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when the menu opens or closes.
- `.aria_label(impl Into<SharedString>)`: Names the menu for assistive technology. "Context menu" by default.

**`MenuCheckboxItem`** A row that turns something on and off, with a check at its end.

Takes GPUI's style methods and children.

- `MenuCheckboxItem::new(id: impl Into<ElementId>, checked: bool)`: `id` has to be unique in its menu. The app keeps `checked` and changes it in `on_change`.
- `.label(impl Into<SharedString>)`: The row's text, which typeahead matches too.
- `.icon(Icon)`: An icon before everything else in the row, in the menu's own size and color. Add one as a child instead to choose them yourself.
- `.text_value(impl Into<SharedString>)`: What typeahead matches when it isn't the label.
- `.disabled(bool)`: Dims the row. The pointer and the keyboard pass over it.
- `.shortcut(impl Into<SharedString>)`: Keys shown at the end of the row. It doesn't bind them.
- `.close_on_select(bool)`: Whether choosing the row closes the whole menu. By default it does, except for checkbox and radio rows of a dropdown menu, whose check can be seen landing.
- `.on_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when the row is chosen.

**`MenuEntry`** Anything that goes in a menu. Every kind of row converts into it, and `MenuEntry::element`
takes whatever else you want to show.

Made from `MenuItem`, `MenuCheckboxItem`, `MenuSub`, `MenuRadioGroup`, `MenuLabel`, `MenuSeparator` with `.into()`.

- `MenuEntry::element(element: impl IntoElement)`: Content that isn't a row, such as a header or a spinner. The keyboard skips it.

**`MenuItem`** A row that does something.

Takes GPUI's style methods and children.

- `MenuItem::new(id: impl Into<ElementId>)`: `id` has to be unique in its menu. The row is empty until it has a `label` or children.
- `.label(impl Into<SharedString>)`: The row's text, which typeahead matches too.
- `.icon(Icon)`: An icon before everything else in the row, in the menu's own size and color. Add one as a child instead to choose them yourself.
- `.text_value(impl Into<SharedString>)`: What typeahead matches when it isn't the label.
- `.disabled(bool)`: Dims the row. The pointer and the keyboard pass over it.
- `.shortcut(impl Into<SharedString>)`: Keys shown at the end of the row. It doesn't bind them.
- `.close_on_select(bool)`: Whether choosing the row closes the whole menu. By default it does, except for checkbox and radio rows of a dropdown menu, whose check can be seen landing.
- `.on_select(impl Fn(&mut Window, &mut App))`: Called when the row is chosen by click, Enter or Space.
- `.tone(MenuTone)`: Red for what can't be undone: `MenuTone::Destructive`.
- `.inset(bool)`: Indents the row to line up with rows that start with an icon.

**`MenuLabel`** A heading over some rows.

Takes GPUI's style methods.

- `MenuLabel::new(text: impl Into<SharedString>)`: The words of the heading.
- `.inset(bool)`: Indents the text to line up with rows that start with an icon.

**`MenuRadioGroup`** Rows of which one is checked.

- `MenuRadioGroup::new(value: impl Into<SharedString>)`: `value` is that of the checked row.
- `.item(MenuRadioItem)`: Adds a choice.
- `.items(impl IntoIterator<Item = MenuRadioItem>)`: Adds many choices after those that are there.
- `.on_change(impl Fn(&SharedString, &mut Window, &mut App))`: Called with a row's value when it is chosen, also when it was already checked.

**`MenuRadioItem`** One choice of a `MenuRadioGroup`.

Takes GPUI's style methods and children.

- `MenuRadioItem::new(value: impl Into<SharedString>)`: Checked while `value` is the group's.
- `.label(impl Into<SharedString>)`: The row's text, which typeahead matches too.
- `.icon(Icon)`: An icon before everything else in the row, in the menu's own size and color. Add one as a child instead to choose them yourself.
- `.text_value(impl Into<SharedString>)`: What typeahead matches when it isn't the label.
- `.disabled(bool)`: Dims the row. The pointer and the keyboard pass over it.
- `.shortcut(impl Into<SharedString>)`: Keys shown at the end of the row. It doesn't bind them.
- `.close_on_select(bool)`: Whether choosing the row closes the whole menu. By default it does, except for checkbox and radio rows of a dropdown menu, whose check can be seen landing.

**`MenuSeparator`** A line between rows, from edge to edge of the menu.

Takes GPUI's style methods.

- `MenuSeparator::new()`: A line in the color of borders.

**`MenuSub`** A row that opens a menu of its own beside it, on hover, click or the right arrow key. What
`Styled` and children set is the row; `panel_style` styles the menu.

Takes GPUI's style methods and children.

- `MenuSub::new(id: impl Into<ElementId>)`: `id` has to be unique in its menu. The row is empty until it has a `label` or children.
- `.label(impl Into<SharedString>)`: The row's text, which typeahead matches too.
- `.icon(Icon)`: An icon before everything else in the row, in the menu's own size and color. Add one as a child instead to choose them yourself.
- `.text_value(impl Into<SharedString>)`: What typeahead matches when it isn't the label.
- `.disabled(bool)`: Dims the row. The pointer and the keyboard pass over it.
- `.inset(bool)`: Indents the row to line up with rows that start with an icon.
- `.entry(impl Into<MenuEntry>)`: Adds a row, a label, a separator or another submenu.
- `.entries(impl IntoIterator<Item = impl Into<MenuEntry>>)`: Adds many entries after those that are there.
- `.panel_style(impl FnOnce(StyleRefinement) -> StyleRefinement)`: Styles the submenu's panel: `.panel_style(|panel| panel.w(px(176.)))`.
- `.side_offset(impl Into<Pixels>)`: The gap between the menu's edge and the submenu. 6px by default.

**`MenuTrigger`** What a menu tells the element that opens it.

Focus returns to `focus_handle` when the menu closes, so the element
should track it: `Button::new("more").track_focus(&trigger.focus_handle)`, or
`attach` for an element of your own. A button also takes
`.opens(HasPopup::Menu, trigger.open)` for assistive technology.

- `open: bool`: Whether the menu is open, to style the element by.
- `focus_handle: FocusHandle`: The handle the opening element has to track, or the focus is lost when the menu closes.
- `.attach(Stateful<Div>) -> Stateful<Div>`: Makes `element` a button that takes focus and says whether the menu is open. Give it an `aria_label`: assistive technology doesn't name it by the text in it.

**`MenuTone`** The color of a row.

- `Default` (default): The menu's own text color.
- `Destructive`: Red, for dangerous actions.

</details>

## Animated CTA Buttons

Buttons for the main action of a page: one with an arrow, one to hold and one to slide.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/expanding-arrow-button.still.webp" width="640" alt="Animated CTA Buttons, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/expanding-arrow-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/expanding-arrow-button.webp) · `beui::expanding_arrow_button` · feature `expanding-arrow-button` · difference 0.02, at worst 3.98

```rust
use beui::{expanding_arrow_button::ExpandingArrowButton, prelude::*};
ExpandingArrowButton::new("demo")
    .label("Book a demo")
    .on_click(|_, _, cx| cx.open_url("https://beui.dev"));
```

<details><summary>All options</summary>

**`ExpandingArrowButton`** A wide button whose arrow grows over the whole of it on hover or focus.

Takes GPUI's style methods and children.

- `ExpandingArrowButton::new(id: impl Into<ElementId>)`: `id` is unique among its siblings.
- `.label(impl Into<SharedString>)`: Adds a text child, and names the button for assistive technology.
- `.aria_label(impl Into<SharedString>)`: Names a button that has no `label`.
- `.disabled(bool)`: Fades it, and takes no presses and no focus from Tab.
- `.track_focus(&FocusHandle)`: Uses this handle instead of one of its own, to focus the button from code.
- `.on_click(impl Fn(&ClickEvent, &mut Window, &mut App))`: Called for a click, and for Enter or Space while it has focus.

**`HoldActionButton`** A button that acts once it has been held down for a while, for things that are hard to undo.
Letting go, leaving it or losing focus gives up. Space and Enter hold it too.

```rust
use beui::{expanding_arrow_button::HoldActionButton, prelude::*};
HoldActionButton::new("delete")
    .label("Hold to delete")
    .on_hold_complete(|_, _| println!("deleted"));
```

Takes GPUI's style methods and children.

- `HoldActionButton::new(id: impl Into<ElementId>)`: `id` is unique among its siblings.
- `.label(impl Into<SharedString>)`: Adds a text child, and names the button for assistive technology.
- `.aria_label(impl Into<SharedString>)`: Names a button that has no `label`.
- `.fill(HoldFill)`: Which way it fills up. `HoldFill::Vertical` by default.
- `.fill_color(impl Into<Hsla>)`: The color that fills the button while it is held, sky blue by default.
- `.holding_label(impl Into<SharedString>)`: Text shown while the button is held, "Keep holding" by default.
- `.complete_label(impl Into<SharedString>)`: Text shown from completion until release, "Done" by default.
- `.hold_duration(Duration)`: How long it has to be held. 1.6 seconds by default.
- `.disabled(bool)`: Fades it, and takes no presses and no focus from Tab.
- `.track_focus(&FocusHandle)`: Uses this handle instead of one of its own, to focus the button from code.
- `.on_hold_complete(impl Fn(&mut Window, &mut App))`: Called once when it has been held for long enough.

**`SlideActionButton`** A thumb to slide to the end of its track. Released before that it goes back. Space and Enter
slide it too.

```rust
use beui::{expanding_arrow_button::SlideActionButton, prelude::*};
SlideActionButton::new("pay")
    .label("Slide to pay")
    .complete_label("Paid")
    .on_complete(|_, _| println!("paid"));
```

Takes GPUI's style methods and children.

- `SlideActionButton::new(id: impl Into<ElementId>)`: `id` is unique among its siblings.
- `.label(impl Into<SharedString>)`: Adds a text child, and names the thumb for assistive technology.
- `.aria_label(impl Into<SharedString>)`: Names the thumb for screen readers, "Slide action" by default if there is no `label`.
- `.complete_label(impl Into<SharedString>)`: Text shown once the thumb has been slid to the end, "Complete" by default.
- `.threshold(f32)`: How much of the track the thumb has to pass, from 0 to 1. 0.82 by default.
- `.reset_delay(Duration)`: How long it stays completed. 1.2 seconds by default.
- `.track_focus(&FocusHandle)`: Uses this handle for the thumb instead of one of its own, to focus it from code.
- `.on_complete(impl Fn(&mut Window, &mut App))`: Called when the thumb is let go past the threshold, or on Space or Enter.

**`HoldFill`** How a `HoldActionButton` fills up.

- `Vertical` (default): Rises from the bottom.
- `Horizontal`: Sweeps in from the left.

</details>

## Animated Pagination

Page numbers with previous and next.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/pagination.still.webp" width="640" alt="Animated Pagination, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/pagination.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/pagination.webp) · `beui::pagination` · feature `pagination` · difference 0.11, at worst 0.18

```rust
use beui::{pagination::Pagination, prelude::*};
Pagination::new("pages", 20)
    .default_value(6)
    .on_change(|page, _, _| println!("page {page}"));
```

<details><summary>All options</summary>

**`Pagination`** Buttons for the pages around the current one, which a pill marks. The numbers slide along as
it changes, and the ellipses jump several pages.

Takes GPUI's style methods.

- `Pagination::new(id: impl Into<ElementId>, total_pages: usize)`: Pages count from 1, and there is at least one. `id` is unique among its siblings, and the current page is kept under it.
- `.value(usize)`: The current page. The caller changes it, usually from `on_change`.
- `.default_value(usize)`: The page to start on when it keeps its own. The first by default.
- `.siblings(usize)`: How many pages show either side of the current one. 1 by default.
- `.boundaries(usize)`: How many pages always show at each end. 1 by default.
- `.jump(usize)`: How many pages an ellipsis jumps. 5 by default.
- `.aria_label(impl Into<SharedString>)`: Names the row of buttons for assistive technology. "Pagination" by default.
- `.labels(PaginationLabels)`: Replaces the names of the buttons, which only assistive technology reads.
- `.on_change(impl Fn(usize, &mut Window, &mut App))`: Called with the new page when it changes, or is asked to when controlled.

**`PaginationLabels`** What a `Pagination`'s controls are called for assistive technology.

- `previous: SharedString`: Name of the arrow at the left. "Previous page" by default.
- `next: SharedString`: Name of the arrow at the right. "Next page" by default.
- `back: SharedString`: Name of the ellipsis before the current page. `{count}` is how many pages it jumps. "Back {count} pages" by default.
- `forward: SharedString`: Name of the ellipsis after the current page. `{count}` is how many pages it jumps. "Forward {count} pages" by default.
- `page: SharedString`: Name of a page's button. `{page}` is the page's number. "Page {page}" by default.

</details>

## Animated Sidebar

The sidebar and page of an app, which folds to icons and becomes a sheet in a narrow window.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/animated-sidebar.still.webp" width="640" alt="Animated Sidebar, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/animated-sidebar.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/animated-sidebar.webp) · `beui::animated_sidebar` · feature `animated-sidebar` · difference 0.06, at worst 1.00

```rust
use beui::{animated_sidebar::*, prelude::*};
AnimatedSidebarProvider::new("app")
    .child(
        AnimatedSidebar::new().child(
            AnimatedSidebarContent::new().child(
                AnimatedSidebarMenu::new("pages").child(
                    AnimatedSidebarMenuItem::new("inbox").child(
                        AnimatedSidebarMenuButton::new("inbox", "Inbox")
                            .icon(lucide::INBOX)
                            .active(true)
                            .on_select(|_, _| println!("inbox")),
                    ),
                ),
            ),
        ),
    )
    .child(
        AnimatedSidebarInset::new()
            .child(AnimatedSidebarTrigger::new("toggle").child(lucide::PANEL_LEFT)),
    );
```

> Animated Sidebar's sheet is 288px wide, and its floating and inset panels fit their space. In beUI the sheet loses its width where it is portaled, and the panels are 100% wide plus margins, so the page covers their edge.

> Animated Sidebar's sheet in a narrow window is 288px wide. beUI says so too, but moves the sheet out of the element that holds its width, so there it is only as wide as its content.

<details><summary>All options</summary>

**`AnimatedSidebar`** A sidebar for an `AnimatedSidebarProvider`, which has its
example. Its children are usually an `AnimatedSidebarHeader`, an
`AnimatedSidebarContent` and an
`AnimatedSidebarFooter`.

The panel is as high as the window. Give it another height with
`panel_style`.

Takes GPUI's style methods and children.

- `AnimatedSidebar::new()`: A sidebar on the left that folds into a rail of icons. It panics when it is drawn outside an `AnimatedSidebarProvider`.
- `.side(SidebarSide)`: The edge of the page it is on, `SidebarSide::Left` by default. The order of the children in the provider has to match.
- `.variant(SidebarVariant)`: How it stands out from the page, `SidebarVariant::Sidebar` by default. The sheet of a narrow window ignores it.
- `.collapsible(SidebarCollapsible)`: What it does when it isn't open, `SidebarCollapsible::Icon` by default. The sheet of a narrow window ignores it.
- `.aria_label(impl Into<SharedString>)`: Names the sidebar for assistive technology, instead of `AnimatedSidebarLabels::label`.
- `.panel_style(impl FnOnce(StyleRefinement) -> StyleRefinement)`: Restyles the panel, which holds the children inside the space the sidebar takes up. The sheet of a narrow window ignores it and has the styles of the sidebar itself.

**`AnimatedSidebarMenuButton`** The button of an `AnimatedSidebarMenuItem`: an icon, which
stays when the sidebar folds, and a label. The highlight of the active one glides from button
to button through the whole sidebar.

Takes GPUI's style methods.

- `AnimatedSidebarMenuButton::new(id: impl Into<ElementId>, label: impl Into<SharedString>)`: `label` is its text, and still its name while the sidebar shows only icons. `id` must be unique among its siblings.
- `.href(impl Into<SharedString>)`: Opens a web address, and announces a link instead of a button.
- `.active(bool)`: Marks the page that is shown.
- `.disabled(bool)`: Dims the button and blocks it.
- `.on_select(impl Fn(&mut Window, &mut App))`: Called when the user chooses it.
- `.icon(impl IntoElement)`: Shown before the label, centred in 20px.
- `.badge(impl IntoElement)`: Something short behind the label, such as a count. Hidden while the sidebar is folded.
- `.expanded(bool)`: Whether the submenu that this button toggles is open. Shows a chevron. Choosing the button also unfolds the sidebar, because a submenu can't be shown in a rail.
- `.close_on_select(bool)`: Whether choosing it closes the sheet of a narrow window. By default it does, unless it toggles a submenu.

**`AnimatedSidebarMenuSubButton`** A button in an `AnimatedSidebarMenuSub`.

Takes GPUI's style methods.

- `AnimatedSidebarMenuSubButton::new(id: impl Into<ElementId>, label: impl Into<SharedString>)`: `label` is its text and its name. `id` must be unique among its siblings.
- `.href(impl Into<SharedString>)`: Opens a web address, and announces a link instead of a button.
- `.active(bool)`: Marks the page that is shown.
- `.disabled(bool)`: Dims the button and blocks it.
- `.on_select(impl Fn(&mut Window, &mut App))`: Called when the user chooses it.
- `.icon(impl IntoElement)`: Shown before the label in place of the dot, centred in 16px.
- `.close_on_select(bool)`: Whether choosing it closes the sheet of a narrow window, which it does by default.

**`AnimatedSidebarMenu`** A list of `AnimatedSidebarMenuItem`s with a highlight that glides to the one under the pointer
or the keyboard focus.

Takes GPUI's style methods and children.

- `AnimatedSidebarMenu::new(id: impl Into<ElementId>)`: Starts empty. `id` must be unique among the menus of the sidebar.
- `.highlight_whole_items(bool)`: Makes the highlight cover the whole item with its open submenu, not only its button.
- `.pill_style(impl FnOnce(StyleRefinement) -> StyleRefinement)`: Restyles the highlight, which is `muted` at 70% and a pill.

**`AnimatedSidebarMenuItem`** A place in an `AnimatedSidebarMenu`, for an
`AnimatedSidebarMenuButton` and, behind it, an
`AnimatedSidebarMenuSub`. It springs along when something above it opens or closes, as in beUI
also with reduced motion.

Takes GPUI's style methods and children.

- `AnimatedSidebarMenuItem::new(id: impl Into<ElementId>)`: `id` must be unique in its menu, and stay the same for the item to glide to a new place.

**`AnimatedSidebarMenuSub`** A list that unrolls under a button, for
`AnimatedSidebarMenuSubButton`s, which arrive one after
the other. It stays closed while the sidebar shows only icons.

Takes GPUI's style methods and children.

- `AnimatedSidebarMenuSub::new()`: Starts closed. Put it in an `AnimatedSidebarMenuItem`, after the button.
- `.open(bool)`: Whether the list shows, `false` by default. Keep it yourself, and change it in the button's `on_select`.

**`AnimatedSidebarClose`** Collapses the sidebar, or closes the sheet of a narrow window.

Takes GPUI's style methods and children.

- `AnimatedSidebarClose::new(id: impl Into<ElementId>)`: An empty round button of 40px, which needs an icon as its child. `id` must be unique among its siblings.
- `.aria_label(impl Into<SharedString>)`: Replaces the name from `AnimatedSidebarLabels`.
- `.on_click(impl Fn(&ClickEvent, &mut Window, &mut App))`: Called before the sidebar changes.

**`AnimatedSidebarContent`** The middle of a sidebar, which scrolls. Styles go to what is scrolled.

Takes GPUI's style methods and children.

- `AnimatedSidebarContent::new()`: Starts empty. Add what goes in it with `child` or `children`.

**`AnimatedSidebarFooter`** The bottom of a sidebar, which stays while the rest scrolls.

Takes GPUI's style methods and children.

- `AnimatedSidebarFooter::new()`: Starts empty. Add what goes in it with `child` or `children`.

**`AnimatedSidebarGroup`** A label and a menu that belong together.

Takes GPUI's style methods and children.

- `AnimatedSidebarGroup::new()`: Starts empty. Add what goes in it with `child` or `children`.

**`AnimatedSidebarGroupContent`** What is under the label of an `AnimatedSidebarGroup`.

Takes GPUI's style methods and children.

- `AnimatedSidebarGroupContent::new()`: Starts empty. Add what goes in it with `child` or `children`.

**`AnimatedSidebarGroupLabel`** The heading of an `AnimatedSidebarGroup`, in capitals. It fades out while the sidebar shows
only icons, and its space stays.

Takes GPUI's style methods.

- `AnimatedSidebarGroupLabel::new(label: impl Into<SharedString>)`: `label` is drawn in capitals, and screen readers get it as it is written.

**`AnimatedSidebarHeader`** The top of a sidebar, which stays while the rest scrolls.

Takes GPUI's style methods and children.

- `AnimatedSidebarHeader::new()`: Starts empty. Add what goes in it with `child` or `children`.

**`AnimatedSidebarInset`** The page next to a sidebar. Beside one with `SidebarVariant::Inset` it is a card.

Takes GPUI's style methods and children.

- `AnimatedSidebarInset::new()`: Starts empty. Add what goes in it with `child` or `children`.

**`AnimatedSidebarRail`** Lets a click on the sidebar's edge toggle it. Goes last in an
`AnimatedSidebar`.

- `AnimatedSidebarRail::new()`: A strip of 8px at the edge next to the page, which shows nothing. It isn't there in a narrow window.

**`AnimatedSidebarTrigger`** Toggles the sidebar, or the sheet of a narrow window. Usually in the page's header.

Takes GPUI's style methods and children.

- `AnimatedSidebarTrigger::new(id: impl Into<ElementId>)`: An empty round button of 40px, which needs an icon as its child. `id` must be unique among its siblings.
- `.aria_label(impl Into<SharedString>)`: Replaces the name from `AnimatedSidebarLabels`.
- `.on_click(impl Fn(&ClickEvent, &mut Window, &mut App))`: Called before the sidebar changes.

**`AnimatedSidebarProvider`** Holds an `AnimatedSidebar` and the page next to it, and what all their parts share: whether
the sidebar is open, how wide it is, and ⌘B or Ctrl+B to toggle it.

In a window narrower than 768px the sidebar is a sheet over the page instead, which has its own
open state and starts closed.

For a whole app, give it `size_full()` and put the page into `AnimatedSidebarInset`, with the
padding on that. The inset grows with a long page; with `.h_full().min_h_0()` a part of the page can
scroll in it instead. The
[guide](https://github.com/HenryXiaoYang/beui-for-gpui/blob/HEAD/docs/GUIDE.md#layout-and-sizes) has
an example.

It keeps both states itself. Pass `open` or `open_mobile` to
keep them yourself.

Takes GPUI's style methods and children.

- `AnimatedSidebarProvider::new(id: impl Into<ElementId>)`: Starts expanded. `id` must be unique among its siblings, as the open state is kept under it.
- `.open(bool)`: Whether the sidebar is expanded, for controlled use.
- `.default_open(bool)`: Whether the sidebar starts expanded, which it does by default.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when the user expands or collapses the sidebar.
- `.open_mobile(bool)`: Whether the sheet of a narrow window is open, for controlled use.
- `.default_open_mobile(bool)`: Whether the sheet of a narrow window starts open.
- `.on_open_mobile_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when the user opens or closes the sheet of a narrow window.
- `.sidebar_width(impl Into<Pixels>)`: The width of the expanded sidebar, 256px by default.
- `.sidebar_icon_width(impl Into<Pixels>)`: The width of the sidebar as a rail of icons, 68px by default.
- `.sidebar_mobile_width(impl Into<Pixels>)`: The width of the sheet of a narrow window, 288px by default.
- `.labels(AnimatedSidebarLabels)`: Replaces the names that the parts have for assistive technology.

**`AnimatedSidebarContext`** The sidebar around an element, as `with_animated_sidebar` gives it. Keep a clone to open or
close the sidebar from an event.

- `.is_mobile() -> bool`: Whether the sidebar is a sheet, because the window is narrow.
- `.is_open() -> bool`: Whether the sidebar is expanded, whatever the sheet of a narrow window is.
- `.is_open_mobile() -> bool`: Whether the sheet of a narrow window is open.
- `.is_collapsed() -> bool`: Whether this is inside a sidebar that shows only icons or nothing.
- `.set_open(open: bool, window: &mut Window, cx: &mut App)`: Expands or collapses the sidebar.
- `.set_open_mobile(open: bool, window: &mut Window, cx: &mut App)`: Opens or closes the sheet of a narrow window.
- `.toggle(window: &mut Window, cx: &mut App)`: Toggles whichever of the two the window shows.
- `with_animated_sidebar(build: impl FnOnce(&AnimatedSidebarContext, &mut Window, &mut App) -> E) -> impl IntoElement where E: IntoElement`: An element that depends on the sidebar around it, such as something to leave out while only icons are shown.

**`SidebarCollapsible`** What a sidebar does when it isn't open.

- `Icon` (default): Shows only the icons.
- `Offcanvas`: Slides out.
- `None`: Stays as it is.

**`SidebarSide`** The edge of the page that a sidebar is on.

- `Left` (default): The left edge. The sidebar goes before the page in the provider.
- `Right`: The right edge. The sidebar goes after the page in the provider.

**`SidebarVariant`** How a sidebar stands out from the page.

- `Sidebar` (default): A line between them.
- `Floating`: The sidebar is a card.
- `Inset`: The page is a card.

**`AnimatedSidebarLabels`** The names that the parts of a sidebar have for assistive technology.

- `label: SharedString`: Name of the sidebar for screen readers, "Sidebar" by default.
- `toggle: SharedString`: Name of the trigger and the rail for screen readers, "Toggle sidebar" by default.
- `close: SharedString`: Name of the close button and of the scrim behind the sheet, "Close sidebar" by default.

</details>

## Animated Toast Stack

Toasts that any code can show.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/animated-toast-stack.still.webp" width="640" alt="Animated Toast Stack, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/animated-toast-stack.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/animated-toast-stack.webp) · `beui::animated_toast_stack` · feature `animated-toast-stack` · difference 0.21, at worst 0.71

```rust
use beui::{
    animated_toast_stack::{Toast, Toaster},
    prelude::*,
};
div()
    .size_full()
    .child(div().id("save").child(text("Save")).on_click(|_, _, cx| {
        Toast::success("Changes saved").show(cx);
    }))
    .child(Toaster::new("toaster"));
```

> Toasts close by themselves after the last one was closed by hand or swiped away. beUI keeps its stack focused then, so the next toast stays for ever, against its own comment.

> Toasts give focus back when the last one goes. beUI drops it.

<details><summary>All options</summary>

**`AnimatedToastStack`** A stack of toasts that you keep yourself, in a `ToastList`. For toasts that any code can
show, use a `Toaster`.

```rust
use beui::{animated_toast_stack::*, prelude::*};
struct Uploads {
    toasts: ToastList,
}

impl Render for Uploads {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.weak_entity();
        AnimatedToastStack::new("uploads")
            .toasts(self.toasts.toasts().to_vec())
            .on_dismiss(move |id, _, cx| {
                this.update(cx, |this, cx| {
                    this.toasts.dismiss(id);
                    cx.notify();
                })
                .ok();
            })
    }
}
use gpui::{Context, Render};
```

Takes GPUI's style methods.

- `AnimatedToastStack::new(id: impl Into<ElementId>)`: Shows nothing until it has `toasts`. `id` must be unique among its siblings.
- `.toasts(impl IntoIterator<Item = Toast>)`: The toasts to show, oldest first.
- `.on_dismiss(impl Fn(&ToastId, &mut Window, &mut App))`: Called when a toast closes: by hand, by a swipe or when its time runs out. Take it out of your list here. Toasts can't close without this.
- `.placement(ToastPlacement)`: Whether it stays in the layout or goes to an edge, `ToastPlacement::Static` by default.
- `.duration(Duration)`: Time before a toast without its own duration closes: 4 seconds by default. Zero keeps toasts open.
- `.position(ToastPosition)`: The edge or corner the stack is anchored to. Bottom center by default.
- `.offset(impl Into<Edges<Pixels>>)`: Space from the edges when the window is at least 640px wide. 24px by default.
- `.mobile_offset(impl Into<Edges<Pixels>>)`: Space from the edges when the window is narrower than 640px. 16px by default.
- `.max_visible(usize)`: How many toasts the stack holds on screen. 3 by default. The others wait, and their time runs.
- `.expand(bool)`: Shows the toasts as an open list all the time, not tucked behind each other.
- `.gap(impl Into<Pixels>)`: Space between the toasts of the open list. 8px by default.
- `.close_button(bool)`: Shows a close button on every toast that doesn't say otherwise itself.
- `.rich_colors(bool)`: Tints every toast in its status color, unless it says otherwise itself.
- `.swipe_directions(impl IntoIterator<Item = Side>)`: Where a toast can be swiped away to. By default left, right and toward the stack's edge.
- `.hotkey(impl Into<Option<Keystroke>>)`: The key that moves focus to the stack, which opens it. Alt+T by default, and `None` turns it off.
- `.icon(status: ToastStatus, icon: impl Into<ToastContent>)`: An icon for a status, in place of the built-in one and of a toast's own `Toast::icon`.
- `.render_toast(impl Fn(&Toast, &mut Window, &mut App) -> E) where E: IntoElement`: Draws the whole of each toast, in place of the built-in pill.
- `.close_label(impl Into<SharedString>)`: Names the close buttons. "Dismiss toast" by default.
- `.aria_label(impl Into<SharedString>)`: Names the stack for assistive technology. "Notifications" by default.
- `.sound(bool)`: Plays a sound for toasts that arrive and for loading ones that settle: rising notes for success, falling knocks for an error, a soft pop for loading and a bell for the others.
- `.on_pause(impl Fn(&mut Window, &mut App))`: Called when someone starts reading the stack, by hover or focus. Countdowns hold until they stop.
- `.on_resume(impl Fn(&mut Window, &mut App))`: Called when they stop, and the countdowns run again.

**`Toaster`** Shows the toasts from `Toast::show`, above everything else in the window. Put one anywhere in
the root of each window; the window in front shows a new toast.

Toasts stack up behind the newest one. Hovering or focusing the stack fans it out and holds the
countdowns, which also hold while the window is out of sight. A toast can be swiped away, and
one with its own `Toast::position` gets a stack at that edge.

Takes GPUI's style methods.

- `Toaster::new(id: impl Into<ElementId>)`: Shows nothing until a toast comes. `id` must be unique among its siblings.
- `.name(impl Into<SharedString>)`: Shows only the toasts sent here with `Toast::toaster`, such as those for one certain window. Without a name it shows those that name none.
- `.duration(Duration)`: Time before a toast without its own duration closes: 4 seconds by default. Zero keeps toasts open.
- `.position(ToastPosition)`: The edge or corner the stack is anchored to. Bottom center by default.
- `.offset(impl Into<Edges<Pixels>>)`: Space from the edges when the window is at least 640px wide. 24px by default.
- `.mobile_offset(impl Into<Edges<Pixels>>)`: Space from the edges when the window is narrower than 640px. 16px by default.
- `.max_visible(usize)`: How many toasts the stack holds on screen. 3 by default. The others wait, and their time runs.
- `.expand(bool)`: Shows the toasts as an open list all the time, not tucked behind each other.
- `.gap(impl Into<Pixels>)`: Space between the toasts of the open list. 8px by default.
- `.close_button(bool)`: Shows a close button on every toast that doesn't say otherwise itself.
- `.rich_colors(bool)`: Tints every toast in its status color, unless it says otherwise itself.
- `.swipe_directions(impl IntoIterator<Item = Side>)`: Where a toast can be swiped away to. By default left, right and toward the stack's edge.
- `.hotkey(impl Into<Option<Keystroke>>)`: The key that moves focus to the stack, which opens it. Alt+T by default, and `None` turns it off.
- `.icon(status: ToastStatus, icon: impl Into<ToastContent>)`: An icon for a status, in place of the built-in one and of a toast's own `Toast::icon`.
- `.render_toast(impl Fn(&Toast, &mut Window, &mut App) -> E) where E: IntoElement`: Draws the whole of each toast, in place of the built-in pill.
- `.close_label(impl Into<SharedString>)`: Names the close buttons. "Dismiss toast" by default.
- `.aria_label(impl Into<SharedString>)`: Names the stack for assistive technology. "Notifications" by default.
- `.sound(bool)`: Plays a sound for toasts that arrive and for loading ones that settle: rising notes for success, falling knocks for an error, a soft pop for loading and a bell for the others.
- `.on_pause(impl Fn(&mut Window, &mut App))`: Called when someone starts reading the stack, by hover or focus. Countdowns hold until they stop.
- `.on_resume(impl Fn(&mut Window, &mut App))`: Called when they stop, and the countdowns run again.

**`Toast`** A message to show for a moment.

`show` needs only `cx`, so any handler or task can call it. A `Toaster` in the
window draws it.

```rust
use beui::animated_toast_stack::Toast;
fn demo(cx: &mut gpui::App) {
    Toast::success("Changes saved").show(cx);

    let id = Toast::loading("Uploading").show(cx);
    Toast::success("Uploaded").id(&id).show(cx); // the same toast, changed in place
    Toast::dismiss(&id, cx);
}
```

`Toaster`: super::Toaster

Takes GPUI's style methods.

- `Toast::new(title: impl Into<ToastContent>)`: A toast without an icon.
- `Toast::success(title: impl Into<ToastContent>)`: A toast with a check mark in the success color.
- `Toast::info(title: impl Into<ToastContent>)`: A toast with an i in the primary color.
- `Toast::warning(title: impl Into<ToastContent>)`: A toast with a triangle in the warning color.
- `Toast::error(title: impl Into<ToastContent>)`: A toast with an exclamation mark in the destructive color. It closes in time like any other: set a `duration` for one that stays.
- `Toast::loading(title: impl Into<ToastContent>)`: Spins and never times out. Update it by id when the work is done, or let `track` do that.
- `Toast::custom(render: impl Fn(&mut Window, &mut App) -> E) where E: IntoElement`: Your own element in place of the pill. Give it a `title` too, which is what assistive technology reads.
- `Toast::change(id: impl Into<ToastId>)`: Changes to a toast that is there already. Showing this does nothing if it has gone.
- `Toast::dismiss(id: impl Into<ToastId>, cx: &mut App)`: Closes the toast with this id, if it is there.
- `Toast::dismiss_all(cx: &mut App)`: Closes every toast from `show`, in all windows, without calling their `on_dismiss`.
- `Toast::all(cx: &mut App) -> Vec<Toast>`: The toasts there are now, oldest first.
- `.id(impl Into<ToastId>)`: Updates the toast with this id in place, if there is one. What isn't set stays as it was, and so does the countdown unless a `duration` is.
- `.status(ToastStatus)`: Its icon and color, `ToastStatus::Neutral` by default. One that is loading never times out.
- `.title(impl Into<ToastContent>)`: The first line, cut to the width there is. A string is also what screen readers announce.
- `.description(impl Into<ToastContent>)`: Muted second line, of up to two lines. Turns the pill into a small card.
- `.no_description()`: Takes the description away in an update.
- `.icon(impl Into<ToastContent>)`: Goes before the title, in place of the status icon. It is ignored if the stack or `Toaster` has an `icon` of its own for the status.
- `.action(label: impl Into<ToastContent>, on_press: impl Fn(&ToastPress, &mut Window, &mut App))`: A pill button at the end, such as Undo. Pressing it closes the toast, unless the handler calls `ToastPress::keep_open`.
- `.action_element(impl Into<ToastContent>)`: An element of your own in place of the action button.
- `.no_action()`: Takes the action button away in an update.
- `.cancel(label: impl Into<ToastContent>, on_press: impl Fn(&ToastPress, &mut Window, &mut App))`: A quiet button before the action, such as Cancel. Pressing it closes the toast.
- `.cancel_element(impl Into<ToastContent>)`: An element of your own in place of the cancel button.
- `.no_cancel()`: Takes the cancel button away in an update.
- `.duration(Duration)`: Time before it closes, by default the stack's. Zero and `Duration::MAX` keep it open.
- `.dismissible(bool)`: Whether it can be swiped away and closed by hand, which it can by default.
- `.close_button(bool)`: Whether it has a close button, in place of the stack's own setting.
- `.rich_colors(bool)`: Whether it is tinted in its status color, in place of the stack's own setting.
- `.position(ToastPosition)`: Where a `Toaster` shows it, in place of its own position.
- `.toaster(impl Into<SharedString>)`: Which toaster shows it, by `Toaster::name`.
- `.on_dismiss(impl Fn(&Toast, &mut Window, &mut App))`: Called when someone closes it, with its buttons or a swipe.
- `.on_auto_close(impl Fn(&Toast, &mut Window, &mut App))`: Called when it closes because its time ran out.
- `.show(&mut App) -> ToastId`: Shows it, or updates the toast with the same id.
- `.track(work: impl Future<Output = T>, cx: &mut App, settle: impl FnOnce(T, &mut App) -> S) -> ToastId where S: Into<Option<Toast>>`: Shows it while `work` runs, and then what `settle` makes of the result, in the same place. `None` closes it instead.
- `.get_id() -> Option<&ToastId>`: Its id, which every toast in a list has.
- `.get_status() -> ToastStatus`: Its status, `ToastStatus::Neutral` if none was set.

**`ToastId`** Names a toast, to update or dismiss it later. `Toast::show` makes one, or choose your own:
`ToastId::from("autosave")`.

Made from `T`, `&ToastId` with `.into()`.

**`ToastList`** Toasts for one `AnimatedToastStack` that you place yourself. Keep
it in your view or an entity.

- `ToastList::new()`: An empty list without a limit.
- `ToastList::track(list: &Entity<Self>, toast: Toast, work: impl Future<Output = T>, cx: &mut App, settle: impl FnOnce(T, &mut App) -> S) -> ToastId where S: Into<Option<Toast>>`: `Toast::track` for a list of your own.
- `.default_duration(Duration)`: For toasts without a duration of their own. By default the stack's applies.
- `.limit(usize)`: The most toasts kept. Older ones drop off when a new one arrives.
- `.toasts() -> &[Toast]`: The toasts there are now, oldest first.
- `.show(toast: Toast, cx: &App) -> ToastId`: Adds a toast, or updates the one with the same id.
- `.dismiss(&ToastId)`: Removes the toast with this id, if it is there. The toast's own `on_dismiss` isn't called.
- `.clear()`: Removes all toasts. Their own `on_dismiss` isn't called.

**`ToastPress`** A press of a toast's action or cancel button.

- `toast: Toast`: The toast it is on.
- `.keep_open()`: Leaves the toast there after its action, which otherwise closes it. Cancel always closes.

**`ToastContent`** What goes in a toast: a string, an `Icon` at 16px, or an element of your own, which is made again
each time the toast is drawn.

Made from `&str`, `String`, `SharedString`, `Icon` with `.into()`.

- `Text(SharedString)`: A string. In a title it is cut to one line, and in a description to two.
- `Element(Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>)`: Drawn by this function each time. Make one with `ToastContent::element`.
- `ToastContent::element(render: impl Fn(&mut Window, &mut App) -> E) where E: IntoElement`: An element of your own, made again each time the toast is drawn. Screen readers don't announce what is in it.

**`ToastPosition`** The edge or corner of the window a stack of toasts is anchored to.

- `TopLeft`, `TopCenter`, `TopRight`, `BottomLeft`, `BottomCenter` (default), `BottomRight`

**`ToastStatus`** Sets the icon and its color.

- `Neutral` (default): No icon.
- `Info`: An i in the primary color.
- `Loading`: Spins, and never times out.
- `Success`: A check mark in the success color.
- `Warning`: A triangle in the warning color.
- `Error`: An exclamation mark in the destructive color.

**`ToastPlacement`** How a stack is positioned.

- `Static` (default): Where it is in the layout.
- `Absolute`: At an edge of its positioned parent.
- `Fixed`: At an edge of the window, above everything else.

</details>

## Arc Picker

A choice of texts on an arc that turns.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/arc-picker.still.webp" width="640" alt="Arc Picker, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/arc-picker.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/arc-picker.webp) · `beui::arc_picker` · feature `arc-picker` · difference 0.07, at worst 0.11

```rust
use beui::{
    arc_picker::{ArcPicker, ArcPickerOption},
    prelude::*,
};
ArcPicker::new("time")
    .options(["Dawn", "Noon", "Dusk"].map(|label| ArcPickerOption::new(label, label)))
    .default_value("Noon")
    .on_change(|value, _, _| println!("{value}"))
    .aria_label("Time of day");
```

> Arc Picker and Timeline go on after being caught, and Wheel Picker and Timeline go back when the app refuses a value. beUI leaves them between two choices.

<details><summary>All options</summary>

**`ArcPicker`** Picks one of many choices by turning them past a pair of brackets.

Drag or flick it, scroll, click a choice, or use the arrow keys, with Shift for bigger steps,
Page Up, Page Down, Home and End.

Takes GPUI's style methods.

- `ArcPicker::new(id: impl Into<ElementId>)`: Says "No options" until it has some. `id` must be unique among its siblings.
- `.option(ArcPickerOption)`: Adds one choice, as `options` does for several.
- `.options(impl IntoIterator<Item = ArcPickerOption>)`: Adds choices in their order along the arc. Their values must be unique.
- `.value(impl Into<SharedString>)`: The picked value, for keeping it yourself. Pair it with `on_change`.
- `.default_value(impl Into<SharedString>)`: The value picked at first, instead of the first one that isn't disabled.
- `.on_change(impl Fn(&SharedString, &mut Window, &mut App))`: Called for each choice that passes the brackets, also in the middle of a drag or flick.
- `.side(ArcPickerSide)`: Which way the arc bows, and so whether it turns up and down or sideways. `ArcPickerSide::Right` by default.
- `.radius(impl Into<Pixels>)`: The radius of the arc in pixels, 280 by default and at least 120. A larger one curves less.
- `.item_height(impl Into<Pixels>)`: The least space from one choice to the next, 48 by default. Sideways arcs also make room for the widest label.
- `.visible_count(usize)`: How many choices show, 7 by default.
- `.disabled(bool)`: Fades it, and ignores drags, scrolling, clicks and keys.
- `.aria_label(impl Into<SharedString>)`: Names the picker for assistive technology. "Choose an option" by default.
- `.instructions(impl Into<SharedString>)`: Tells assistive technology how to use it, for translations.
- `.empty_label(impl Into<SharedString>)`: Shown when there are no options. "No options" by default.

**`ArcPickerOption`** One choice of an `ArcPicker`.

- `ArcPickerOption::new(value: impl Into<SharedString>, label: impl Into<SharedString>)`: `value` must be unique.
- `.disabled(bool)`: Fades it. The arc turns past it without picking it.

**`ArcPickerSide`** The side an `ArcPicker` bows toward. `Top` and `Bottom` scroll sideways.

- `Top`: Choices go sideways, the middle one highest.
- `Bottom`: Choices go sideways, the middle one lowest.
- `Left`: Choices go downwards and end at the arc, the middle one furthest left.
- `Right` (default): Choices go downwards and start at the arc, the middle one furthest right.

</details>

## Aspect Ratio

Keeps its content in a ratio of width to height.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/aspect-ratio.still.webp" width="640" alt="Aspect Ratio, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/aspect-ratio.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/aspect-ratio.webp) · `beui::aspect_ratio` · feature `aspect-ratio` · difference 1.28, at worst 3.08

```rust
use beui::{
    aspect_ratio::{AspectRatio, AspectRatioImage},
    prelude::*,
};
AspectRatio::new("cover")
    .ratio(16. / 9.)
    .rounded(px(16.))
    .image(AspectRatioImage::new("cabin.jpg", 1000., 667.).alt("A lakeside cabin"));
```

<details><summary>All options</summary>

**`AspectRatio`** A box as wide as its container, or as its `max_w`, and as high as its ratio asks for. A new
ratio or size springs from the old shape to the new one, also when it interrupts another.

Children are laid out over the box and cut to its rounded corners. They stretch while it
morphs; a picture passed to `image` keeps its proportions.

Takes GPUI's style methods and children.

- `AspectRatio::new(id: impl Into<ElementId>)`: Starts as an empty square as wide as its parent. `id` must be unique among its siblings.
- `.ratio(f32)`: Width divided by height. 1 by default, and in place of anything that isn't a positive number.
- `.animated(bool)`: Whether changes of shape are animated. They are by default, except with reduced motion.
- `.image(AspectRatioImage)`: A picture that covers the box, under the children.

**`AspectRatioImage`** The picture of an `AspectRatio`. It covers the box, centred, and scales evenly while the box
changes shape.

Takes GPUI's style methods.

- `AspectRatioImage::new(source: impl Into<ImageSource>, width: f32, height: f32)`: `width` and `height` are those of the picture itself, so that it can be placed before it has loaded.
- `.alt(impl Into<SharedString>)`: Describes the picture for screen readers. Leave it out if it is decorative.

</details>

## Before After Slider

Two pictures with a divider to drag.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/before-after-slider.still.webp" width="640" alt="Before After Slider, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/before-after-slider.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/before-after-slider.webp) · `beui::before_after_slider` · feature `before-after-slider` · difference 1.38, at worst 1.44

```rust
use beui::{before_after_slider::BeforeAfterSlider, prelude::*};
BeforeAfterSlider::new("edit")
    .before(gpui::img("raw.jpg").size_full())
    .after(gpui::img("graded.jpg").size_full())
    .on_change(|percent, _, _| println!("{percent}% before"));
```

<details><summary>All options</summary>

**`BeforeAfterSlider`** Compares two images, or any two layers, with a divider between them. Drag the handle or
anywhere on the frame, press to glide it there, or use the arrow, page, Home and End keys.

It is as wide as its parent and three to two. Give both layers its full size.

Takes GPUI's style methods.

- `BeforeAfterSlider::new(id: impl Into<ElementId>)`: Starts with the divider in the middle and both layers empty. `id` must be unique among its siblings.
- `.before(impl IntoElement)`: Shown left of the divider.
- `.after(impl IntoElement)`: Shown right of the divider.
- `.value(f32)`: The divider's position in percent of the width. Makes it controlled.
- `.default_value(f32)`: Where the divider starts, 50 by default.
- `.on_change(impl Fn(f32, &mut Window, &mut App))`: Called with the new position in percent when the user moves the divider.
- `.show_labels(bool)`: Whether to name the layers in the top corners, as it does by default.
- `.hint(bool)`: Whether to sweep the divider once when it first scrolls into view, as it does by default.
- `.disabled(bool)`: Locks the divider in place.
- `.before_label(impl Into<SharedString>)`: Text in the top left corner, "Before" by default. It fades out as the divider comes near.
- `.after_label(impl Into<SharedString>)`: Text in the top right corner, "After" by default. It fades out as the divider comes near.
- `.aria_label(impl Into<SharedString>)`: Names the divider for screen readers, "Before and after comparison" by default.
- `.value_text(impl Fn(i32) -> SharedString)`: How assistive technology says a position, "50% before" by default.
- `.track_focus(&FocusHandle)`: Uses this handle instead of one of its own, to focus the divider from code.

</details>

## Bookshelf

Books whose spines open to their covers.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/bookshelf.still.webp" width="640" alt="Bookshelf, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/bookshelf.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/bookshelf.webp) · `beui::bookshelf` · feature `bookshelf` · difference 0.34, at worst 0.48

```rust
use beui::{
    bookshelf::{Bookshelf, BookshelfBook},
    prelude::*,
};
Bookshelf::new("shelf")
    .default_value("walden")
    .book(BookshelfBook::new("walden", "Walden", rgb(0x5b6248)).author("Henry David Thoreau"))
    .book(BookshelfBook::new("the-prince", "The Prince", rgb(0xd9a93f)).thickness(30.));
```

<details><summary>All options</summary>

**`Bookshelf`** A shelf of book spines. Pressing one pulls the book out and turns it to show its cover, while
the others make room.

Arrow keys, Home and End move along the shelf, and take the open book along; Escape puts it
back. The shelf gets smaller to fit its width, and one with an open book that still doesn't fit
can be dragged or scrolled sideways.

Takes GPUI's style methods.

- `Bookshelf::new(id: impl Into<ElementId>)`: Starts empty. `id` must be unique among its siblings.
- `.book(BookshelfBook)`: Adds a book at the right end of the shelf.
- `.books(impl IntoIterator<Item = BookshelfBook>)`: Adds books at the right end of the shelf, from left to right.
- `.value(Option<impl Into<SharedString>>)`: The id of the open book, or `None`, for keeping it yourself. Pair it with `on_change`.
- `.default_value(impl Into<SharedString>)`: The book that is open at first.
- `.on_change(impl Fn(Option<&SharedString>, &mut Window, &mut App))`: Called with the id of the book that opened, or `None` when one was put back.
- `.height(impl Into<Pixels>)`: Height of the books in pixels. 300 by default.
- `.cover_ratio(f32)`: Width of the covers as a fraction of their height. 0.68 by default.
- `.gap(impl Into<Pixels>)`: Pixels between closed books. 3 by default.
- `.open_gap(impl Into<Pixels>)`: Pixels on each side of the open book. 16 by default.
- `.tilt(bool)`: Whether the open cover leans toward the mouse. It does by default, but not with reduced motion.
- `.sound(bool)`: Plays a slide as a book comes out or goes back, and a soft tap as the mouse runs along the spines.
- `.aria_label(impl Into<SharedString>)`: Names the shelf for assistive technology. "Bookshelf" by default.
- `.book_name(fn(&str, Option<&str>) -> SharedString)`: Makes a book's accessible name from its title and author. "Walden by Henry David Thoreau" by default.

**`BookshelfBook`** A book of a `Bookshelf`.

- `BookshelfBook::new(id: impl Into<SharedString>, title: impl Into<SharedString>, color: impl Into<Hsla>)`: `id` is the book's name in `Bookshelf::value`, and must be unique on its shelf. `color` is that of the cloth.
- `.author(impl Into<SharedString>)`: Printed on the spine and cover, and part of the book's accessible name.
- `.text_color(impl Into<Hsla>)`: The color of the print. Black or white by default, whichever reads better on the cloth.
- `.cover_image(impl Into<ImageSource>)`: The front cover. Without one, the title and author are printed on it.
- `.thickness(impl Into<Pixels>)`: Width of the spine in pixels. 40 by default.

</details>

## Bottom Sheet

A sheet from the bottom edge that is dragged to its heights.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/bottom-sheet.still.webp" width="640" alt="Bottom Sheet, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/bottom-sheet.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/bottom-sheet.webp) · `beui::bottom_sheet` · feature `bottom-sheet` · difference 0.03, at worst 2.66

```rust
use beui::button::Button;
use beui::{bottom_sheet::BottomSheet, prelude::*};
BottomSheet::new("actions")
    .title("Quick actions")
    .snap_points([0.4, 0.85])
    .trigger(|sheet, _, _| {
        let sheet = sheet.clone();
        Button::new("open")
            .label("Actions")
            .on_click(move |_, window, cx| sheet.toggle(window, cx))
    })
    .child(text("Share"));
```

> Checkbox, Bottom Sheet, Task Check, Stateful Button and Bounce Sidebar leave out one beUI bug each. The mark stays blurred after a quick re-check; the sheet sticks when its handle is pressed as it opens; every task row has two tab stops; the label is cut off until the font has loaded; the dot starts at the top of the list for a frame.

> Bottom Sheet selects no text while its handle is dragged. beUI selects the sheet's text during a fast drag down, because its handle allows selection.

<details><summary>All options</summary>

**`BottomSheet`** A sheet that slides up from the bottom of the window, over a scrim that blurs the page.

Dragging its handle, or flinging it, moves it between its snap points and dismisses it below
the lowest. It covers the window wherever it is rendered, and only its trigger takes space
there. Children scroll under the title. Focus moves into the sheet as it opens, stays there,
and returns as it closes.

To keep whether it is open yourself, pass `open`, also while that is `false`, so
that it can slide out.

Takes GPUI's style methods and children.

- `BottomSheet::new(id: impl Into<ElementId>)`: Starts closed and without a title. `id` must be unique among its siblings.
- `.open(bool)`: Makes it controlled: it shows exactly while this is `true`.
- `.default_open(bool)`: Whether it is open at first.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when it opens or closes, or asks to when controlled.
- `.trigger(impl FnOnce(&ModalHandle, &mut Window, &mut App) -> E) where E: IntoElement`: What opens it, which stays in the page. One that the app opens needs none.
- `.content(impl FnOnce(&ModalHandle, &mut Window, &mut App) -> E) where E: IntoElement`: Something in it that can close it, after the children. Only built while it shows.
- `.snap_points(impl IntoIterator<Item = P>) where P: Into<SnapPoint>`: The heights the sheet can rest at, from low to high. Half and 92% of the window by default.
- `.default_snap(usize)`: Which snap point the sheet opens at. The first by default.
- `.dismiss_threshold(impl Into<Pixels>)`: How many pixels down a drag has to go to dismiss the sheet. 120 by default.
- `.title(impl Into<SharedString>)`: Heading at the top of the sheet, also its accessible name.
- `.description(impl Into<SharedString>)`: Text under the title, also the sheet's accessible description.
- `.aria_label(impl Into<SharedString>)`: Names a sheet that has no title. "Bottom sheet" by default.
- `.close_label(impl Into<SharedString>)`: Names the scrim for assistive technology. "Close bottom sheet" by default.

**`ModalHandle`** Opens and closes a modal, for its trigger and its content.

- `.is_open() -> bool`: Whether it is open in this frame.
- `.set_open(open: bool, window: &mut Window, cx: &mut App)`: Opens or closes it. A controlled modal asks the app to.
- `.toggle(window: &mut Window, cx: &mut App)`: Closes it if it is open, and opens it otherwise.
- `.close(window: &mut Window, cx: &mut App)`: Closes it, as `set_open` with `false`.

**`SnapPoint`** How tall a sheet is.

Made from `f32` with `.into()`.

- `Fraction(f32)`: A share of the window's height, from 0 to 1.
- `Auto`: As tall as its content, up to 92% of the window.

</details>

## Bounce Sidebar

A plain list of destinations with a dot that jumps between them.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/bounce-sidebar.still.webp" width="640" alt="Bounce Sidebar, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/bounce-sidebar.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/bounce-sidebar.webp) · `beui::bounce_sidebar` · feature `bounce-sidebar` · difference 0.01, at worst 0.02

```rust
use beui::{
    bounce_sidebar::{BounceSidebar, BounceSidebarItem},
    prelude::*,
};
BounceSidebar::new("sections")
    .item(BounceSidebarItem::new("overview", "Overview"))
    .item(BounceSidebarItem::new("motion", "Motion"))
    .on_change(|value, _, _| println!("now {value}"))
    .w(px(208.));
```

> Checkbox, Bottom Sheet, Task Check, Stateful Button and Bounce Sidebar leave out one beUI bug each. The mark stays blurred after a quick re-check; the sheet sticks when its handle is pressed as it opens; every task row has two tab stops; the label is cut off until the font has loaded; the dot starts at the top of the list for a frame.

<details><summary>All options</summary>

**`BounceSidebar`** A list of destinations with a dot by the active one. The dot hops to the next in a curve, away
from the labels.

Takes GPUI's style methods.

- `BounceSidebar::new(id: impl Into<ElementId>)`: Starts empty, and then with the first item active. `id` must be unique among its siblings.
- `.item(BounceSidebarItem)`: Adds a destination below the others. Its id must be unique in the sidebar.
- `.items(impl IntoIterator<Item = BounceSidebarItem>)`: Adds destinations below the others, from top to bottom.
- `.value(impl Into<SharedString>)`: The id of the active item. The caller changes it, usually from `on_change`.
- `.default_value(impl Into<SharedString>)`: The item to start on when the sidebar keeps its own value. The first by default.
- `.aria_label(impl Into<SharedString>)`: Names the list for screen readers, "Sidebar navigation" by default.
- `.on_change(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the id of an item that is picked, also of the active one.

**`BounceSidebarItem`** One destination of a `BounceSidebar`.

- `BounceSidebarItem::new(id: impl Into<SharedString>, label: impl Into<SharedString>)`: `id` is the sidebar's value while this is the active item.
- `.href(impl Into<SharedString>)`: Makes it a link, which also opens this address in the system's browser.
- `.icon(impl IntoElement)`: Shown before the label.
- `.disabled(bool)`: Fades it, and takes no presses and no focus from Tab.

</details>

## Bouncy Accordion

Rows of which one is open.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/bouncy-accordion.still.webp" width="640" alt="Bouncy Accordion, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/bouncy-accordion.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/bouncy-accordion.webp) · `beui::bouncy_accordion` · feature `bouncy-accordion` · difference 0.03, at worst 0.05

```rust
use beui::{bouncy_accordion::*, prelude::*};
BouncyAccordion::new("faq")
    .item(BouncyAccordionItem::new("price", "What does it cost?").description(text("Nothing.")))
    .item(
        BouncyAccordionItem::new("where", "Where does it run?").description(text("Anywhere.")),
    )
    .default_value("price");
```

<details><summary>All options</summary>

**`BouncyAccordion`** Rows of which one at a time is open and parts from the others.

Takes GPUI's style methods.

- `BouncyAccordion::new(id: impl Into<ElementId>)`: Starts without rows and with none open. Which row is open is kept under `id`, so it must be unique among its siblings.
- `.item(BouncyAccordionItem)`: Adds one row at the bottom. For a whole list use `items`.
- `.items(impl IntoIterator<Item = BouncyAccordionItem>)`: Adds rows at the bottom, after those that are already there.
- `.value(Option<impl Into<SharedString>>)`: Controls which row is open, by its id. Without it the component keeps track itself.
- `.default_value(impl Into<SharedString>)`: The row that is open at first, when uncontrolled.
- `.collapsible(bool)`: Whether a click on the open row closes it. On by default.
- `.on_change(impl Fn(Option<&SharedString>, &mut Window, &mut App))`: Called with the id of the row that opens, or `None` when the open one closes.

**`BouncyAccordionItem`** A row of a `BouncyAccordion`.

- `BouncyAccordionItem::new(id: impl Into<SharedString>, title: impl Into<SharedString>)`: `id` is the accordion's value while this row is open, and unique in it. The title is cut off with an ellipsis when it is too long.
- `.title(impl IntoElement)`: Shows this in place of the title's text, for a badge or an icon in it. The text still names the row for assistive technology.
- `.description(impl IntoElement)`: What the row shows when it opens.
- `.icon(impl IntoElement)`: Shown before the title.
- `.disabled(bool)`: Dims the row and stops it from opening.

</details>

## Button

The standard button, with variants for links, loading states, a pull towards the pointer and a metal look.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/button.still.webp" width="640" alt="Button, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/button.webp) · `beui::button` · feature `button` · difference 0.29, at worst 0.36

```rust
use beui::{button::Button, prelude::*};
Button::new("continue")
    .label("Continue")
    .child(lucide::ARROW_RIGHT)
    .on_click(|_, _, _| println!("on we go"));
```

> Checkbox, Bottom Sheet, Task Check, Stateful Button and Bounce Sidebar leave out one beUI bug each. The mark stays blurred after a quick re-check; the sheet sticks when its handle is pressed as it opens; every task row has two tab stops; the label is cut off until the font has loaded; the dot starts at the top of the list for a frame.

> Slide Action Button stops under the pointer when its thumb is caught on the way back. In Chrome the thumb slides on although motion asks it to stop.

<details><summary>All options</summary>

**`Button`** A pill button that shrinks slightly while pressed.

Labels and icons stand side by side in the order they are added. It is as wide as they are in a
flex row, and as wide as its parent in a plain `div()`.

Takes GPUI's style methods and children.

- `Button::new(id: impl Into<ElementId>)`: `id` is unique among its siblings.
- `.label(impl Into<SharedString>)`: Adds a text child, and names the button for assistive technology.
- `.aria_label(impl Into<SharedString>)`: Names a button that has no text, such as one with only an icon.
- `.variant(ButtonVariant)`: How much it stands out, `ButtonVariant::Primary` by default.
- `.size(ButtonSize)`: Height, padding and text size, `ButtonSize::Md` by default.
- `.press_scale(f32)`: Scale while pressed. 0.97 by default: subtle, so the press reads as feedback, not a squash.
- `.ripple(bool)`: Spawns a ripple from the press point.
- `.sound(bool)`: Plays a soft press sound.
- `.disabled(bool)`: Fades it, and takes no presses and no focus from Tab. It keeps a focus it has, for when it is enabled again.
- `.aria_disabled(bool)`: Fades it and ignores clicks, but leaves it in the Tab order with its focus: for a button that can't be used for a moment, such as one that is turned off by its own click.
- `.busy(bool)`: For a button whose work is under way and that takes nothing until it is done: dims it a little, tells assistive technology and ignores clicks. It doesn't respond to the pointer, and keeps its focus. A `StatefulButton` shows the work itself.
- `.toggled(bool)`: Makes it a toggle for assistive technology, and says whether it is on: `aria-pressed`.
- `.opens(what: HasPopup, open: bool)`: Tells assistive technology what it opens, and whether that is open: `aria-haspopup` and `aria-expanded`.
- `.track_focus(&FocusHandle)`: Uses this handle instead of one of its own, to focus the button from code.
- `.on_click(impl Fn(&ClickEvent, &mut Window, &mut App))`: Called for a click, and for Enter or Space while it has focus.

**`ButtonLink`** A link that looks and presses like a `Button`.

```rust
use beui::{button::ButtonLink, prelude::*};
ButtonLink::new("docs", "https://beui.dev").label("Read the docs");
```

Takes GPUI's style methods and children.

- `ButtonLink::new(id: impl Into<ElementId>, href: impl Into<SharedString>)`: `href` opens in the system's browser when the link is clicked.
- `.on_click(impl Fn(&ClickEvent, &mut Window, &mut App))`: Called instead of opening the address, for links inside the app.
- `.label(impl Into<SharedString>)`: Adds a text child, and names the button for assistive technology.
- `.aria_label(impl Into<SharedString>)`: Names a button that has no text, such as one with only an icon.
- `.variant(ButtonVariant)`: How much it stands out, `ButtonVariant::Primary` by default.
- `.size(ButtonSize)`: Height, padding and text size, `ButtonSize::Md` by default.
- `.press_scale(f32)`: Scale while pressed. 0.97 by default: subtle, so the press reads as feedback, not a squash.
- `.track_focus(&FocusHandle)`: Uses this handle instead of one of its own, to focus the button from code.

**`MagneticButton`** A `Button` that leans towards the pointer.

```rust
use beui::{button::MagneticButton, prelude::*};
MagneticButton::new("start")
    .label("Get started")
    .strength(0.35);
```

Takes GPUI's style methods and children.

- `MagneticButton::new(id: impl Into<ElementId>)`: A primary button without a label. `id` must be unique among its siblings.
- `.strength(f32)`: How far it follows, as a fraction of the pointer's distance from its centre. 0.25 by default.
- `.label(impl Into<SharedString>)`: Adds a text child, and names the button for assistive technology.
- `.aria_label(impl Into<SharedString>)`: Names a button that has no text, such as one with only an icon.
- `.variant(ButtonVariant)`: How much it stands out, `ButtonVariant::Primary` by default.
- `.size(ButtonSize)`: Height, padding and text size, `ButtonSize::Md` by default.
- `.press_scale(f32)`: Scale while pressed. 0.97 by default: subtle, so the press reads as feedback, not a squash.
- `.ripple(bool)`: Spawns a ripple from the press point.
- `.sound(bool)`: Plays a soft press sound.
- `.disabled(bool)`: Fades it, and takes no presses and no focus from Tab. It keeps a focus it has, for when it is enabled again.
- `.aria_disabled(bool)`: Fades it and ignores clicks, but leaves it in the Tab order with its focus: for a button that can't be used for a moment, such as one that is turned off by its own click.
- `.toggled(bool)`: Makes it a toggle for assistive technology, and says whether it is on: `aria-pressed`.
- `.track_focus(&FocusHandle)`: Uses this handle instead of one of its own, to focus the button from code.
- `.on_click(impl Fn(&ClickEvent, &mut Window, &mut App))`: Called for a click, and for Enter or Space while it has focus.

**`MetallicButton`** A `Button` with a rim of drifting chrome, which a reflection crosses on hover. Always a pill.

```rust
use beui::{button::MetallicButton, prelude::*};
MetallicButton::new("continue")
    .label("Continue")
    .child(lucide::ARROW_UP_RIGHT);
```

Takes GPUI's style methods and children.

- `MetallicButton::new(id: impl Into<ElementId>)`: A button without a label. `id` must be unique among its siblings.
- `.label(impl Into<SharedString>)`: Adds a text child, and names the button for assistive technology.
- `.paused(bool)`: Stops the reflections and keeps the rim.
- `.aria_label(impl Into<SharedString>)`: Names a button that has no text, such as one with only an icon.
- `.size(ButtonSize)`: Height, padding and text size, `ButtonSize::Md` by default.
- `.press_scale(f32)`: Scale while pressed. 0.97 by default: subtle, so the press reads as feedback, not a squash.
- `.sound(bool)`: Plays a soft press sound.
- `.disabled(bool)`: Fades it, and takes no presses and no focus from Tab. It keeps a focus it has, for when it is enabled again.
- `.aria_disabled(bool)`: Fades it and ignores clicks, but leaves it in the Tab order with its focus: for a button that can't be used for a moment, such as one that is turned off by its own click.
- `.toggled(bool)`: Makes it a toggle for assistive technology, and says whether it is on: `aria-pressed`.
- `.track_focus(&FocusHandle)`: Uses this handle instead of one of its own, to focus the button from code.
- `.on_click(impl Fn(&ClickEvent, &mut Window, &mut App))`: Called for a click, and for Enter or Space while it has focus.

**`StatefulButton`** A `Button` that shows the progress of what it started: its label rolls over letter by letter
and an icon joins in as `state` changes. Labels are plain text here, where
beUI's can be any element.

```rust
use beui::{
    button::{ButtonState, StatefulButton},
    prelude::*,
};
let state = ButtonState::Idle;
StatefulButton::new("save")
    .state(state)
    .label("Save changes")
    .loading_text("Saving")
    .success_text("Saved")
    .icon(lucide::ARROW_RIGHT);
```

Takes GPUI's style methods.

- `StatefulButton::new(id: impl Into<ElementId>)`: An idle button without a label. `id` must be unique among its siblings.
- `.state(ButtonState)`: What to show. `ButtonState::Idle` by default.
- `.label(impl Into<SharedString>)`: The text while idle.
- `.loading_text(impl Into<SharedString>)`: The text while loading, "Loading" by default.
- `.success_text(impl Into<SharedString>)`: The text after a success, "Done" by default.
- `.error_text(impl Into<SharedString>)`: The text after an error, "Try again" by default.
- `.icon(impl IntoElement)`: Follows the label while idle.
- `.aria_label(impl Into<SharedString>)`: Names a button that has no text, such as one with only an icon.
- `.variant(ButtonVariant)`: How much it stands out, `ButtonVariant::Primary` by default.
- `.size(ButtonSize)`: Height, padding and text size, `ButtonSize::Md` by default.
- `.press_scale(f32)`: Scale while pressed. 0.97 by default: subtle, so the press reads as feedback, not a squash.
- `.ripple(bool)`: Spawns a ripple from the press point.
- `.sound(bool)`: Plays a soft press sound.
- `.disabled(bool)`: Fades it, and takes no presses and no focus from Tab. It keeps a focus it has, for when it is enabled again.
- `.aria_disabled(bool)`: Fades it and ignores clicks, but leaves it in the Tab order with its focus: for a button that can't be used for a moment, such as one that is turned off by its own click.
- `.toggled(bool)`: Makes it a toggle for assistive technology, and says whether it is on: `aria-pressed`.
- `.track_focus(&FocusHandle)`: Uses this handle instead of one of its own, to focus the button from code.
- `.on_click(impl Fn(&ClickEvent, &mut Window, &mut App))`: Called for a click, and for Enter or Space while it has focus.

**`ButtonState`** What a `StatefulButton` is doing.

- `Idle` (default): Shows the label, followed by the icon if there is one.
- `Loading`: Shows a spinner before the loading text, and disables the button.
- `Success`: Shows a check before the success text. The button takes clicks again, and stays like this until you set another state.
- `Error`: Shows a cross before the error text. The button takes clicks again, so that the user can retry.

**`ButtonVariant`** Visual style.

- `Primary` (default): Filled with the primary color.
- `Secondary`: A bordered card.
- `Ghost`: Only its text, until it is hovered.
- `Outline`: A border around nothing, until it is hovered.

**`ButtonSize`** Height, padding and text size.

- `Sm`: 32px high.
- `Md` (default): 40px high.
- `Lg`: 48px high.
- `Icon`: A 32px circle for a single icon.

</details>

## Card

A surface with header, content and footer, which can be selected.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/card.still.webp" width="640" alt="Card, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/card.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/card.webp) · `beui::card` · feature `card` · difference 0.35, at worst 0.49

```rust
use beui::{
    card::{Card, CardContent, CardFooter, CardHeader},
    prelude::*,
};
let confirm = div();
Card::new("order")
    .child(
        CardHeader::new()
            .title("Review order")
            .description("Check the details."),
    )
    .child(CardContent::new().child(text("Team plan, 12 seats")))
    .child(CardFooter::new().child(confirm));
```

<details><summary>All options</summary>

**`Card`** A surface that groups a `CardHeader`, a `CardContent` and a `CardFooter`. All are
optional, and other children span its full width. With `overflow_hidden()` it clips them to its
rounded corners.

Takes GPUI's style methods and children.

- `Card::new(id: impl Into<ElementId>)`: An empty, outlined card. Hover, press and focus are kept under `id`, so it must be unique among its siblings.
- `.variant(CardVariant)`: Whether it has a border or a tint, `CardVariant::Outlined` by default.
- `.size(CardSize)`: How much space there is in the card and between its parts, `CardSize::Default` by default. The parts inside follow it by themselves.
- `.interactive(bool)`: Adds hover, press and keyboard focus feedback, for a card that is one target as a whole. Visual only: put the control that owns it inside, in a `card_target`.
- `.selected(bool)`: Outlines the card as chosen. Visual only: the control inside carries the state.

**`CardTarget`** Made by `card_target`.

**`CardHeader`** A card's title and description, with an optional action at the top right.

Takes GPUI's style methods and children.

- `CardHeader::new()`: Starts empty; add a title, a description and an action. Its side padding is that of the `Card` around it, 24px outside of one.
- `.title(impl Into<SharedString>)`: Adds a `CardTitle`. Add that as a child instead to style it or make it a heading.
- `.description(impl Into<SharedString>)`: Adds a `CardDescription`.
- `.action(impl IntoElement)`: Sits beside the title and description, at the top right.

**`CardTitle`** The title in a `CardHeader`. Children, such as a badge, follow the text in its row.

Takes GPUI's style methods and children.

- `CardTitle::new(title: impl Into<SharedString>)`: 16px text in medium weight that wraps. A screen reader reads it as plain text unless `heading` is set.
- `.icon(impl IntoElement)`: Goes before the text.
- `.heading(usize)`: Makes it a heading of this level, 1 to 6, for a card that starts a section.

**`CardDescription`** The muted text under a `CardTitle`.

Takes GPUI's style methods.

- `CardDescription::new(description: impl Into<SharedString>)`: 14px muted text that wraps. For parts in bold or in another color use `rich`.
- `CardDescription::rich(description: Text)`: Text with emphasized parts, from `rich_text`. A screen reader reads it if it has an `id`.

**`CardContent`** The body of a `Card`, in small text.

Takes GPUI's style methods and children.

- `CardContent::new()`: Starts empty; add children. Its side padding is that of the `Card` around it, 24px outside of one.

**`CardFooter`** A row at the end of a `Card`, for its buttons.

Takes GPUI's style methods and children.

- `CardFooter::new()`: Starts empty; add children. Its side padding is that of the `Card` around it, 24px outside of one.

**`AboveCardTarget`** Made by `above_card_target`.

- `card_target(control: impl IntoElement + Styled) -> CardTarget`: Stretches the control that owns an `interactive` card, such as its checkbox or radio, so that hovering and clicking the card anywhere does so to the control. The control stays where it is.
- `above_card_target(control: impl IntoElement) -> AboveCardTarget`: Keeps another control inside a card above the `card_target`, so that a click on it isn't also one on the target. Tab reaches it after the rest of the card.

**`CardVariant`** What sets a card apart from the page: a border or a tint.

- `Outlined` (default): A thin border on the page's background.
- `Muted`: A tinted surface without a border.

**`CardSize`** Spacing of a card and all its parts.

- `Default` (default): 24px of padding, and 24px between the parts.
- `Compact`: 16px of padding, and 16px between the parts.

</details>

## Center Morph Modal

A dialog in the middle of the window.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/center-morph-modal.still.webp" width="640" alt="Center Morph Modal, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/center-morph-modal.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/center-morph-modal.webp) · `beui::center_morph_modal` · feature `center-morph-modal` · difference 0.04, at worst 0.97

```rust
use beui::{center_morph_modal::CenterMorphModal, prelude::*};
CenterMorphModal::new("rename")
    .aria_label("Rename the project")
    .trigger(|modal, _, _| {
        let modal = modal.clone();
        div()
            .id("open")
            .role(gpui::Role::Button)
            .aria_label("Rename")
            .child(text("Rename"))
            .on_click(move |_, window, cx| modal.toggle(window, cx))
    })
    .content(|modal, _, _| {
        let modal = modal.clone();
        div().p_8().child(
            div()
                .id("done")
                .role(gpui::Role::Button)
                .aria_label("Done")
                .child(text("Done"))
                .on_click(move |_, window, cx| modal.close(window, cx)),
        )
    });
```

<details><summary>All options</summary>

**`CenterMorphModal`** A modal whose surface unfolds from its middle towards every edge, and folds back the same way.

It is drawn where its trigger is, but opens over the whole window. Escape, a press outside and
its close button close it. Tab stays inside, and focus goes back to where it was.

Takes GPUI's style methods.

- `CenterMorphModal::new(id: impl Into<ElementId>)`: Closed and empty at first; without a `trigger` it takes no space in the page. Whether it is open is kept under `id`, so it must be unique among its siblings.
- `.open(bool)`: Makes it controlled: it shows exactly while this is `true`.
- `.default_open(bool)`: Whether it is open at first.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when it opens or closes, or asks to when controlled.
- `.trigger(impl FnOnce(&ModalHandle, &mut Window, &mut App) -> E) where E: IntoElement`: What opens it, which stays in the page. A modal that the app opens needs none.
- `.content(impl FnOnce(&ModalHandle, &mut Window, &mut App) -> E) where E: IntoElement`: What is in it. Only built while it shows, which includes its way out.
- `.aria_label(impl Into<SharedString>)`: Names the modal for assistive technology.
- `.aria_description(impl Into<SharedString>)`: Says more about it than its name.
- `.dismissible(bool)`: Whether Escape and a press outside close it, as by default.
- `.close_button(bool)`: Whether there is a close button in the top right corner, as by default.
- `.labels(CenterMorphModalLabels)`: Replaces all texts.

**`ModalHandle`** Opens and closes a modal, for its trigger and its content.

- `.is_open() -> bool`: Whether it is open in this frame.
- `.set_open(open: bool, window: &mut Window, cx: &mut App)`: Opens or closes it. A controlled modal asks the app to.
- `.toggle(window: &mut Window, cx: &mut App)`: Closes it if it is open, and opens it otherwise.
- `.close(window: &mut Window, cx: &mut App)`: Closes it, as `set_open` with `false`.

**`CenterMorphModalLabels`** What a `CenterMorphModal` says, for translation.

- `close: SharedString`: Names the close button, and shows in its tooltip. "Close modal" by default.
- `dismiss: SharedString`: Names the area around the modal, which closes it. "Dismiss modal" by default.

</details>

## Checkbox

A box that is on, off or partly on.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/checkbox.still.webp" width="640" alt="Checkbox, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/checkbox.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/checkbox.webp) · `beui::checkbox` · feature `checkbox` · difference 0.15, at worst 0.15

```rust
use beui::{checkbox::Checkbox, prelude::*};
Checkbox::new("updates")
    .label("Email me product updates")
    .default_checked(true)
    .on_change(|checked, _, _| println!("updates: {checked}"));
```

> Checkbox, Bottom Sheet, Task Check, Stateful Button and Bounce Sidebar leave out one beUI bug each. The mark stays blurred after a quick re-check; the sheet sticks when its handle is pressed as it opens; every task row has two tab stops; the label is cut off until the font has loaded; the dot starts at the top of the list for a frame.

<details><summary>All options</summary>

**`Checkbox`** A checkbox whose mark draws itself. Clicking its label toggles it too.

It keeps its own state, starting from `default_checked`. Pass
`checked` to keep the state yourself.

beUI's `labels` are left out: they only title the drawing of the mark.

Takes GPUI's style methods.

- `Checkbox::new(id: impl Into<ElementId>)`: An unchecked box without a label. Its state is kept under `id`, so it must be unique among its siblings.
- `.checked(bool)`: Whether it is checked, for controlled use: it then only changes when you pass another value.
- `.default_checked(bool)`: Whether it starts checked when it keeps its own state.
- `.on_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when it is toggled, controlled or not.
- `.indeterminate(bool)`: Shows a dash, for a partly selected group. Announced as mixed.
- `.disabled(bool)`: Blocks toggling and dims the control.
- `.label(impl Into<SharedString>)`: Text beside the box, which also names it for assistive technology.
- `.description(impl Into<SharedString>)`: Supporting text under the label, announced after the name.
- `.aria_label(impl Into<SharedString>)`: Names a checkbox that has no visible label.
- `.aria_description(impl Into<SharedString>)`: Announces a message shown elsewhere, such as a form error, with the control.
- `.track_focus(&FocusHandle)`: Uses your focus handle, to focus the checkbox from code.

</details>

## Color Picker

Any color, with area, sliders, hex field and presets.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/color-picker.still.webp" width="640" alt="Color Picker, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/color-picker.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/color-picker.webp) · `beui::color_picker` · feature `color-picker` · difference 0.16, at worst 0.25

```rust
use beui::{color_picker::*, prelude::*};
ColorPicker::new("brand")
    .aria_label("Brand color")
    .default_value("#3478f6")
    .on_change(|hex, _, _| println!("{hex}"))
    .trigger(ColorPickerTrigger::new)
    .child(|picker| {
        ColorPickerContent::new(picker)
            .area(ColorPickerArea::new(picker))
            .child(ColorPickerHue::new(picker))
            .child(ColorPickerHexInput::new(picker))
    });
```

> Wheel Picker, Color Picker thumbs and presets show their focus. beUI hides it.

<details><summary>All options</summary>

**`ColorPicker`** A color picker put together from parts: an area for saturation and brightness, sliders for hue
and opacity, fields and presets. A loupe lifts off a thumb while it is dragged.

With a `trigger` the parts go in a `ColorPickerContent`, a panel that opens
under it, whose area grows out of the trigger's color chip. Without one they are laid out in
place. There is no eye dropper, because GPUI can't read the screen.

It keeps its own state, starting from `default_value`. Pass
`value` to keep the state yourself. Colors are hex strings.

Takes GPUI's style methods.

- `ColorPicker::new(id: impl Into<ElementId>)`: An empty picker at `#3478f6`; add its parts with `child`. The color is kept under `id`, so it must be unique among its siblings.
- `.value(impl Into<SharedString>)`: The color for controlled use, as `#rgb`, `#rrggbb` or `#rrggbbaa`.
- `.default_value(impl Into<SharedString>)`: The color it starts with when it keeps its own state. `#3478f6` by default.
- `.on_change(impl Fn(&SharedString, &mut Window, &mut App))`: Called with a lowercase hex on every change, also during a drag or while typing.
- `.on_commit(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the hex once a change is over: at the end of a drag, and after a key, a preset or an entry in a field.
- `.alpha(bool)`: Whether the color may be translucent. It may by default.
- `.open(bool)`: Whether the panel is open, for controlled use.
- `.default_open(bool)`: Whether the panel starts open when the picker keeps that itself.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called when the panel opens or closes, or asks to when you control it.
- `.disabled(bool)`: Dims the picker and stops its trigger and all its parts from being used. The color still shows.
- `.labels(ColorPickerLabels)`: Replaces what the parts say to assistive technology.
- `.aria_label(impl Into<SharedString>)`: Names the picker for assistive technology.
- `.trigger(impl FnOnce(&ColorPickerContext) -> E) where E: IntoElement`: The button that opens the panel: a `ColorPickerTrigger`, or something around one. No other element can open the panel or place it.
- `.child(impl FnOnce(&ColorPickerContext) -> E) where E: IntoElement`: Adds a part, or anything around some.

**`ColorPickerArea`** Picks saturation across and brightness up.

Drag it, or use the arrow, Page, Home and End keys. With Shift arrows go ten at a time.

Takes GPUI's style methods.

- `ColorPickerArea::new(picker: &ColorPickerContext)`: `picker` is what the closure of `ColorPicker::child` is given. The area is as wide as its parent and 160px high.
- `.aria_label(impl Into<SharedString>)`: Names the thumb for assistive technology.

**`ColorPickerChannels`** A number field for each channel, and one for the opacity in percent if the picker has that.
The up and down arrows nudge by one, with Shift by ten.

Takes GPUI's style methods.

- `ColorPickerChannels::new(picker: &ColorPickerContext)`: `picker` is what the closure of `ColorPicker::child` is given. Three fields side by side, and a fourth for the opacity if the picker has that.
- `.format(ColorPickerFormat)`: Which three channels there are, `ColorPickerFormat::Rgb` by default. It doesn't offer a switch: change this from a control of your own.

**`ColorPickerHexInput`** The color as hex, for typing. A whole entry applies at once, a short one on Enter or when the
focus leaves. What isn't a color shakes and goes back.

Takes GPUI's style methods.

- `ColorPickerHexInput::new(picker: &ColorPickerContext)`: `picker` is what the closure of `ColorPicker::child` is given. The field grows in a flex row and shows the hex in capitals after a fixed `#`.
- `.aria_label(impl Into<SharedString>)`: Names the field for assistive technology, `ColorPickerLabels::hex` by default.

**`ColorPickerSwatch`** The current color in a circle, over a checkerboard where it is translucent.

Takes GPUI's style methods.

- `ColorPickerSwatch::new(picker: &ColorPickerContext)`: `picker` is what the closure of `ColorPicker::child` is given. The circle is 36px wide, as high as the fields, and only shows the color.

**`ColorPickerContent`** The panel that a `ColorPickerTrigger` opens under itself. It closes on Escape and on a press
outside of it.

Its `area` grows out of the trigger's chip, and its children follow one after
another. `Styled` applies to the panel.

Takes GPUI's style methods and children.

- `ColorPickerContent::new(picker: &ColorPickerContext)`: `picker` is what the closure of `ColorPicker::child` is given. The panel is 288px wide and only shows while the picker has a `ColorPickerTrigger`, which it is placed by.
- `.align(Align)`: The edge of the trigger that the panel lines up with: its start by default, or its end.
- `.aria_label(impl Into<SharedString>)`: Names the panel for assistive technology, `ColorPickerLabels::dialog` by default.
- `.area(ColorPickerArea)`: Puts a `ColorPickerArea` at the top of the panel, which grows out of the trigger's chip. Added as a child it fades in like the rest.

**`ColorPickerTrigger`** Opens the panel. Shows the color and, unless it is given children, its hex.

Takes GPUI's style methods and children.

- `ColorPickerTrigger::new(picker: &ColorPickerContext)`: `picker` is what the closure of `ColorPicker::trigger` is given. Pass the function itself there: `.trigger(ColorPickerTrigger::new)`.
- `.aria_label(impl Into<SharedString>)`: Names the button for assistive technology. The hex by default.

**`ColorPickerPreset`** A color that is applied when it is pressed. The current one wears a ring.

Takes GPUI's style methods.

- `ColorPickerPreset::new(picker: &ColorPickerContext, hex: impl Into<SharedString>)`: `hex` is the color in any hex form, and must be unique among the presets.
- `.aria_label(impl Into<SharedString>)`: The color's name for assistive technology. The hex by default.

**`ColorPickerPresets`** Holds `ColorPickerPreset`s in a row that wraps.

Takes GPUI's style methods and children.

- `ColorPickerPresets::new(picker: &ColorPickerContext)`: An empty row; add a `ColorPickerPreset` for each color. `picker` is what the closure of `ColorPicker::child` is given.
- `.aria_label(impl Into<SharedString>)`: Names the group of presets for assistive technology. It has no name by default.

**`ColorPickerAlpha`** Picks the opacity. Renders nothing if the picker's colors are always opaque.

Drag it, or use the arrow, Page, Home and End keys. With Shift arrows go ten at a time.

Takes GPUI's style methods.

- `ColorPickerAlpha::new(picker: &ColorPickerContext)`: `picker` is what the closure of `ColorPicker::child` is given. The slider is as wide as its parent and 14px high.
- `.aria_label(impl Into<SharedString>)`: Names the slider for assistive technology.

**`ColorPickerHue`** Picks the hue.

Drag it, or use the arrow, Page, Home and End keys. With Shift arrows go ten at a time.

Takes GPUI's style methods.

- `ColorPickerHue::new(picker: &ColorPickerContext)`: `picker` is what the closure of `ColorPicker::child` is given. The slider is as wide as its parent and 14px high.
- `.aria_label(impl Into<SharedString>)`: Names the slider for assistive technology.

**`Hsva`** A color as the picker keeps it. Hue is 0 to 360, saturation and value 0 to 100, alpha 0 to 1.

- `h: f64`: Hue in degrees, from 0 to 360: 0 is red, 120 green and 240 blue.
- `s: f64`: Saturation in percent, from 0 for grey to 100.
- `v: f64`: Value, also called brightness, in percent, from 0 for black to 100.
- `a: f64`: Alpha, from 0 for clear to 1 for opaque. Not a percentage, unlike `s` and `v`.

**`Rgba`** Channels from 0 to 255, alpha from 0 to 1.

- `r: f64`: Red, from 0 to 255.
- `g: f64`: Green, from 0 to 255.
- `b: f64`: Blue, from 0 to 255.
- `a: f64`: Alpha, from 0 for clear to 1 for opaque.

**`ColorPickerContext`** The color of a `ColorPicker` and its settings, which its parts are made from. Use it for
parts of your own too.

- `.hex() -> SharedString`: The color as lowercase hex.
- `.rgba() -> Rgba`: The color as channels from 0 to 255, rounded to whole numbers. Its alpha is 1 if the picker's colors are always opaque.
- `.hsva() -> Hsva`: The color as the picker keeps it. Unlike RGB it still knows the hue of a grey and the saturation of black.
- `.alpha() -> bool`: Whether the color may be translucent.
- `.disabled() -> bool`: Whether the picker is disabled. Its own parts take no input then; one of yours has to check this. `set_color` doesn't.
- `.set_color(hex: &str, window: &mut Window, cx: &mut App)`: Applies a color in any hex form and reports it. Anything else is ignored.
- `format_hex(_: Rgba) -> SharedString`: Lowercase `#rrggbb`, or `#rrggbbaa` when the color is translucent.
- `hsva_to_rgba(_: Hsva) -> Rgba`: Converts a color to RGB, with the channels rounded to whole numbers.
- `parse_hex(input: &str) -> Option<Rgba>`: Reads `#rgb`, `#rgba`, `#rrggbb` and `#rrggbbaa`, with or without the `#`. `None` for anything else.
- `rgba_to_hsva(_: Rgba, previous: Option<Hsva>) -> Hsva`: Converts a color to HSV. `previous` keeps the hue of greys and the saturation of black, which RGB can't carry; without it they are 0.

**`ColorPickerFormat`** Which channels `ColorPickerChannels` edits.

- `Rgb` (default): Red, green and blue, from 0 to 255.
- `Hsl`: Hue from 0 to 360, saturation and lightness from 0 to 100. This is not the brightness of the area.

**`ColorPickerLabels`** What the picker says to assistive technology. `{saturation}`, `{brightness}` and `{value}`
stand for numbers.

- `dialog: SharedString`: Name of the panel for screen readers, "Color picker" by default. `ColorPickerContent::aria_label` wins over it.
- `area: SharedString`: Name of the area's thumb for screen readers, "Saturation and brightness" by default. `ColorPickerArea::aria_label` wins over it.
- `area_role: SharedString`: Describes the area's thumb, which moves two ways. "2D slider" by default.
- `area_value: SharedString`: What a screen reader reads as the area's value, "Saturation {saturation}%, brightness {brightness}%" by default.
- `hue: SharedString`: Name of the hue slider and of the H field for screen readers, "Hue" by default.
- `hue_value: SharedString`: What a screen reader reads as the hue slider's value, "{value} degrees" by default.
- `opacity: SharedString`: Name of the opacity slider for screen readers, "Opacity" by default.
- `opacity_value: SharedString`: What a screen reader reads as the opacity slider's value, "{value}%" by default.
- `hex: SharedString`: Name of the hex field for screen readers, "Hex color" by default. `ColorPickerHexInput::aria_label` wins over it.
- `saturation: SharedString`: Name of the S field for screen readers, "Saturation" by default. The S under the field stays.
- `lightness: SharedString`: Name of the L field for screen readers, "Lightness" by default. The L under the field stays.
- `red: SharedString`: Name of the R field for screen readers, "Red" by default. The R under the field stays.
- `green: SharedString`: Name of the G field for screen readers, "Green" by default. The G under the field stays.
- `blue: SharedString`: Name of the B field for screen readers, "Blue" by default. The B under the field stays.
- `opacity_percent: SharedString`: Name of the A field for screen readers, "Opacity percent" by default. The A under the field stays.

</details>

## Combobox

One choice from a list with a search field.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/combobox.still.webp" width="640" alt="Combobox, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/combobox.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/combobox.webp) · `beui::combobox` · feature `combobox` · difference 0.02, at worst 0.24

```rust
use beui::{combobox::*, prelude::*};
Combobox::new("framework")
    .placeholder("Search frameworks…")
    .default_value("next")
    .on_change(|value, _, _| println!("{value}"))
    .entry(ComboboxItem::new("next").label("Next.js"))
    .entry(
        ComboboxGroup::new()
            .entry(ComboboxLabel::new("Others"))
            .entry(
                ComboboxItem::new("astro")
                    .label("Astro")
                    .keywords(["islands"]),
            ),
    );
```

<details><summary>All options</summary>

**`Combobox`** A text field that searches a list of options and shows the one that is selected.

The arrow keys move through the options while the field keeps the focus, Enter picks, Escape
closes. It is as wide as its parent. `Styled` applies to the field.

Takes GPUI's style methods.

- `Combobox::new(id: impl Into<ElementId>)`: An empty list with nothing selected. The selection and the search are kept under `id`, so it must be unique among its siblings.
- `.value(Option<impl Into<SharedString>>)`: The selected value, for controlled use.
- `.default_value(impl Into<SharedString>)`: The value to start with when it isn't controlled.
- `.on_change(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the value of the option that was picked.
- `.placeholder(impl Into<SharedString>)`: Shown in the field while it is empty. "Search…" by default.
- `.sound(bool)`: Plays a soft sweep as the list opens and closes, and a tick for a pick.
- `.entry(impl Into<ListEntry>)`: Adds an option, a group, a label or a separator.
- `.entries(impl IntoIterator<Item = impl Into<ListEntry>>)`: Adds many entries after those that are there, such as `values.map(ListItem::new)`.
- `.open(bool)`: Whether the list is open, for controlled use.
- `.default_open(bool)`: Whether the list starts open when that isn't controlled.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when the list opens or closes.
- `.query(impl Into<SharedString>)`: The search text, for controlled use.
- `.default_query(impl Into<SharedString>)`: The search text to start with when it isn't controlled.
- `.on_query_change(impl Fn(&str, &mut Window, &mut App))`: Called with the new search text when it changes, which it also does as the list closes and clears it.
- `.filter(impl Fn(&str, &str, &[&str]) -> bool)`: Says whether an option matches the search, from its value, the search text, and its label followed by its keywords. By default the letters of the search text have to appear in that order.
- `.disabled(bool)`: Dims the component and stops it from opening and changing.
- `.empty(impl Into<SharedString>)`: Shown when no option matches. "No options found." by default.
- `.aria_label(impl Into<SharedString>)`: Names the text field for assistive technology. "Search options" by default.
- `.list_label(impl Into<SharedString>)`: Names the list for assistive technology. "Options" by default.
- `.side(Side)`: The preferred side of the field, below by default. Only `Side::Top` and `Side::Bottom` are possible.
- `.align(Align)`: How a panel of another width than the field lines up with it.
- `.side_offset(impl Into<Pixels>)`: The gap between the field and the panel. 6px by default.
- `.avoid_collisions(bool)`: Whether the panel goes to the other side when it doesn't fit and there is more room. It does by default.
- `.panel_style(impl FnOnce(StyleRefinement) -> StyleRefinement)`: Styles the panel, which is as wide as the field by default and never narrower: `.panel_style(|panel| panel.w_72())`.

**`ComboboxEntry`** Anything that goes in the list: an option, a group, a label or a separator.

Made from `ListItem`, `ListLabel`, `ListSeparator`, `ListGroup` with `.into()`.

**`ComboboxGroup`** Entries that belong together, and that are hidden together when none of their options match.
The group's label comes first, wherever it was added.

- `ComboboxGroup::new()`: An empty group.
- `.entry(impl Into<ListEntry>)`: Adds an option, a label or a separator.
- `.entries(impl IntoIterator<Item = impl Into<ListEntry>>)`: Adds many entries after those that are there.

**`ComboboxItem`** An option. `Styled` applies to its row.

Takes GPUI's style methods.

- `ComboboxItem::new(value: impl Into<SharedString>)`: `value` is what gets selected, and has to be unique in the list.
- `.label(impl Into<SharedString>)`: The text of the row, of the search and of the field once it is selected. The value by default.
- `.content(impl FnOnce(&mut Window, &mut App) -> E) where E: IntoElement`: Draws the row's content instead of the label. Only called for rows in or near view, so a long list costs little.
- `.keywords(impl IntoIterator<Item = K>) where K: Into<SharedString>`: Other words that find this option.
- `.disabled(bool)`: Dims the option. The pointer and the keyboard pass over it.
- `.on_select(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the option's value when it is picked, before the selection changes.

**`ComboboxLabel`** A heading over some options.

Takes GPUI's style methods.

- `ComboboxLabel::new(text: impl Into<SharedString>)`: The words of the heading.

**`ComboboxSeparator`** A line between options.

Takes GPUI's style methods.

- `ComboboxSeparator::new()`: A line in the color of borders.

</details>

## Cylinder Carousel

A carousel on the inside of a cylinder.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/cylinder-carousel.still.webp" width="640" alt="Cylinder Carousel, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/cylinder-carousel.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/cylinder-carousel.webp) · `beui::cylinder_carousel` · feature `cylinder-carousel` · difference 0.12, at worst 0.14

```rust
use beui::{cylinder_carousel::CylinderCarousel, prelude::*};
CylinderCarousel::new("planets")
    .item_size(160.)
    .on_change(|index, _, _| println!("item {index} is in the center"))
    .child(div().size_full().rounded_full().bg(rgb(0xe11d48)))
    .child(div().size_full().rounded_full().bg(rgb(0x2563eb)));
```

> Cylinder Carousel shows its focus ring. beUI draws one but its own clip-path cuts it away, so keyboard users see nothing.

<details><summary>All options</summary>

**`CylinderCarousel`** A looping row of items that roll along the wall of a cylinder. Drag, scroll or press the left
and right arrow keys to roll it; a flick keeps rolling and settles on an item.

Each child is one item and is given a square box to fill.

Takes GPUI's style methods and children.

- `CylinderCarousel::new(id: impl Into<ElementId>)`: A carousel without items; each child becomes one. The place it has rolled to is kept under `id`, so it must be unique among its siblings.
- `.item_size(impl Into<Pixels>)`: The side of an item's box in pixels at full size, which it has at the carousel's edge. 200 by default. Items get smaller than this where the carousel is too narrow for them.
- `.visible_items(usize)`: How many items fit in the width. 5 by default.
- `.variant(CylinderCarouselVariant)`: Which side of the cylinder the items are on, `CylinderCarouselVariant::Concave` by default.
- `.min_scale(f32)`: Scale of the smallest item; the biggest has 1. 0.55 by default.
- `.drag_speed(f32)`: Items rolled per item width dragged. 1.5 by default: the wall outruns the pointer, which makes it feel light.
- `.arc(impl Into<Pixels>)`: How many pixels the row curves up or down between the center and the edges; 0 is a flat line. 35% of the item size by default.
- `.snap(bool)`: Whether it settles on an item. It does by default.
- `.auto_rotate(bool)`: Rolls on its own until interacted with, and pauses under the pointer. Out of sight it isn't drawn, and `on_change` waits until it is back.
- `.auto_rotate_speed(f32)`: Items per second for `auto_rotate`. 0.4 by default.
- `.default_value(usize)`: The item in the center at first.
- `.on_change(impl Fn(usize, &mut Window, &mut App))`: Called with an item's index when it reaches the center.
- `.height(impl Into<Pixels>)`: Height in pixels. That of an item by default.
- `.role_description(impl Into<SharedString>)`: What assistive technology calls this kind of thing. "carousel" by default.
- `.aria_label(impl Into<SharedString>)`: Names the carousel for assistive technology.
- `.track_focus(&FocusHandle)`: Uses your focus handle instead of one of its own, to focus the carousel from code.

**`CylinderCarouselVariant`** Which side of the cylinder the items are on.

- `Concave` (default): The inside: the center item is the smallest and lowest, and they grow toward the edges.
- `Convex`: The outside: the center item is the biggest and highest, and they shrink toward the edges.

</details>

## Date Range Picker

A date or a range of dates from a calendar.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/date-range-picker.still.webp" width="640" alt="Date Range Picker, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/date-range-picker.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/date-range-picker.webp) · `beui::date_range_picker` · feature `date-range-picker` · difference 0.18, at worst 0.39

```rust
use beui::date_range_picker::{DateRange, DateRangePicker};
use jiff::civil::{Weekday, date};

DateRangePicker::dropdown("stay")
    .default_value(DateRange::new(date(2027, 3, 1), date(2027, 3, 5)))
    .min(date(2027, 1, 1))
    .first_day_of_week(Weekday::Monday)
    .date_disabled(|date| date.weekday() == Weekday::Sunday)
    .on_change(|range, _, _| {
        if let Some(to) = range.and_then(|range| range.to) {
            println!("until {to}");
        }
    });
```

<details><summary>All options</summary>

**`DateRangePicker`** A calendar to pick a range of days, or with `single` one day.

The first click starts a range and the second one ends it, in either order. The buttons above
the dates go to the months around, or to any month and year.

It is a calendar in the page, or with `dropdown` a button that opens one. To
arrange either differently, give it a `trigger` and
`content` made of its parts.

It keeps its own state, starting from `default_value`. Pass
`value` to keep the state yourself.

`Styled` applies to the calendar, or to the panel of the popover.

Takes GPUI's style methods.

- `DateRangePicker::new(id: impl Into<ElementId>)`: A calendar in the page.
- `DateRangePicker::dropdown(id: impl Into<ElementId>)`: A button that shows the selection and opens the calendar.
- `.single(bool)`: Picks a single day. The ranges it takes stand for their first day, and those it reports have that day as both ends.
- `.value(Option<DateRange>)`: The selection, for controlled use: it then only changes when you pass another one.
- `.default_value(DateRange)`: The selection it starts with when it keeps its own state. None by default.
- `.on_change(impl Fn(Option<DateRange>, &mut Window, &mut App))`: Called with the new selection, or `None` when it is cleared, controlled or not. A range that has only been started has no last day.
- `.default_month(Date)`: Any date in the month that is shown first. By default the selection's, or today's.
- `.min(Date)`: The first date that can be picked.
- `.max(Date)`: The last date that can be picked.
- `.date_disabled(impl Fn(Date) -> bool)`: Whether a date can neither be picked nor be inside a range. Asked often, so it should be quick.
- `.first_day_of_week(Weekday)`: The day in the first column. `Weekday::Sunday` by default.
- `.preset(label: impl Into<SharedString>, range: DateRange)`: Adds a button below the dates that selects this range.
- `.presets(impl IntoIterator<Item = (impl Into<SharedString>, DateRange)>)`: Adds a button below the dates for each label and range, as `preset` does. The labels must differ.
- `.aria_label(impl Into<SharedString>)`: Names the calendar and its trigger for assistive technology.
- `.labels(DateRangePickerLabels)`: Replaces every text that isn't a date, for translation. For the dates themselves use `format`.
- `.format(impl Fn(Date, DateStyle) -> SharedString)`: Writes the dates in another language. They are in American English by default.
- `.disabled(bool)`: Stops everything in it from being used.
- `.auto_focus(bool)`: Whether a date takes the focus as the calendar appears. By default it does in a popover.
- `.show_summary(bool)`: Whether the first and the last date are shown above the calendar. By default they are unless it is in a popover, whose trigger shows them.
- `.open(bool)`: Whether the popover is open, for controlled use.
- `.default_open(bool)`: Whether the popover starts open when it isn't controlled.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called when the popover opens or closes, or asks to when controlled.
- `.close_on_select(bool)`: Closes the popover once a day, a whole range or a preset has been picked.
- `.side(Side)`: The side of the trigger the popover prefers: `Side::Bottom`, which is the default, or `Side::Top`.
- `.align(Align)`: The edge of the trigger the popover lines up with, `Align::Start` by default.
- `.trigger(impl FnOnce(&DateRangePickerHandle, &mut Window, &mut App) -> E) where E: IntoElement`: Puts the calendar in a popover that this opens: a `DateRangePickerTrigger`, or an element of your own that tracks the focus handle of `DateRangePickerHandle::popover`.
- `.content(impl FnOnce(&DateRangePickerHandle, &mut Window, &mut App) -> E) where E: IntoElement`: Takes the place of the calendar, in the popover or in the page. Usually a `DateRangePickerCalendar` with children.

**`DateRangePickerGrid`** The dates of a month in weeks, which slide when the month changes.

Tab reaches one date. The arrow keys move from there by days and weeks, Home and End within
the week, Page Up and Page Down by months and with Shift by years.

Takes GPUI's style methods.

- `DateRangePickerGrid::new(picker: &DateRangePickerHandle)`: `picker` is what the closure of `DateRangePicker::content` is given, whose selection and limits this part follows.

**`DateRangePickerCalendar`** The surface around the other parts. Without children it has all of them.

Takes GPUI's style methods and children.

- `DateRangePickerCalendar::new(picker: &DateRangePickerHandle)`: `picker` is what the closure of `DateRangePicker::content` is given. The surface is 320px wide, or as wide as its parent if that is less.
- `.show_summary(bool)`: Whether it starts with a `DateRangePickerSummary` when it has no children: as the picker says, unless set here.

**`DateRangePickerClear`** Selects nothing when pressed. It says "Clear" unless it has children.

Takes GPUI's style methods and children.

- `DateRangePickerClear::new(picker: &DateRangePickerHandle)`: `picker` is what the closure of `DateRangePicker::content` is given. The button is dimmed while nothing is selected.

**`DateRangePickerFooter`** What is under the dates. Without children it has the selection, the clear button and the
presets.

Takes GPUI's style methods and children.

- `DateRangePickerFooter::new(picker: &DateRangePickerHandle)`: `picker` is what the closure of `DateRangePicker::content` is given. Children take the place of everything it has by default.

**`DateRangePickerHeader`** The month and the year, which open lists to choose from, and the buttons beside them.

Takes GPUI's style methods.

- `DateRangePickerHeader::new(picker: &DateRangePickerHandle)`: `picker` is what the closure of `DateRangePicker::content` is given, whose selection and limits this part follows.

**`DateRangePickerPreset`** Selects a range when pressed.

Takes GPUI's style methods.

- `DateRangePickerPreset::new(picker: &DateRangePickerHandle, label: impl Into<SharedString>, range: DateRange)`: `label` has to be unique among the presets.
- `.disabled(bool)`: Dims it, which it also is while its range can't be picked.

**`DateRangePickerPresets`** A `DateRangePickerPreset` for each of the picker's presets.

Takes GPUI's style methods.

- `DateRangePickerPresets::new(picker: &DateRangePickerHandle)`: `picker` is what the closure of `DateRangePicker::content` is given, whose selection and limits this part follows.

**`DateRangePickerSelection`** How many days are selected, or which date to choose next. Nothing for a single date.

Takes GPUI's style methods.

- `DateRangePickerSelection::new(picker: &DateRangePickerHandle)`: `picker` is what the closure of `DateRangePicker::content` is given, whose selection and limits this part follows.

**`DateRangePickerSummary`** The first and the last date in a box.

Takes GPUI's style methods.

- `DateRangePickerSummary::new(picker: &DateRangePickerHandle)`: `picker` is what the closure of `DateRangePicker::content` is given, whose selection and limits this part follows.

**`DateRangePickerTrigger`** Shows what is selected and opens the calendar. When that changes its width, it grows or shrinks
to it.

`Styled` applies to the button. With children it shows those instead.

Takes GPUI's style methods and children.

- `DateRangePickerTrigger::new(picker: &DateRangePickerHandle)`: `picker` is what the closure of `DateRangePicker::trigger` is given. The button is 40px high and as wide as its text.
- `.placeholder(impl Into<SharedString>)`: What it says while nothing is selected.
- `.disabled(bool)`: Dims it and keeps it from opening the calendar. Disable the picker to stop its dates too.

**`DateRange`** The days from one date to another, both included, or only the first of them.

Dates belong to no time zone: 7 March is 7 March wherever the app runs.

- `from: Date`: The first day.
- `to: Option<Date>`: The last day. `None` while only the first one has been picked.
- `DateRange::new(a: Date, b: Date)`: The days between two dates, whichever comes first.
- `DateRange::starting(from: Date)`: A range whose last day hasn't been picked yet.
- `DateRange::day(date: Date)`: A single day.
- `.contains(Date) -> bool`: Whether `date` is one of the days, the first and the last included. Without a last day only the first one counts.
- `.days() -> Option<usize>`: How many days it covers, or `None` without a last day.

**`DateRangePickerHandle`** A `DateRangePicker` as it was drawn last, for its parts and for
controls of your own. Clone it into listeners.

- `.popover() -> Option<&PopoverHandle>`: The popover the calendar is in, for a trigger of your own: it should track the popover's focus handle. `None` for a calendar in the page.
- `.value() -> Option<DateRange>`: The selection as it was drawn last, or `None`. A range that has only been started has no last day.
- `.is_open() -> bool`: Whether the popover is open. It means nothing for a calendar in the page.
- `.is_disabled() -> bool`: Whether the whole picker is disabled. Single dates can be unavailable apart from that: see `is_available`.
- `.month() -> Date`: The first day of the month that is shown.
- `.view() -> DateRangePickerView`: Whether days, months or years show now, which is what `previous` and `next` page through.
- `.label() -> SharedString`: The accessible name of the calendar.
- `.format(date: Date, style: DateStyle) -> SharedString`: `date` as this picker writes it.
- `.is_available(Date) -> bool`: Whether `date` can be picked.
- `.set_value(range: Option<DateRange>, window: &mut Window, cx: &mut App)`: Selects a range, or nothing. A range that isn't available changes nothing.
- `.set_open(open: bool, window: &mut Window, cx: &mut App)`: Opens or closes the popover. A controlled one asks its owner to.
- `.select(date: Date, window: &mut Window, cx: &mut App)`: What a click on `date` does: it starts a range or ends the one that was started.
- `.clear(window: &mut Window, cx: &mut App)`: Selects nothing.
- `.select_preset(name: impl Into<SharedString>, range: DateRange, window: &mut Window, cx: &mut App)`: Selects a range by its name and shows its first month.
- `.go_to_month(date: Date, window: &mut Window, cx: &mut App)`: Shows the month of `date`, or the nearest one within the limits.
- `.previous(window: &mut Window, cx: &mut App)`: Shows the previous month, or the previous year or page of years while choosing one.
- `.next(window: &mut Window, cx: &mut App)`: Shows the next month, or the next year or page of years while choosing one.
- `.has_previous() -> bool`: Whether `previous` would go anywhere: `false` at the limit of `min` and while disabled.
- `.has_next() -> bool`: Whether `next` would go anywhere: `false` at the limit of `max` and while disabled.
- `.choose_month(window: &mut Window, cx: &mut App)`: Shows the months of the year to choose from, or the days again.
- `.choose_year(window: &mut Window, cx: &mut App)`: Shows years to choose from, or the days again.

**`DateStyle`** What of a date a `DateRangePicker` writes.

- `MonthYear`: "March 2026"
- `Month`: "March"
- `ShortMonth`: "Mar"
- `Full`: "Tuesday, March 3, 2026", for assistive technology.
- `Short`: "Mar 3, 2026"
- `ShortNoYear`: "Mar 3", for the start of a range that ends in the same year.
- `Weekday`: "Tuesday", for assistive technology.
- `ShortWeekday`: "Tue"
- `.format(Date) -> SharedString`: `date` in American English.

**`DateRangePickerView`** What to show instead of days, to jump to a month or a year.

- `Days` (default): The dates of one month.
- `Months`: The twelve months of a year.
- `Years`: Twelve years at a time.

**`DateRangePickerLabels`** Everything a `DateRangePicker` says by itself, in single words in
braces where it puts something in. The dates and names in it come from
`format`.

- `label: SharedString`: Names the calendar and the trigger. "Choose a date range" by default.
- `placeholder: SharedString`: In the trigger while no range is selected, "Select dates" by default. `DateRangePickerTrigger::placeholder` wins over it.
- `trigger_label: SharedString`: Name of the trigger for screen readers, "{label}: {summary}" by default. The summary is what the trigger shows.
- `select_end: SharedString`: In the trigger in place of the last date while only the first one is picked, "Select end" by default.
- `start_date: SharedString`: Heading of the first date in the summary above the calendar, "Start date" by default. It is written in capitals.
- `end_date: SharedString`: Heading of the last date in the summary above the calendar, "End date" by default. It is written in capitals.
- `select_date: SharedString`: In the summary in place of a date that isn't picked yet, "Select date" by default.
- `choose_month: SharedString`: Name of the month above the dates for screen readers, which opens a list of months, "Choose month" by default.
- `choose_year: SharedString`: Name of the year above the dates for screen readers, which opens a list of years, "Choose year" by default.
- `previous_month: SharedString`: Name and tooltip of the left arrow while days show, "Previous month" by default.
- `next_month: SharedString`: Name and tooltip of the right arrow while days show, "Next month" by default.
- `previous_year: SharedString`: Name and tooltip of the left arrow while months show, "Previous year" by default.
- `next_year: SharedString`: Name and tooltip of the right arrow while months show, "Next year" by default.
- `previous_years: SharedString`: Name and tooltip of the left arrow while years show, "Previous years" by default.
- `next_years: SharedString`: Name and tooltip of the right arrow while years show, "Next years" by default.
- `month_choices: SharedString`: Name of the list of months for screen readers, "Choose a month in {year}" by default.
- `year_choices: SharedString`: Name of the list of years for screen readers, "Choose a year from {start} to {end}" by default.
- `help: SharedString`: Read by screen readers with the dates, to explain the keys. The default goes through the arrow keys, Home, End, Page Up and Page Down.
- `day_selected: SharedString`: Below the dates once the range is a single day, "{count} day selected" by default.
- `days_selected: SharedString`: Below the dates once the range has more days, "{count} days selected" by default.
- `choose_start_date: SharedString`: Below the dates while nothing is picked, "Choose a start date" by default.
- `choose_end_date: SharedString`: Below the dates while only the first date is picked, "Choose an end date" by default.
- `clear: SharedString`: On the button below the dates that selects nothing, "Clear" by default. Also used when it picks a single date.
- `clear_label: SharedString`: Name of the clear button for screen readers, "Clear date range" by default.
- `start_selected: SharedString`: Read out by screen readers when a first date is picked, "Start date {date}. Choose an end date." by default.
- `range_unavailable: SharedString`: Read out by screen readers when the range would contain a disabled date, "This range includes unavailable dates. Choose another end date." by default. It isn't shown.
- `range_selected: SharedString`: Read out by screen readers when the last date is picked, "{from} to {to} selected." by default.
- `cleared: SharedString`: Read out by screen readers when the selection is cleared, "Date range cleared." by default.
- `preset_selected: SharedString`: Read out by screen readers when a preset is picked, "{name} selected." by default. Also used when it picks a single date.
- `single_label: SharedString`: Names the calendar and the trigger when it picks a single date, "Choose a date" by default. The `single_` texts take the place of the others then.
- `single_summary_label: SharedString`: Heading in the summary when it picks a single date, "Date" by default. It is written in capitals.
- `single_placeholder: SharedString`: In the trigger while no single date is picked, "Select a date" by default.
- `single_selected: SharedString`: Read out by screen readers when a single date is picked, "{date} selected." by default.
- `single_clear_label: SharedString`: Name of the clear button for screen readers when it picks a single date, "Clear date" by default.
- `single_cleared: SharedString`: Read out by screen readers when a single date is cleared, "Date cleared." by default.

</details>

## Dock

A row of icons in groups, as at the bottom of a screen.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/dock.still.webp" width="640" alt="Dock, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/dock.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/dock.webp) · `beui::dock` · feature `dock` · difference 0.25, at worst 0.26

```rust
use beui::{
    dock::{Dock, DockItem, DockSeparator},
    prelude::*,
};
Dock::new("dock")
    .item(
        DockItem::new("home")
            .aria_label("Home")
            .active(true)
            .on_click(|_, _, _| {})
            .child(lucide::HOUSE.size_5()),
    )
    .child(DockSeparator::new())
    .item(
        DockItem::new("settings")
            .aria_label("Settings")
            .on_click(|_, _, _| {})
            .child(lucide::SETTINGS.size_5()),
    );
```

<details><summary>All options</summary>

**`Dock`** A translucent bar of round items, with a highlight that glides to the active one.

Takes GPUI's style methods and children.

- `Dock::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: where the highlight is and what has focus are kept under it.
- `.size(impl Into<Pixels>)`: Width and height of each item in pixels. 44 by default.
- `.item(DockItem)`: Adds an item to the right end.
- `.items(impl IntoIterator<Item = DockItem>)`: Adds items to the right end, after what the dock already has.

**`DockSeparator`** A thin line between groups of items.

Takes GPUI's style methods.

- `DockSeparator::new()`: A line 1px wide and 24px high. Add it between items with `child`.

**`DockItem`** A round slot of a `Dock`. With `on_click` it is a button; without, it holds
a link or button of your own.

Takes GPUI's style methods and children.

- `DockItem::new(id: impl Into<ElementId>)`: `id` tells the items of one dock apart.
- `.active(bool)`: Whether the dock's highlight is here. A button with this is announced as one that stays pressed.
- `.aria_label(impl Into<SharedString>)`: Names the button for screen readers. Does nothing without `on_click`, as the item is no button then.
- `.on_click(impl Fn(&ClickEvent, &mut Window, &mut App))`: Makes the item a button. Called for a click, and for Enter or Space while it has focus.

</details>

## Drawer

A panel from the left or right edge.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/drawer.still.webp" width="640" alt="Drawer, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/drawer.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/drawer.webp) · `beui::drawer` · feature `drawer` · difference 0.07, at worst 0.27

```rust
use beui::button::Button;
use beui::{drawer::Drawer, prelude::*};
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

<details><summary>All options</summary>

**`Drawer`** A panel that slides in from the side of the window, over a scrim that blurs the page.

It covers the window wherever it is rendered, and only its trigger takes space there. Children
stack in a column; style the drawer to pad the panel or change its width. Focus moves into the
panel as it opens, stays there, and returns as it closes.

To keep whether it is open yourself, pass `open`, also while that is `false`, so
that it can slide out.

beUI also closes it with a swipe, but only by finger or pen, which GPUI doesn't tell from a
mouse.

Takes GPUI's style methods and children.

- `Drawer::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: whether the drawer is open is kept under it.
- `.open(bool)`: Makes it controlled: it shows exactly while this is `true`.
- `.default_open(bool)`: Whether it is open at first.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when it opens or closes, or asks to when controlled.
- `.trigger(impl FnOnce(&ModalHandle, &mut Window, &mut App) -> E) where E: IntoElement`: What opens it, which stays in the page. One that the app opens needs none.
- `.content(impl FnOnce(&ModalHandle, &mut Window, &mut App) -> E) where E: IntoElement`: Adds something below the children that can close the drawer through its handle. Only built while the drawer shows.
- `.side(DrawerSide)`: The edge of the window it slides in from, the right one by default.
- `.dismissible(bool)`: Whether the scrim and Escape close the drawer, which they do by default.
- `.aria_label(impl Into<SharedString>)`: Names the panel for assistive technology.
- `.close_label(impl Into<SharedString>)`: Names the scrim for assistive technology. "Close" by default.

**`ModalHandle`** Opens and closes a modal, for its trigger and its content.

- `.is_open() -> bool`: Whether it is open in this frame.
- `.set_open(open: bool, window: &mut Window, cx: &mut App)`: Opens or closes it. A controlled modal asks the app to.
- `.toggle(window: &mut Window, cx: &mut App)`: Closes it if it is open, and opens it otherwise.
- `.close(window: &mut Window, cx: &mut App)`: Closes it, as `set_open` with `false`.

**`DrawerSide`** The edge of the window a drawer slides in from.

- `Left`, `Right` (default)

</details>

## Dropdown Menu

A menu on a button, with submenus, checks and choices.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/dropdown-menu.still.webp" width="640" alt="Dropdown Menu, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/dropdown-menu.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/dropdown-menu.webp) · `beui::dropdown_menu` · feature `dropdown-menu` · difference 0.03, at worst 0.21

```rust
use beui::{dropdown_menu::*, prelude::*};
DropdownMenu::new("file")
    .trigger(|trigger, _, _| {
        let button = trigger.attach(div().id("open"));
        button.aria_label("File").child(text("File"))
    })
    .w_56()
    .entry(
        MenuItem::new("new")
            .icon(lucide::PLUS)
            .label("New")
            .shortcut("⌘N"),
    )
    .entry(MenuSeparator::new())
    .entry(
        MenuSub::new("share")
            .label("Share")
            .entry(MenuItem::new("mail").label("Email")),
    );
```

> Select and Dropdown Menu take the focus with reduced motion too. In beUI they do not, so typing to find a row and the arrow keys do nothing.

<details><summary>All options</summary>

**`DropdownMenu`** A menu that grows out of its trigger, with a highlight that glides after the pointer, submenus
that stay open on a diagonal path, checkbox and radio rows, typeahead and full keyboard use.
Opened or closed by a key it does so at once.

`Styled` applies to the menu's panel.

Takes GPUI's style methods.

- `DropdownMenu::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: whether the menu is open is kept under it. The menu opens at its `trigger`.
- `.trigger(impl FnOnce(&MenuTrigger, &mut Window, &mut App) -> E) where E: IntoElement`: The element that opens the menu by click, Enter, Space or an up or down arrow. It can be anything, but should take focus: see `MenuTrigger`.
- `.disabled(bool)`: Stops clicks and keys on the trigger from opening the menu.
- `.entry(impl Into<MenuEntry>)`: Adds a row, or anything else that converts into a `MenuEntry`.
- `.entries(impl IntoIterator<Item = impl Into<MenuEntry>>)`: Adds rows below those there are. They have to be of one type, so mix kinds with `entry`.
- `.open(bool)`: Whether the menu is open, for controlled use.
- `.default_open(bool)`: Whether the menu starts open when it isn't controlled.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when the menu opens or closes.
- `.sound(bool)`: Plays a soft sweep as the menu opens and closes, and a tick for checkbox and radio rows.
- `.aria_label(impl Into<SharedString>)`: Names the menu for assistive technology.
- `.side(Side)`: The preferred side, below by default. Only `Side::Top` and `Side::Bottom` go with a dropdown. The menu goes to the other one when it has more room there.
- `.align(Align)`: Which edges of menu and trigger line up, the left ones by default. The menu shifts where it wouldn't fit the window.
- `.side_offset(impl Into<Pixels>)`: The gap between trigger and menu. 6px by default.

**`MenuCheckboxItem`** A row that turns something on and off, with a check at its end.

Takes GPUI's style methods and children.

- `MenuCheckboxItem::new(id: impl Into<ElementId>, checked: bool)`: `id` has to be unique in its menu. The app keeps `checked` and changes it in `on_change`.
- `.label(impl Into<SharedString>)`: The row's text, which typeahead matches too.
- `.icon(Icon)`: An icon before everything else in the row, in the menu's own size and color. Add one as a child instead to choose them yourself.
- `.text_value(impl Into<SharedString>)`: What typeahead matches when it isn't the label.
- `.disabled(bool)`: Dims the row. The pointer and the keyboard pass over it.
- `.shortcut(impl Into<SharedString>)`: Keys shown at the end of the row. It doesn't bind them.
- `.close_on_select(bool)`: Whether choosing the row closes the whole menu. By default it does, except for checkbox and radio rows of a dropdown menu, whose check can be seen landing.
- `.on_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when the row is chosen.

**`MenuEntry`** Anything that goes in a menu. Every kind of row converts into it, and `MenuEntry::element`
takes whatever else you want to show.

Made from `MenuItem`, `MenuCheckboxItem`, `MenuSub`, `MenuRadioGroup`, `MenuLabel`, `MenuSeparator` with `.into()`.

- `MenuEntry::element(element: impl IntoElement)`: Content that isn't a row, such as a header or a spinner. The keyboard skips it.

**`MenuItem`** A row that does something.

Takes GPUI's style methods and children.

- `MenuItem::new(id: impl Into<ElementId>)`: `id` has to be unique in its menu. The row is empty until it has a `label` or children.
- `.label(impl Into<SharedString>)`: The row's text, which typeahead matches too.
- `.icon(Icon)`: An icon before everything else in the row, in the menu's own size and color. Add one as a child instead to choose them yourself.
- `.text_value(impl Into<SharedString>)`: What typeahead matches when it isn't the label.
- `.disabled(bool)`: Dims the row. The pointer and the keyboard pass over it.
- `.shortcut(impl Into<SharedString>)`: Keys shown at the end of the row. It doesn't bind them.
- `.close_on_select(bool)`: Whether choosing the row closes the whole menu. By default it does, except for checkbox and radio rows of a dropdown menu, whose check can be seen landing.
- `.on_select(impl Fn(&mut Window, &mut App))`: Called when the row is chosen by click, Enter or Space.
- `.tone(MenuTone)`: Red for what can't be undone: `MenuTone::Destructive`.
- `.inset(bool)`: Indents the row to line up with rows that start with an icon.

**`MenuLabel`** A heading over some rows.

Takes GPUI's style methods.

- `MenuLabel::new(text: impl Into<SharedString>)`: The words of the heading.
- `.inset(bool)`: Indents the text to line up with rows that start with an icon.

**`MenuRadioGroup`** Rows of which one is checked.

- `MenuRadioGroup::new(value: impl Into<SharedString>)`: `value` is that of the checked row.
- `.item(MenuRadioItem)`: Adds a choice.
- `.items(impl IntoIterator<Item = MenuRadioItem>)`: Adds many choices after those that are there.
- `.on_change(impl Fn(&SharedString, &mut Window, &mut App))`: Called with a row's value when it is chosen, also when it was already checked.

**`MenuRadioItem`** One choice of a `MenuRadioGroup`.

Takes GPUI's style methods and children.

- `MenuRadioItem::new(value: impl Into<SharedString>)`: Checked while `value` is the group's.
- `.label(impl Into<SharedString>)`: The row's text, which typeahead matches too.
- `.icon(Icon)`: An icon before everything else in the row, in the menu's own size and color. Add one as a child instead to choose them yourself.
- `.text_value(impl Into<SharedString>)`: What typeahead matches when it isn't the label.
- `.disabled(bool)`: Dims the row. The pointer and the keyboard pass over it.
- `.shortcut(impl Into<SharedString>)`: Keys shown at the end of the row. It doesn't bind them.
- `.close_on_select(bool)`: Whether choosing the row closes the whole menu. By default it does, except for checkbox and radio rows of a dropdown menu, whose check can be seen landing.

**`MenuSeparator`** A line between rows, from edge to edge of the menu.

Takes GPUI's style methods.

- `MenuSeparator::new()`: A line in the color of borders.

**`MenuSub`** A row that opens a menu of its own beside it, on hover, click or the right arrow key. What
`Styled` and children set is the row; `panel_style` styles the menu.

Takes GPUI's style methods and children.

- `MenuSub::new(id: impl Into<ElementId>)`: `id` has to be unique in its menu. The row is empty until it has a `label` or children.
- `.label(impl Into<SharedString>)`: The row's text, which typeahead matches too.
- `.icon(Icon)`: An icon before everything else in the row, in the menu's own size and color. Add one as a child instead to choose them yourself.
- `.text_value(impl Into<SharedString>)`: What typeahead matches when it isn't the label.
- `.disabled(bool)`: Dims the row. The pointer and the keyboard pass over it.
- `.inset(bool)`: Indents the row to line up with rows that start with an icon.
- `.entry(impl Into<MenuEntry>)`: Adds a row, a label, a separator or another submenu.
- `.entries(impl IntoIterator<Item = impl Into<MenuEntry>>)`: Adds many entries after those that are there.
- `.panel_style(impl FnOnce(StyleRefinement) -> StyleRefinement)`: Styles the submenu's panel: `.panel_style(|panel| panel.w(px(176.)))`.
- `.side_offset(impl Into<Pixels>)`: The gap between the menu's edge and the submenu. 6px by default.

**`MenuTrigger`** What a menu tells the element that opens it.

Focus returns to `focus_handle` when the menu closes, so the element
should track it: `Button::new("more").track_focus(&trigger.focus_handle)`, or
`attach` for an element of your own. A button also takes
`.opens(HasPopup::Menu, trigger.open)` for assistive technology.

- `open: bool`: Whether the menu is open, to style the element by.
- `focus_handle: FocusHandle`: The handle the opening element has to track, or the focus is lost when the menu closes.
- `.attach(Stateful<Div>) -> Stateful<Div>`: Makes `element` a button that takes focus and says whether the menu is open. Give it an `aria_label`: assistive technology doesn't name it by the text in it.

**`MenuTone`** The color of a row.

- `Default` (default): The menu's own text color.
- `Destructive`: Red, for dangerous actions.

</details>

## Expandable Control

A round icon button that opens to show its label, and a chip that opens to show an action.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/expandable-control.still.webp" width="640" alt="Expandable Control, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/expandable-control.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/expandable-control.webp) · `beui::expandable_control` · feature `expandable-control` · difference 0.06, at worst 0.20

```rust
use beui::{expandable_control::ExpandableButton, prelude::*};
ExpandableButton::new("bell")
    .icon(lucide::BELL)
    .label("Notifications");
```

<details><summary>All options</summary>

**`ExpandableButton`** A round icon button that opens up to show its label when pressed.

Takes GPUI's style methods.

- `ExpandableButton::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: whether the button is expanded is kept under it. Add an `icon` and a `label`.
- `.icon(impl IntoElement)`: The icon in the round button, which shows whether it is expanded or not.
- `.label(impl Into<SharedString>)`: Text shown while expanded, which always names the button for screen readers.
- `.content(impl IntoElement)`: Any content in place of a `label`, shown while expanded. Give the button an `aria_label` too.
- `.aria_label(impl Into<SharedString>)`: Names the button for screen readers, in place of its `label`.
- `.track_focus(&FocusHandle)`: Uses this handle instead of one of its own, to focus the button from code.
- `.on_click(impl Fn(&ClickEvent, &mut Window, &mut App))`: Called for every press, before it expands or collapses.
- `.expanded(bool)`: Makes it controlled: it is expanded exactly while this is `true`.
- `.default_expanded(bool)`: Whether it starts expanded.
- `.on_expanded_change(impl Fn(bool, &mut Window, &mut App))`: Called when it expands or collapses, or asks to when controlled.
- `.disabled(bool)`: Fades it, and takes no presses and no focus from Tab. It stays expanded if it was.

**`ExpandableChip`** A chip that opens up to show a button beside its label when pressed.

```rust
use beui::{expandable_control::ExpandableChip, prelude::*};
ExpandableChip::new("react")
    .label("React")
    .action(lucide::X.size_3p5(), "Remove React")
    .on_action(|_, _| println!("removed"));
```

Takes GPUI's style methods.

- `ExpandableChip::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: whether the chip is expanded is kept under it. Add a `label` and an `action`.
- `.label(impl Into<SharedString>)`: The chip's text, which always shows and names it for screen readers.
- `.content(impl IntoElement)`: Any content in place of the text. Only `label` names the chip for screen readers, so call that first.
- `.action(icon: impl IntoElement, label: impl Into<SharedString>)`: Icon of the button shown while expanded, and its name for screen readers. Without it that button is empty.
- `.on_action(impl Fn(&mut Window, &mut App))`: Called when the button beside the label is pressed, before the chip collapses.
- `.collapse_on_action(bool)`: Whether the action collapses the chip and gives it back the focus. On by default.
- `.expanded(bool)`: Makes it controlled: it is expanded exactly while this is `true`.
- `.default_expanded(bool)`: Whether it starts expanded.
- `.on_expanded_change(impl Fn(bool, &mut Window, &mut App))`: Called when it expands or collapses, or asks to when controlled.
- `.disabled(bool)`: Fades it, and takes no presses and no focus from Tab. It stays expanded if it was.

</details>

## File Tree

Folders and files that open and close.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/file-tree.still.webp" width="640" alt="File Tree, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/file-tree.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/file-tree.webp) · `beui::file_tree` · feature `file-tree` · difference 0.07, at worst 0.25

```rust
use beui::{
    file_tree::{FileTree, FileTreeFile, FileTreeFolder},
    prelude::*,
};
FileTree::new("project")
    .default_expanded(["src"])
    .child(
        FileTreeFolder::new("src", "src")
            .child(FileTreeFile::new("src/main.rs", "main.rs").icon(lucide::BRACES)),
    )
    .child(FileTreeFile::new("readme", "README.md"))
    .on_change(|value, _, _| println!("selected {value}"));
```

> File Tree rows jump along when the app moves the tree itself. beUI lets them glide to the new place.

<details><summary>All options</summary>

**`FileTree`** Files and folders as a tree whose branches spring open, with a highlight that glides to the row
under the pointer or the keyboard focus.

The arrow keys, Home and End move between rows, right and left also open and close folders, and
Enter and Space select. The tree is one stop for Tab.

It keeps its selection and open folders itself, starting from `default_*`. Pass
`value` or `expanded` to keep them yourself.

Give it a height, such as `.h_full()`, and it scrolls when its rows need more. Of a long tree it
draws only the rows in view.

Takes GPUI's style methods.

- `FileTree::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: the selection, the open folders and the scroll position are kept under it.
- `.child(impl Into<FileTreeNode>)`: Adds a file or folder at the top level.
- `.children(impl IntoIterator<Item = N>) where N: Into<FileTreeNode>`: Adds files or folders at the top level. They have to be of one type, so mix files and folders with `child`.
- `.value(Option<impl Into<SharedString>>)`: The selected row, or `None` for none, for controlled use.
- `.default_value(impl Into<SharedString>)`: The row that is selected at first.
- `.on_change(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the value of a file or folder when the user selects it.
- `.expanded(impl IntoIterator<Item = S>) where S: Into<SharedString>`: The values of the open folders, for controlled use.
- `.default_expanded(impl IntoIterator<Item = S>) where S: Into<SharedString>`: The values of the folders that are open at first.
- `.on_expanded_change(impl Fn(&[SharedString], &mut Window, &mut App))`: Called with the values of all open folders when the user opens or closes one.
- `.aria_label(impl Into<SharedString>)`: Names the tree for assistive technology. "Files" by default.
- `.indent(impl Into<Pixels>)`: How much further each level starts to the right, in pixels. 18 by default.

**`FileTreeNode`** A row of a `FileTree` and what is in it. Made from a `FileTreeFolder` or a
`FileTreeFile`.

Made from `FileTreeFolder`, `FileTreeFile` with `.into()`.

**`FileTreeFolder`** A folder in a `FileTree`.

- `FileTreeFolder::new(value: impl Into<SharedString>, name: impl Into<SharedString>)`: `value` identifies the row in the whole tree, and `name` is the text on it.
- `.icon(impl IntoElement)`: Replaces the default icon, which is 16px in the color of the row.
- `.disabled(bool)`: Dims the row and blocks selecting and opening it. The keyboard still reaches it.
- `.child(impl Into<FileTreeNode>)`: Adds a file or folder to this one.
- `.children(impl IntoIterator<Item = N>) where N: Into<FileTreeNode>`: Adds files or folders to this one. They have to be of one type, so mix files and folders with `child`.
- `.children_with(impl FnOnce() -> Vec<N>) where N: Into<FileTreeNode>`: The children of a large folder, which are only built while it is open.

**`FileTreeFile`** A file in a `FileTree`.

- `FileTreeFile::new(value: impl Into<SharedString>, name: impl Into<SharedString>)`: `value` identifies the row in the whole tree, and `name` is the text on it.
- `.icon(impl IntoElement)`: Replaces the default icon, which is 16px in the color of the row.
- `.disabled(bool)`: Dims the row and blocks selecting and opening it. The keyboard still reaches it.

</details>

## Image Viewer

Pictures that open large, with zoom and swiping.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/image-viewer.still.webp" width="640" alt="Image Viewer, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/image-viewer.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/image-viewer.webp) · `beui::image_viewer` · feature `image-viewer` · difference 1.73, at worst 2.66

```rust
use beui::{
    image_viewer::{ImageViewer, LightboxImage},
    prelude::*,
};
let images = ["coast", "forest"].map(|name| {
    let url = format!("https://example.com/{name}.jpg");
    LightboxImage::new(name, url, name, 1600., 1200.)
});
ImageViewer::new("holiday", images).aria_label("Holiday");
```

<details><summary>All options</summary>

**`ImageViewer`** A grid of thumbnails, each of which grows into a viewer that covers the window.

The viewer pages with the arrow keys, its buttons and swipes, and zooms to twice the size, where
the image can be dragged. Escape and a press beside the image close it, and the image shrinks
back into the thumbnail it came from. Style the viewer to change the grid.

Takes GPUI's style methods.

- `ImageViewer::new(id: impl Into<ElementId>, images: impl IntoIterator<Item = LightboxImage>)`: `id` is unique among its siblings: which image is open is kept under it. The ids of `images` must differ.
- `.value(Option<impl Into<SharedString>>)`: Makes it controlled: the id of the open image, or `None` for a closed viewer. Change it in `on_change`.
- `.default_value(impl Into<SharedString>)`: The id of the image that is open at first.
- `.on_change(impl Fn(Option<&SharedString>, &mut Window, &mut App))`: Called with the id of the image that the user opens or pages to, and `None` when they close it.
- `.aria_label(impl Into<SharedString>)`: Names the gallery and the viewer for assistive technology. "Image gallery" by default.
- `.labels(ImageViewerLabels)`: Replaces the texts of the controls, which are in English by default.
- `.render_caption(impl Fn(&LightboxImage, &mut Window, &mut App) -> AnyElement)`: Builds what is written under the open image, in place of its caption.
- `.thumbnail_style(impl FnOnce(StyleRefinement) -> StyleRefinement)`: Restyles the thumbnails of the default grid. Does nothing with a `gallery` of your own.
- `.content_style(impl FnOnce(StyleRefinement) -> StyleRefinement)`: Restyles the area of the window that the open viewer uses.
- `.gallery(impl Fn(&Viewer, &mut Window, &mut App) -> AnyElement)`: Builds the page's side in place of the grid, with thumbnails from `Viewer::thumbnail`. Styles set on the viewer no longer apply, as they are the grid's.
- `.header(impl Fn(&Viewer, &mut Window, &mut App) -> AnyElement)`: Builds the row above the image, in place of the counter and the close button.
- `.footer(impl Fn(&Viewer, &mut Window, &mut App) -> AnyElement)`: Builds the row below the image, in place of the arrows and the caption.

**`ImageViewerControl`** A round button that closes a viewer or pages through it. Children replace its icon.

Takes GPUI's style methods and children.

- `.disabled(bool)`: Fades it, and takes no presses and no focus. Buttons that page do so by themselves at the ends.

**`ImageViewerThumbnail`** A button that shows one of a viewer's images. Children go over the image.

Takes GPUI's style methods and children.

- `.disabled(bool)`: Takes no presses and no focus. It looks the same, so fade it yourself if that should show.

**`LightboxImage`** A picture for an `ImageViewer`.

- `LightboxImage::new(id: impl Into<SharedString>, source: impl Into<ImageSource>, alt: impl Into<SharedString>, width: f32, height: f32)`: `id` names it among the other images, and `alt` says what it shows. Its proportions come from `width` and `height`, so that its place is known before it has loaded.
- `.caption(impl Into<SharedString>)`: Text under the open image, in place of `alt`.
- `.id() -> &SharedString`: The id it was made with, as `ImageViewer::value` and `ImageViewer::on_change` use it.
- `.alt() -> &SharedString`: What the image shows, in words, as given to `new`.

**`Viewer`** An `ImageViewer` while it renders, for building one's own parts and controls.

- `.thumbnail(impl Into<SharedString>) -> ImageViewerThumbnail`: A button that shows the image with this id and opens it. Draws nothing if there is no such image.
- `.counter() -> Div`: Which image is open and of how many, such as "2 / 5".
- `.caption(window: &mut Window, cx: &mut App) -> Div`: The caption of the open image, or its `alt` text if it has none.
- `.close_button() -> ImageViewerControl`: The round button that closes the viewer, for a header or footer of your own.
- `.previous_button() -> ImageViewerControl`: The round button to the image before, for a header or footer of your own. Fades and stops working at the first image.
- `.next_button() -> ImageViewerControl`: The round button to the next image, for a header or footer of your own. Fades and stops working at the last image.
- `.images() -> &[LightboxImage]`: All images, in the order they were given.
- `.value() -> Option<&SharedString>`: The id of the open image, `None` as soon as the viewer closes.
- `.image() -> Option<&LightboxImage>`: The open image. It stays while the viewer closes.
- `.index() -> Option<usize>`: The open image's place among all, from 0. It stays while the viewer closes, and is `None` after that.
- `.has_previous() -> bool`: Whether an image comes before the open one. `false` while none is open.
- `.has_next() -> bool`: Whether an image comes after the open one. `false` while none is open.
- `.select(id: Option<&SharedString>, window: &mut Window, cx: &mut App)`: Opens the image with this id, or closes the viewer for `None`. A controlled viewer only calls `ImageViewer::on_change`.
- `.close(window: &mut Window, cx: &mut App)`: Closes the viewer. A controlled one only calls `ImageViewer::on_change` with `None`.
- `.previous(window: &mut Window, cx: &mut App)`: Pages to the image before the open one. Does nothing at the first one or while none is open.
- `.next(window: &mut Window, cx: &mut App)`: Pages to the image after the open one. Does nothing at the last one or while none is open.

**`ImageViewerLabels`** What an `ImageViewer` says, for translation.

- `open: SharedString`: Name of a thumbnail for screen readers, "Open {alt}" by default. `{alt}` is what the image shows.
- `counter: SharedString`: Shown above the open image, "{current} / {total}" by default.
- `close: SharedString`: Name of the button that closes the viewer, for screen readers. "Close viewer" by default.
- `previous: SharedString`: Name of the button to the image before, for screen readers. "Previous image" by default.
- `next: SharedString`: Name of the button to the next image, for screen readers. "Next image" by default.
- `load_error: SharedString`: Shown in place of an open image that can't be loaded, "Unable to load this image." by default.
- `zoom_in: SharedString`: Name of the zoom button for screen readers while the image has its normal size, "Zoom in" by default.
- `zoom_out: SharedString`: Name of the zoom button for screen readers while the image is enlarged, "Zoom out" by default.
- `pan_help: SharedString`: Describes the zoom button to screen readers. By default it says to drag the image or use the arrow keys.

</details>

## Input

A text field with label, icons, error, success and password mode.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/input.still.webp" width="640" alt="Input, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/input.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/input.webp) · `beui::input` · feature `input` · difference 0.01, at worst 0.06

```rust
use beui::{input::Input, prelude::*};
Input::new("email")
    .label("Email")
    .placeholder("you@example.com")
    .left_icon(lucide::MAIL)
    .on_change(|email, _, _| println!("{email}"));
```

<details><summary>All options</summary>

**`Input`** A labelled text field that shakes and explains itself when its value is wrong.

With `error` it shakes and says what is wrong, and with
`success` it draws a check. Give both what you know on every render, and reserve the
line for the message, or the form below moves when there is one:

```rust
use beui::{input::Input, prelude::*};
fn email(text: SharedString, checked: bool) -> Input {
    let valid = text.contains('@');
    Input::new("email")
        .label("Email")
        .value(text)
        .reserve_error_line(true)
        .error((checked && !valid).then_some("Enter an email address"))
        .success(checked && valid)
}
```

It keeps its text itself. To read or change that at any time, to focus the input from code, or
to limit what it takes, keep a `Field` and hand it over with `field`:

```rust
use beui::{field::Field, input::Input, prelude::*};
struct Form {
    code: gpui::Entity<Field>,
}
impl Form {
    fn new(window: &mut Window, cx: &mut gpui::Context<Self>) -> Self {
        Self {
            code: cx.new(|cx| Field::new(window, cx).max_length(6)),
        }
    }
    fn code(&self) -> Input {
        Input::new("code").label("Code").field(&self.code)
    }
}
```

Takes GPUI's style methods.

- `Input::new(id: impl Into<ElementId>)`: `id` is unique among its siblings.
- `.field(&Entity<Field>)`: Shows and edits this field instead of one of its own.
- `.value(impl Into<SharedString>)`: The text, for controlled use: it changes only when this does.
- `.default_value(impl Into<SharedString>)`: The text to start with when it isn't controlled. A `field` has its own.
- `.placeholder(impl Into<SharedString>)`: Shown while there is no text.
- `.masked(bool)`: Shows bullets instead of the text, for passwords.
- `.on_change(impl Fn(&str, &mut Window, &mut App))`: Called with the new text on every edit.
- `.on_submit(impl Fn(&str, &mut Window, &mut App))`: Called with the text when Enter is pressed.
- `.label(impl Into<SharedString>)`: Text above the field, which also names it for assistive technology. A press on it focuses the field.
- `.aria_label(impl Into<SharedString>)`: Names a field that has no `label` for assistive technology.
- `.invalid(bool)`: Marks the value as wrong without a message: a shake and a red border.
- `.error(Option<impl Into<SharedString>>)`: Marks the value as wrong while there is a message, and shows it under the field.
- `.reserve_error_line(bool)`: Keeps a line free for the message, so that validation doesn't shift nearby content.
- `.success(bool)`: Shows a green check in place of the right icon.
- `.disabled(bool)`: Fades it, and takes no text and no focus.
- `.left_icon(impl IntoElement)`: An icon before the text.
- `.right_icon(impl IntoElement)`: An icon or a button after the text. Give a button `.w(px(44.)).h(px(44.))`, the size of the square it sits in.
- `.box_style(impl FnOnce(StyleRefinement) -> StyleRefinement)`: Restyles the box around the text, such as its height and its border, whose color then stays the same: `.box_style(|style| style.h_10().border_color(gray))`.
- `.text_style(impl FnOnce(StyleRefinement) -> StyleRefinement)`: Restyles the text and the space around it: `.text_style(|style| style.px_4().type_sm())`.

</details>

## Loader

A loading indicator in seventeen designs.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/loader.still.webp" width="640" alt="Loader, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/loader.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/loader.webp) · `beui::loader` · feature `loader` · difference 0.62, at worst 0.66

```rust
use beui::{
    loader::{Loader, LoaderVariant},
    prelude::*,
};
Loader::new("saving")
    .variant(LoaderVariant::Dots)
    .size(24.)
    .aria_label("Saving");
```

<details><summary>All options</summary>

**`Loader`** An endless loading indicator in the text color. With reduced motion it only pulses.

Every frame of it draws the window again, except that the variants made of text only do so when
the text changes. Scrolled out of sight or in a covered window it draws nothing.

Takes GPUI's style methods.

- `Loader::new(id: impl Into<ElementId>)`: A 32px spinner that takes a second for each turn. `id` is unique among its siblings.
- `.variant(LoaderVariant)`: The animation to show, `LoaderVariant::Spinner` by default. Another one starts from its beginning.
- `.size(impl Into<Pixels>)`: Side of the square everything scales from, in pixels. 32 by default.
- `.duration(Duration)`: How long a cycle takes: 1 second by default.
- `.aria_label(impl Into<SharedString>)`: What assistive technology announces. "Loading" by default.
- `.word(impl Into<SharedString>)`: The word `LoaderVariant::Scramble` resolves to. "LOADING" by default.

**`LoaderVariant`** Which animation a `Loader` shows.

- `Spinner` (default): A quarter of a ring that goes round on a faint one.
- `Dots`: Three dots in a row that hop one after the other.
- `Bars`: Four upright bars that grow and shrink one after the other.
- `DotMatrix`: Three by three dots that light up from one corner to the opposite one.
- `Dither`: Squares that light in the order of a dithering pattern.
- `Morph`: A shape that turns into another: circle, square, triangle, hexagon, diamond.
- `Comet`: A dot that goes round with a tail of smaller, fainter ones.
- `Scramble`: Random letters that settle into `Loader::word`.
- `Metaballs`: Two drops that merge and part.
- `Newton`: Newton's cradle: five balls in a row, of which the outer ones swing in turn. It stands still with reduced motion.
- `Helix`: Two strands of dots that wind around each other.
- `Percent`: A number and bar that count to 100 over and over.
- `Ascii`: The braille spinner of command line tools.
- `AsciiLine`: A line that turns, made of the characters `|`, `/`, `-` and `\`.
- `AsciiBraille`: A full braille character with a gap that goes round.
- `AsciiBlocks`: A block character that fills from the bottom and empties again.
- `AsciiBounce`: A single braille dot that goes round.

</details>

## Marquee

Content that runs past without end.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/marquee.still.webp" width="640" alt="Marquee, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/marquee.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/marquee.webp) · `beui::marquee` · feature `marquee` · difference 0.25, at worst 0.35

```rust
use beui::{marquee::Marquee, prelude::*};
const CITIES: [&str; 3] = ["Oslo", "Kyoto", "Lima"];
Marquee::new("cities").items(CITIES.len(), |index, _, _| text(CITIES[index]).nowrap());
```

<details><summary>All options</summary>

**`Marquee`** Items that scroll by in an endless loop and wait while the pointer is over them. With reduced
motion they stand still, and the row can be scrolled by hand.

While it moves, every frame draws the window again. Scrolled out of sight or in a covered window
it draws nothing.

Takes GPUI's style methods.

- `Marquee::new(id: impl Into<ElementId>)`: An empty strip that moves to the left. `id` is unique among its siblings.
- `.items(count: usize, render: impl Fn(usize, &mut Window, &mut App) -> E) where E: IntoElement`: The items by their index. Each is made twice, since a second copy closes the loop. That one can be clicked too, unlike beUI's, but assistive technology only sees the first. Tab stops at both. The items should be wider together than the marquee, or a hole goes round with them.
- `.direction(MarqueeDirection)`: Which way the items move, `MarqueeDirection::Left` by default. `Up` and `Down` stack them, and need a height to scroll in.
- `.duration(Duration)`: How long a full loop takes: 30 seconds by default. It stands still with zero.
- `.pause_on_hover(bool)`: Whether it waits while the pointer is over it. On by default.
- `.gap(impl Into<Pixels>)`: Pixels between items. 16 by default.
- `.fade(bool)`: Whether the content fades out towards both ends. On by default.

**`MarqueeDirection`** Which way a `Marquee`'s content moves.

- `Left` (default), `Right`, `Up`, `Down`

</details>

## Morphing Modal

A dialog with several views whose height follows them.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/morphing-modal.still.webp" width="640" alt="Morphing Modal, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/morphing-modal.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/morphing-modal.webp) · `beui::morphing_modal` · feature `morphing-modal` · difference 0.15, at worst 0.80

```rust
use beui::{morphing_modal::MorphingModal, prelude::*};
fn render(view: gpui::Entity<Option<SharedString>>, cx: &App) -> impl IntoElement {
    MorphingModal::new("wallet", |view, _, _| match view.as_ref() {
        "options" => text("Options").into_any_element(),
        _ => text("Private key").into_any_element(),
    })
    .view(view.read(cx).clone())
    .on_close(move |_, cx| {
        view.update(cx, |view, cx| {
            *view = None;
            cx.notify();
        })
    })
}
```

> Morphing Modal glides between views with reduced motion. beUI flashes to the new size and runs late.

<details><summary>All options</summary>

**`MorphingModal`** A dialog that changes its height to fit the view it shows, while one view fades into the next.

`content` builds the view of a given id. It also builds the views that are on their way out, so
it must not depend on which one is current. The modal covers the window wherever it is rendered
and takes no space there. Render it while closed too, so that it can fade out.

Focus goes to the first control of each view, stays inside, and returns as the modal closes.
Style the modal to change its panel.

Takes GPUI's style methods.

- `MorphingModal::new(id: impl Into<ElementId>, content: impl Fn(&SharedString, &mut Window, &mut App) -> AnyElement)`: Closed until it gets a `view`. `content` builds the view whose id it is given, also one that is fading out. `id` is unique among its siblings.
- `.view(Option<impl Into<SharedString>>)`: Which view to show. The modal is closed while this is `None`, as it is by default.
- `.on_close(impl Fn(&mut Window, &mut App))`: Called when Escape or a click outside the panel asks the modal to close. It closes only once `view` is `None`, so without this neither does anything.
- `.placement(ModalPlacement)`: Where the panel rests in the window, `ModalPlacement::Bottom` by default.
- `.aria_label(impl Into<SharedString>)`: Names the dialog for assistive technology, usually with the heading of the current view.
- `.close_label(impl Into<SharedString>)`: Names the area outside the panel for assistive technology. "Close modal" by default.

**`ModalPlacement`** Where a modal rests in the window.

- `Bottom` (default): Near the bottom edge, as on a phone.
- `Center`: In the middle of the window.

</details>

## Multi Select

Many choices from a list with a search field, shown as tokens.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/multi-select.still.webp" width="640" alt="Multi Select, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/multi-select.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/multi-select.webp) · `beui::multi_select` · feature `multi-select` · difference 0.08, at worst 0.36

```rust
use beui::{multi_select::*, prelude::*};
MultiSelect::new("teams")
    .placeholder("Choose teams")
    .default_value(["design"])
    .on_change(|values, _, _| println!("{values:?}"))
    .entry(MultiSelectItem::new("design").label("Design"))
    .entry(
        MultiSelectItem::new("research")
            .label("Research")
            .keywords(["science"]),
    );
```

<details><summary>All options</summary>

**`MultiSelect`** A text field that searches a list of options and holds a chip for each one that is selected.

The arrow keys move through the options while the field keeps the focus, Enter adds or removes
the active one, Backspace in an empty field removes the last chip, and Escape closes the list.
It is as wide as its parent. `Styled` applies to the field.

Takes GPUI's style methods.

- `MultiSelect::new(id: impl Into<ElementId>)`: A closed list without options. `id` is unique among its siblings, and the selection, the search text and whether the list is open are kept under it.
- `.value(impl IntoIterator<Item = impl Into<SharedString>>)`: The selected values, for controlled use. The list opens at the first one.
- `.default_value(impl IntoIterator<Item = impl Into<SharedString>>)`: The values to start with when they aren't controlled.
- `.on_change(impl Fn(&[SharedString], &mut Window, &mut App))`: Called with all the selected values when one is added or removed.
- `.placeholder(impl Into<SharedString>)`: Shown while nothing is selected and the list is closed. "Select options" by default.
- `.input_placeholder(impl Into<SharedString>)`: Shown where the search text goes while nothing is selected. "Search…" by default.
- `.search_icon(bool)`: Shows a search icon before the search text.
- `.chip(impl Fn(&SharedString, &SharedString) -> E) where E: IntoElement`: Draws what is in a chip, before its remove button, from the option's value and label.
- `.remove_label(impl Into<SharedString>)`: Names a chip's button for assistive technology. `{label}` stands for the option's label. "Remove {label}" by default.
- `.entry(impl Into<ListEntry>)`: Adds an option, a group, a label or a separator.
- `.entries(impl IntoIterator<Item = impl Into<ListEntry>>)`: Adds many entries after those that are there, such as `values.map(ListItem::new)`.
- `.open(bool)`: Whether the list is open, for controlled use.
- `.default_open(bool)`: Whether the list starts open when that isn't controlled.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when the list opens or closes.
- `.query(impl Into<SharedString>)`: The search text, for controlled use.
- `.default_query(impl Into<SharedString>)`: The search text to start with when it isn't controlled.
- `.on_query_change(impl Fn(&str, &mut Window, &mut App))`: Called with the new search text when it changes, which it also does as the list closes and clears it.
- `.filter(impl Fn(&str, &str, &[&str]) -> bool)`: Says whether an option matches the search, from its value, the search text, and its label followed by its keywords. By default the letters of the search text have to appear in that order.
- `.disabled(bool)`: Dims the component and stops it from opening and changing.
- `.empty(impl Into<SharedString>)`: Shown when no option matches. "No options found." by default.
- `.aria_label(impl Into<SharedString>)`: Names the text field for assistive technology. "Search options" by default.
- `.list_label(impl Into<SharedString>)`: Names the list for assistive technology. "Options" by default.
- `.side(Side)`: The preferred side of the field, below by default. Only `Side::Top` and `Side::Bottom` are possible.
- `.align(Align)`: How a panel of another width than the field lines up with it.
- `.side_offset(impl Into<Pixels>)`: The gap between the field and the panel. 6px by default.
- `.avoid_collisions(bool)`: Whether the panel goes to the other side when it doesn't fit and there is more room. It does by default.
- `.panel_style(impl FnOnce(StyleRefinement) -> StyleRefinement)`: Styles the panel, which is as wide as the field by default and never narrower: `.panel_style(|panel| panel.w_72())`.

**`MultiSelectEntry`** Anything that goes in the list: an option, a group, a label or a separator.

Made from `ListItem`, `ListLabel`, `ListSeparator`, `ListGroup` with `.into()`.

**`MultiSelectGroup`** Entries that belong together, and that are hidden together when none of their options match.
The group's label comes first, wherever it was added.

- `MultiSelectGroup::new()`: An empty group.
- `.entry(impl Into<ListEntry>)`: Adds an option, a label or a separator.
- `.entries(impl IntoIterator<Item = impl Into<ListEntry>>)`: Adds many entries after those that are there.

**`MultiSelectItem`** An option. `Styled` applies to its row.

Takes GPUI's style methods.

- `MultiSelectItem::new(value: impl Into<SharedString>)`: `value` is what gets selected, and has to be unique in the list.
- `.label(impl Into<SharedString>)`: The text of the row, of the search and of the field once it is selected. The value by default.
- `.content(impl FnOnce(&mut Window, &mut App) -> E) where E: IntoElement`: Draws the row's content instead of the label. Only called for rows in or near view, so a long list costs little.
- `.keywords(impl IntoIterator<Item = K>) where K: Into<SharedString>`: Other words that find this option.
- `.disabled(bool)`: Dims the option. The pointer and the keyboard pass over it.
- `.on_select(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the option's value when it is picked, before the selection changes.

**`MultiSelectLabel`** A heading over some options.

Takes GPUI's style methods.

- `MultiSelectLabel::new(text: impl Into<SharedString>)`: The words of the heading.

**`MultiSelectSeparator`** A line between options.

Takes GPUI's style methods.

- `MultiSelectSeparator::new()`: A line in the color of borders.

</details>

## Number Animation

Numbers that count up, roll or change digit by digit.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/number.still.webp" width="640" alt="Number Animation, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/number.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/number.webp) · `beui::number` · feature `number` · difference 0.49, at worst 0.53

```rust
use beui::{
    number::{NumberFormat, NumberTicker},
    prelude::*,
};
const PRICE: NumberFormat = NumberFormat::new().decimals(2);

NumberTicker::new("price", 1234.5)
    .decimals(2)
    .format(|value| PRICE.format(value))
    .prefix("$")
    .type_2xl()
    .semibold();
```

<details><summary>All options</summary>

**`NumberTicker`** Rolls every digit of a number to its new value.

Takes GPUI's style methods.

- `NumberTicker::new(id: impl Into<ElementId>, value: f64)`: `value` is rounded to a whole number unless there are `decimals`. `id` is unique among its siblings: a new value under the same one rolls on from the last.
- `.pad(usize)`: Fills up with zeros on the left to this many characters.
- `.decimals(usize)`: Fraction digits to keep, 0 by default. The value is rounded to them before `format` sees it.
- `.duration(Duration)`: How long each digit rolls for: 0.9 seconds by default.
- `.stagger(Duration)`: Time between one digit's start and the next one's on the first roll. 40ms by default.
- `.start_on_view(bool)`: Whether to show zeros until most of it is visible, and roll then. On by default.
- `.animate_on_mount(bool)`: Whether the first value rolls in. On by default; when off only later changes roll.
- `.prefix(impl Into<SharedString>)`: Still text before the number.
- `.suffix(impl Into<SharedString>)`: Still text after the number.
- `.blur(bool)`: Blurs digits as they start to roll.
- `.grouped(bool)`: Separates thousands with commas: beUI's `locale`, for American English.
- `.format(impl FnOnce(f64) -> S) where S: Into<SharedString>`: Writes the rounded value. The digits of the result roll and everything else stands still.
- `.tracking(f32)`: Letter spacing in em. See `tracking`.

**`AnimatedNumber`** Counts to a number, starting from 0 and then from each value to the next.

A change halfway through a count starts the new one at the value it was counting to, as beUI
does.

```rust
use beui::{number::AnimatedNumber, prelude::*};
AnimatedNumber::new("users", 129_480.).type_4xl().semibold();
```

Takes GPUI's style methods.

- `AnimatedNumber::new(id: impl Into<ElementId>, value: f64)`: Counts to `value` once most of it is in view. `id` is unique among its siblings: a new value under the same one counts on from the last.
- `.duration(Duration)`: How long each count takes: 1.2 seconds by default.
- `.format(impl FnOnce(f64) -> S) where S: Into<SharedString>`: Writes the number of each frame, which is seldom whole. Rounds and groups by default.
- `.start_on_view(bool)`: Whether to stay at 0 until most of it is visible. On by default.
- `.tracking(f32)`: Letter spacing in em. See `tracking`.

**`DigitSwap`** Characters in fixed slots, where each one that changes trades places with the next.

```rust
use beui::{
    number::{DigitSwap, DigitSwapDirection},
    prelude::*,
};
let revealed = true;
DigitSwap::new(
    "card",
    if revealed {
        "4242 0806"
    } else {
        "•••• 0806"
    },
)
.direction(if revealed {
    DigitSwapDirection::Up
} else {
    DigitSwapDirection::Down
})
.mono();
```

Takes GPUI's style methods.

- `DigitSwap::new(id: impl Into<ElementId>, value: impl Into<SharedString>)`: `value` is there at once. `id` is unique among its siblings: a new value under the same one swaps the characters that differ, slot by slot from the left.
- `.animation_key(impl Into<SharedString>)`: Swaps every character when this changes, also those that stay the same.
- `.direction(DigitSwapDirection)`: Where new characters come from, `DigitSwapDirection::Up` by default. With reduced motion they fade in place.
- `.duration(Duration)`: How long each character takes: 180ms by default.
- `.stagger(Duration)`: Time between one character's start and the next one's. 6ms by default.
- `.glyph_color(impl Into<Hsla>)`: Colors the characters. One that leaves keeps the color it had.
- `.suffix_color(characters: usize, color: impl Into<Hsla>)`: Colors the last `characters` differently.
- `.tracking(f32)`: Letter spacing in em. See `tracking`.

**`NumberFormat`** How to write a number in American English: `Intl.NumberFormat("en-US", ..)` and
`toLocaleString("en-US", ..)`.

```rust
use beui::format::NumberFormat;
assert_eq!(NumberFormat::new().format(1234.5678), "1,234.568");
assert_eq!(
    NumberFormat::new()
        .compact()
        .max_decimals(1)
        .format(12_345.),
    "12.3K"
);
assert_eq!(
    NumberFormat::new().currency("$").format(-1234.5),
    "-$1,234.50"
);
```

- `NumberFormat::new()`: Commas between thousands, and up to three decimals.
- `.decimals(usize)`: Always this many decimals.
- `.min_decimals(usize)`: `minimumFractionDigits`: fills up with zeros.
- `.max_decimals(usize)`: `maximumFractionDigits`: rounds halves away from zero.
- `.compact()`: `notation: "compact"`: 1.2K, 3.4M, 5.6B and 7.8T. Keeps two digits unless told how many decimals to keep.
- `.currency(&str)`: `style: "currency"`, with the symbol to write before the number. Two decimals by default.
- `.percent()`: `style: "percent"`: 0.12 is 12%.
- `.truncate()`: `roundingMode: "trunc"`: drops the decimals that don't fit.
- `.signed()`: `signDisplay: "exceptZero"`: a plus sign on numbers above zero, and no sign on zero.
- `.format(f64) -> String`: The number as text. `NaN` and infinity come out as `NaN` and `∞`.
- `to_fixed(value: f64, decimals: usize) -> String`: JavaScript's `value.toFixed(decimals)`.

**`DigitSwapDirection`** Where the next character of a `DigitSwap` comes from: from below, or from above.

- `Up` (default): It rises from below, and the old one leaves upwards.
- `Down`: It drops from above, and the old one leaves downwards.

</details>

## Particle Morph

A word or an icon made of dots that fly into the next one.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/particle-morph.still.webp" width="640" alt="Particle Morph, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/particle-morph.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/particle-morph.webp) · `beui::particle_morph` · feature `particle-morph` · difference 1.68, at worst 12.99

```rust
use beui::{particle_morph::ParticleIcon, vector::SvgPath};
ParticleIcon::new(SvgPath::parse("M20 6 9 17l-5-5"), "Check").stroke_width(3.);
```

> Particle Morph sends single dots along other paths. The same shapes and times, but not every dot starts from the same place, cause not found.

<details><summary>All options</summary>

**`ParticleMorph`** A word or icon made of dots. When its shape changes, every dot flies along a curve into the new
one. The pointer pushes the dots apart until they spring back, and a press throws them.

It is as wide as its parent and 160px high. Set the height, the color of the dots and the font
of words as on any element. Words need an app that was started with
`application` or `platform`, and have no dots in
others.

```rust
use beui::{particle_morph::ParticleMorph, prelude::*};
ParticleMorph::new("greeting", "hello").h(px(208.));
```

Takes GPUI's style methods.

- `ParticleMorph::new(id: impl Into<ElementId>, shape: impl Into<ParticleShape>)`: `shape` is a word or a `ParticleIcon`. `id` is unique among its siblings: another shape under the same one makes the dots fly into it.
- `.gap(impl Into<Pixels>)`: Distance between dots in pixels, 4 by default and at least 2. Less is sharper and takes more dots, of which there are never more than 5,000.
- `.dot_size(impl Into<Pixels>)`: Diameter of a dot in pixels. Three quarters of the `gap` by default.
- `.duration(Duration)`: About how long a morph takes: 0.9 seconds by default.
- `.scatter_radius(impl Into<Pixels>)`: How far around the pointer dots are pushed away, in pixels. 48 by default, and 0 turns it off.
- `.on_settled(impl Fn(&mut Window, &mut App))`: Called when the dots come to rest in a new shape.

**`ParticleIcon`** An icon made of SVG path data.

- `ParticleIcon::new(path: SvgPath, label: impl Into<SharedString>)`: `label` is what the icon means, for assistive technology.
- `.view_box(f32)`: Side of the square the path was drawn in. 24 by default.
- `.stroke_width(f32)`: Draws the path as a line this wide, in units of the view box, with round ends. Without it the path is filled.

**`ParticleShape`** What the dots form.

Made from `&str`, `SharedString`, `String`, `ParticleIcon` with `.into()`.

- `Word(SharedString)`: A word, as large as fits, in the element's font. It is bold unless the element says otherwise.
- `Icon(ParticleIcon)`: An icon in the middle, four fifths as large as the shorter side of the element.

</details>

## Popover

A panel with any content next to what opens it.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/popover.still.webp" width="640" alt="Popover, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/popover.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/popover.webp) · `beui::popover` · feature `popover` · difference 0.11, at worst 0.30

```rust
use beui::{popover::Popover, prelude::*};
Popover::new("profile")
    .aria_label("Profile")
    .trigger(|popover, _, _| {
        let button = popover.attach(div().id("open"));
        button
            .aria_label("Edit profile")
            .child(text("Edit profile"))
    })
    .w_72()
    .content(|popover, _, _| {
        let popover = popover.clone();
        let close = move |_: &_, window: &mut _, cx: &mut _| popover.close(window, cx);
        div().id("done").on_click(close).child(text("Done"))
    });
```

> Popover and Select leave out three beUI bugs. A hover popover reopens on Escape; the closed panel swallows the hover of its trigger; a list's highlight flies in from the corner on first opening.

<details><summary>All options</summary>

**`Popover`** A panel that oozes out of its trigger through a liquid neck, which stretches and pinches off.

It stays on the side it is given, whatever room there is; `MorphPopover` looks for room. A
press outside and Escape close it, and focus that was in it goes back to the trigger.

`Styled` applies to the box around the content, which is as wide as the content up to 320px and
has 16px of padding.

Takes GPUI's style methods.

- `Popover::new(id: impl Into<ElementId>)`: Opens below the middle of its `trigger` by click. `id` is unique among its siblings, and whether it is open is kept under it.
- `.open_on_hover(bool)`: Opens while the pointer rests on the trigger or the panel, and while the trigger has focus, instead of by click.
- `.side(Side)`: The side of the trigger it comes out of: `Side::Bottom`, which is the default, or `Side::Top`.
- `.align(Align)`: How it lines up with the trigger, `Align::Center` by default.
- `.side_offset(impl Into<Pixels>)`: The gap between trigger and panel, which is how long the neck gets. 14px by default.
- `.panel_radius(impl Into<Pixels>)`: The corner radius of the open panel. 16px by default.
- `.goo_strength(f32)`: The blur that melts trigger and panel together, in pixels. More melts more. 8 by default.
- `.trigger(impl FnOnce(&PopoverHandle, &mut Window, &mut App) -> E) where E: IntoElement`: The element that opens it by click, Enter or Space. It can be anything, but should take focus: see `PopoverHandle`.
- `.content(impl FnOnce(&PopoverHandle, &mut Window, &mut App) -> E) where E: IntoElement`: What is in the panel. Only called while the panel shows, so state that should outlast it has to be kept outside.
- `.open(bool)`: Whether it is open, for controlled use.
- `.default_open(bool)`: Whether it starts open when it isn't controlled.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when it opens or closes, or asks to when controlled.
- `.aria_label(impl Into<SharedString>)`: Names the panel for assistive technology.
- `.disabled(bool)`: Stops the trigger from opening it.

**`MorphPopover`** A popover whose panel is uncovered from the corner nearest its trigger, and covered again as it
closes. Nothing in it is scaled or moves.

It goes to the other side of the trigger when there is more room, scrolls when there is too
little, and stays inside the window. A press outside and Escape close it. Opened with the
keyboard it takes the focus, which goes back to the trigger as it closes.

`Styled` applies to the panel, which has no padding of its own.

```rust
use beui::{popover::MorphPopover, prelude::*};
let rename = |_: &mut Window, _: &mut App| {};
MorphPopover::new("options")
    .trigger(|popover, _, _| popover.attach(div().id("open")).child(text("Options")))
    .w_48()
    .p_2()
    .content(move |popover, _, _| {
        let popover = popover.clone();
        div()
            .id("rename")
            .tab_index(0)
            .child(text("Rename"))
            .on_click(move |_, window, cx| {
                rename(window, cx);
                popover.close(window, cx);
            })
    });
```

Takes GPUI's style methods.

- `MorphPopover::new(id: impl Into<ElementId>)`: Opens below its `trigger` by click, in line with its right edge. `id` is unique among its siblings, and whether it is open is kept under it.
- `.side(Side)`: The side it prefers: `Side::Bottom`, which is the default, or `Side::Top`.
- `.align(Align)`: The edge of the trigger it lines up with, `Align::End` by default. It opens from both sides at once with `Align::Center`.
- `.side_offset(impl Into<Pixels>)`: The gap between trigger and panel. 8px by default.
- `.radius(impl Into<Pixels>)`: The panel's corner radius. 16px by default.
- `.shadow(bool)`: Whether the panel has a shadow. It does by default.
- `.on_open_auto_focus(impl Fn(&mut Window, &mut App))`: Called each time it has opened, once its content can take the focus. With this it moves no focus on its own.
- `.initial_focus(&FocusHandle)`: What takes the focus when it is opened with the keyboard, instead of the first thing in it that Tab reaches.
- `.trigger(impl FnOnce(&PopoverHandle, &mut Window, &mut App) -> E) where E: IntoElement`: The element that opens it by click, Enter or Space. It can be anything, but should take focus: see `PopoverHandle`.
- `.content(impl FnOnce(&PopoverHandle, &mut Window, &mut App) -> E) where E: IntoElement`: What is in the panel. Only called while the panel shows, so state that should outlast it has to be kept outside.
- `.open(bool)`: Whether it is open, for controlled use.
- `.default_open(bool)`: Whether it starts open when it isn't controlled.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when it opens or closes, or asks to when controlled.
- `.aria_label(impl Into<SharedString>)`: Names the panel for assistive technology.
- `.disabled(bool)`: Stops the trigger from opening it.

**`PopoverHandle`** What a popover tells its trigger and its content, and how they close it. Clone it into
listeners.

Focus returns to `focus_handle` when the popover closes, so the trigger
should track it: `Button::new("edit").track_focus(&popover.focus_handle)`, or
`attach` for an element of your own. A button also takes
`.opens(HasPopup::Dialog, popover.open)` for assistive technology.

- `open: bool`: Whether the popover is open, to style the trigger by.
- `focus_handle: FocusHandle`: The trigger's focus, for it to track. Without that the trigger can't be reached by keyboard, and doesn't get the focus back on closing.
- `.attach(Stateful<Div>) -> Stateful<Div>`: Makes `element` a button that takes focus and says whether the popover is open. Give it an `aria_label`: assistive technology doesn't name it by the text in it.
- `.close(window: &mut Window, cx: &mut App)`: Closes it, or asks its owner to if it is controlled. Calls `on_open_change` with `false` either way, also when it is closed already.
- `.set_open(open: bool, window: &mut Window, cx: &mut App)`: Opens or closes it. A controlled popover asks its owner to.

</details>

## Preview Rail

Ticks at the edge that show a preview of where they lead.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/preview-rail.still.webp" width="640" alt="Preview Rail, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/preview-rail.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/preview-rail.webp) · `beui::preview_rail` · feature `preview-rail` · difference 0.02, at worst 0.58

```rust
use beui::{
    prelude::*,
    preview_rail::{PreviewRail, PreviewRailItem},
};
PreviewRail::new("sections")
    .item(PreviewRailItem::new("intro", "Introduction").description("What this is about."))
    .item(PreviewRailItem::new("usage", "Usage"))
    .on_active_change(|id, _, _| println!("go to {id}"));
```

<details><summary>All options</summary>

**`PreviewRail`** A navigation rail of thin ticks. The ones near the pointer grow into a pyramid, and a card
beside the rail previews where the nearest one leads.

Children go next to the rail and fill the rest of its width.

Takes GPUI's style methods and children.

- `PreviewRail::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: the rail keeps its selection under it. It is a column of ticks, one per `item`, and draws none without items.
- `.item(PreviewRailItem)`: Adds a tick after the ones that are there.
- `.items(impl IntoIterator<Item = PreviewRailItem>)`: Adds ticks after the ones that are there.
- `.aria_label(impl Into<SharedString>)`: Names the rail for assistive technology. "Section navigation" by default.
- `.orientation(Axis)`: Lays the ticks out in a column, the default, or in a row.
- `.active(Option<impl Into<SharedString>>)`: The id of the selected item, which makes the selection controlled. `None` is the first item.
- `.default_active(impl Into<SharedString>)`: The id of the item that is selected at first. The first item by default.
- `.on_active_change(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the id of an item that is selected.
- `.on_item_select(impl Fn(&PreviewRailItem, &mut Window, &mut App))`: Called with an item that is clicked, in place of opening its address.
- `.render_preview(impl Fn(&PreviewRailItem, &mut Window, &mut App) -> E) where E: IntoElement`: Draws the preview card in place of the item's label and description.
- `.show_preview(bool)`: Whether to show a card beside the hovered or focused tick. On by default.
- `.preview_side(PreviewSide)`: The side of a vertical rail the card goes on. After it by default.
- `.highlight_active(bool)`: Keeps the selected tick lit while none is hovered or focused.
- `.item_size(impl Into<Pixels>)`: The length of each tick's slot along the rail. 24px by default.
- `.rail_style(StyleRefinement)`: Styles the strip that holds the ticks.
- `.preview_style(StyleRefinement)`: Styles the box around the preview card.

**`PreviewRailItem`** One tick of a `PreviewRail`.

- `PreviewRailItem::new(id: impl Into<SharedString>, label: impl Into<SharedString>)`: `id` must be unique in the rail. `label` is the title of the preview card and names the tick for assistive technology.
- `.aria_label(impl Into<SharedString>)`: Names the tick when that should differ from its label.
- `.description(impl Into<SharedString>)`: Muted text under the title in the preview card.
- `.href(impl Into<SharedString>)`: Makes the tick a link. It opens in the system's browser, unless the rail has an `on_item_select` to follow it inside the app.
- `.id() -> &SharedString`: The id given to `new`, which `PreviewRail::on_active_change` reports.
- `.label() -> &SharedString`: The title of the preview card, for use in `PreviewRail::render_preview`.
- `.description_text() -> Option<&SharedString>`: The text set with `description`, for use in `PreviewRail::render_preview`.

**`PreviewSide`** Which side of a vertical rail its preview card is on.

- `Before`: Left of the ticks.
- `After` (default): Right of the ticks.

</details>

## Pull to Refresh

A list that loads again when it is pulled down.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/pull-to-refresh.still.webp" width="640" alt="Pull to Refresh, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/pull-to-refresh.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/pull-to-refresh.webp) · `beui::pull_to_refresh` · feature `pull-to-refresh` · difference 0.15, at worst 0.21

```rust
use beui::{prelude::*, pull_to_refresh::PullToRefresh};
PullToRefresh::new("feed")
    .aria_label("Activity feed")
    .h(px(480.))
    .on_refresh(|_, cx| {
        cx.background_spawn(async {
            // Load what is new.
            Ok::<_, std::io::Error>(())
        })
    })
    .child(text("Nothing new"));
```

<details><summary>All options</summary>

**`PullToRefresh`** A scrolling area that refreshes its content when it is pulled down at the top.

The pull meets more resistance the further it goes. Letting go beyond the threshold starts a
refresh, and an indicator stays at the top until that has finished. Give it a height, and
style it as the scrolling element.

Takes GPUI's style methods and children.

- `PullToRefresh::new(id: impl Into<ElementId>)`: `id` is unique among its siblings. It fills the width of its parent and needs a height of its own, or there is nothing to scroll.
- `.on_refresh(impl Fn(&mut Window, &mut App) -> Task<Result<(), E>>) where E: Debug`: Called when the content is let go beyond the threshold. The refresh is over when the returned task is, and an error is logged. Dropping the element drops the task.
- `.refreshing(bool)`: Shows the indicator while a refresh runs that something else started.
- `.disabled(bool)`: Turns off pulling. The content still scrolls, and `refreshing` still shows.
- `.threshold(impl Into<Pixels>)`: How far the content has to move to refresh, in pixels. 76 by default, and at least 24.
- `.max_pull(impl Into<Pixels>)`: How far the content can move at most, in pixels. 132 by default, and always at least 24 more than the threshold.
- `.hold_distance(impl Into<Pixels>)`: Where the content waits during a refresh, in pixels. 68 by default, and at most the threshold.
- `.pulling_label(impl Into<SharedString>)`: Shown while a pull is short of the threshold, "Pull to refresh" by default.
- `.release_label(impl Into<SharedString>)`: Shown while a pull is beyond the threshold, "Release to refresh" by default.
- `.refreshing_label(impl Into<SharedString>)`: Shown under the indicator during a refresh, "Refreshing" by default.
- `.aria_label(impl Into<SharedString>)`: Names the scrolling area for assistive technology, "Refreshable content" by default.
- `.track_scroll(&ScrollHandle)`: Follows and controls the scrolling, such as for a header that sticks to the top.

</details>

## QR Code

A QR code that builds itself.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/qr-code.still.webp" width="640" alt="QR Code, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/qr-code.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/qr-code.webp) · `beui::qr_code` · feature `qr-code` · difference 0.25, at worst 0.54

```rust
use beui::{
    prelude::*,
    qr_code::{AnimatedQrCode, QrCodeVariant},
};
AnimatedQrCode::new("site", "https://beui.dev").variant(QrCodeVariant::Scan);
```

<details><summary>All options</summary>

**`AnimatedQrCode`** A QR code of rounded dots that builds itself piece by piece. Hiding it plays the build
backwards, from wherever it is.

Cameras need a light `paper` and a dark `ink`, so the colors don't follow the theme.

The default size is right for up to 331 bytes. A longer text needs a larger square, or cameras
can't read the code, and one of more than 2,331 bytes has no code, which leaves the paper empty.
For text that isn't your own, ask `smallest_size` first.

Takes GPUI's style methods.

- `AnimatedQrCode::new(id: impl Into<ElementId>, value: impl Into<SharedString>)`: `value` is the text or address the code holds.
- `AnimatedQrCode::smallest_size(value: &str) -> Option<f32>`: The least `size` at which readers make out the code of `value`, or `None` if no QR code can hold that much.
- `.shown(bool)`: Whether the code is drawn, as by default. Turning it on builds the code and turning it off takes it down. One that starts on is there at once.
- `.variant(QrCodeVariant)`: How the code builds and comes apart, `QrCodeVariant::Swarm` by default. With reduced motion it fades instead.
- `.size(impl Into<Pixels>)`: Side of the square in pixels, with the empty margin a code needs. 296 by default. A narrower parent shrinks it.
- `.origin(x: f32, y: f32)`: Where swarm pieces fly from and where the ripple starts, as fractions of the square. The middle of the bottom edge for a swarm and the centre for a ripple by default.
- `.ink(impl Into<Hsla>)`: Color of the dots.
- `.paper(impl Into<Hsla>)`: Color behind the dots. Keep it light so that cameras can read the code.
- `.aria_label(impl Into<SharedString>)`: What assistive technology reads in place of "QR code for" and the value.
- `.on_settled(impl Fn(bool, &mut Window, &mut App))`: Called when a build or its reverse finishes, with whether the code is now there.

**`QrCodeVariant`** How a code builds.

- `Swarm` (default): Every piece flies in on a curved path.
- `Ripple`: Pieces pop in place behind a spreading ring.
- `Scan`: Pieces drop into place behind a bar sweeping down.
- `Smoke`: Pieces condense out of rising smoke, from the bottom row up.

</details>

## Radio Group

One choice of a few, all in view.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/radio.still.webp" width="640" alt="Radio Group, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/radio.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/radio.webp) · `beui::radio` · feature `radio` · difference 0.00, at worst 0.01

```rust
use beui::{
    prelude::*,
    radio::{RadioGroup, RadioGroupItem},
};
RadioGroup::new("plan")
    .aria_label("Plan")
    .default_value("pro")
    .item(RadioGroupItem::new("starter").label("Starter, free"))
    .item(RadioGroupItem::new("pro").label("Pro, $12/mo"))
    .on_change(|plan, _, _| println!("picked {plan}"));
```

<details><summary>All options</summary>

**`RadioGroup`** Options of which one is picked, with a dot that glides to it.

Tab reaches the picked option, and the arrow keys move from there and pick as they go.

It keeps its own state, starting from `default_value`. Pass
`value` to keep the state yourself.

Takes GPUI's style methods.

- `RadioGroup::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: the picked value is kept under it. Nothing is picked at first.
- `.value(Option<impl Into<SharedString>>)`: The picked value, for controlled use: it then only changes when you pass another one.
- `.default_value(impl Into<SharedString>)`: The value it starts with when it keeps its own state. None by default.
- `.on_change(impl Fn(&SharedString, &mut Window, &mut App))`: Called with an option's value when it is picked, controlled or not.
- `.item(RadioGroupItem)`: Adds an option after the ones that are there.
- `.items(impl IntoIterator<Item = RadioGroupItem>)`: Adds options after the ones that are there.
- `.orientation(Axis)`: Stacks the options, which is the default, or wraps them in a row.
- `.aria_label(impl Into<SharedString>)`: Names the group for assistive technology.
- `.aria_description(impl Into<SharedString>)`: Announces a message shown elsewhere, such as a form error, with the group.
- `.required(bool)`: Has assistive technology say that an option must be picked.
- `.invalid(bool)`: Has assistive technology say that something is wrong with the choice.

**`RadioGroupItem`** An option of a `RadioGroup`.

Takes GPUI's style methods.

- `RadioGroupItem::new(value: impl Into<SharedString>)`: `value` is what the group takes when this is picked. It must be unique in the group.
- `.label(impl Into<SharedString>)`: Text beside the circle, which also names it for assistive technology.
- `.description(impl Into<SharedString>)`: Supporting text under the label, announced after the name.
- `.disabled(bool)`: Dims the option and stops it from being picked.
- `.track_focus(&FocusHandle)`: Uses your focus handle, to focus the option from code.

</details>

## Range Slider

A number on a track, in six designs.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/range-slider.still.webp" width="640" alt="Range Slider, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/range-slider.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/range-slider.webp) · `beui::range_slider` · feature `range-slider` · difference 0.07, at worst 0.10

```rust
use beui::{prelude::*, range_slider::RangeSlider};
RangeSlider::new("volume")
    .aria_label("Volume")
    .default_value(40.)
    .step(5.)
    .on_change(|volume, _, _| println!("volume: {volume}"));
```

> Inline Range Slider keeps its fill under the thumb with reduced motion. beUI's fill lags one step behind.

<details><summary>All options</summary>

**`RangeSlider`** A slider with a dot per step and a thin thumb that grows as it is grabbed.

Press or drag anywhere on it, or use the arrow keys, Page Up and Down, Home and End. Like all
sliders here it keeps its own value, starting from `default_value`.
Pass `value` to keep the value yourself.

Takes GPUI's style methods.

- `RangeSlider::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: the value is kept under it. It goes from 0 to 100 in steps of 1.
- `.show_ticks(bool)`: Whether to draw a dot at each step, when there are at most 50. On by default.
- `.value(f64)`: The value, for controlled use: it then only moves when you pass another one.
- `.default_value(f64)`: The value it starts from when it keeps its own. 0 by default.
- `.on_change(impl Fn(f64, &mut Window, &mut App))`: Called with the snapped value on every step of a drag and on every key press.
- `.min(f64)`: The lowest value. 0 by default.
- `.max(f64)`: The highest value, which can be reached even when the steps don't land on it. 100 by default.
- `.step(f64)`: The distance between the values it can take. 1 by default.
- `.disabled(bool)`: Dims the slider and stops it from taking input.
- `.aria_label(impl Into<SharedString>)`: Names the slider for assistive technology.
- `.format_value_text(impl Fn(f64) -> S) where S: Into<SharedString>`: What assistive technology says instead of the bare number, such as "72.5 kg".
- `.sound(bool)`: Plays a tiny tick per step, higher towards the maximum.
- `.track_focus(&FocusHandle)`: Uses your focus handle, to focus the slider from code.

**`BubbleSlider`** A slider whose value pops out of the thumb in a bubble while you hold it. The bubble leans and
squashes with the speed of the drag, and settles upright when it stops.

```rust
use beui::{prelude::*, range_slider::BubbleSlider};
BubbleSlider::new("zoom")
    .aria_label("Zoom")
    .format(|value| format!("{value}%"));
```

Takes GPUI's style methods.

- `BubbleSlider::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: the value is kept under it. It goes from 0 to 100 in steps of 1.
- `.format(impl Fn(f64) -> S) where S: Into<SharedString>`: Writes the value in the bubble, which is the bare number otherwise. Assistive technology says the same.
- `.value(f64)`: The value, for controlled use: it then only moves when you pass another one.
- `.default_value(f64)`: The value it starts from when it keeps its own. 0 by default.
- `.on_change(impl Fn(f64, &mut Window, &mut App))`: Called with the snapped value on every step of a drag and on every key press.
- `.min(f64)`: The lowest value. 0 by default.
- `.max(f64)`: The highest value, which can be reached even when the steps don't land on it. 100 by default.
- `.step(f64)`: The distance between the values it can take. 1 by default.
- `.disabled(bool)`: Dims the slider and stops it from taking input.
- `.aria_label(impl Into<SharedString>)`: Names the slider for assistive technology.
- `.format_value_text(impl Fn(f64) -> S) where S: Into<SharedString>`: What assistive technology says instead of the bare number, such as "72.5 kg".
- `.sound(bool)`: Plays a tiny tick per step, higher towards the maximum.
- `.track_focus(&FocusHandle)`: Uses your focus handle, to focus the slider from code.

**`FluidSlider`** A slider without a thumb: the whole pill is the control. The fill glides to the new value
behind a round cap, and the text is inverted wherever the fill has covered it.

```rust
use beui::{prelude::*, range_slider::FluidSlider};
FluidSlider::new("brightness")
    .label("Brightness")
    .default_value(35.);
```

Takes GPUI's style methods.

- `FluidSlider::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: the value is kept under it. It goes from 0 to 100 in steps of 1, and shows the value with a percent sign.
- `.label(impl Into<SharedString>)`: Text on the left, which also names the slider for assistive technology.
- `.format(impl Fn(f64) -> S) where S: Into<SharedString>`: Formats the value on the right, which has a percent sign otherwise.
- `.value(f64)`: The value, for controlled use: it then only moves when you pass another one.
- `.default_value(f64)`: The value it starts from when it keeps its own. 0 by default.
- `.on_change(impl Fn(f64, &mut Window, &mut App))`: Called with the snapped value on every step of a drag and on every key press.
- `.min(f64)`: The lowest value. 0 by default.
- `.max(f64)`: The highest value, which can be reached even when the steps don't land on it. 100 by default.
- `.step(f64)`: The distance between the values it can take. 1 by default.
- `.disabled(bool)`: Dims the slider and stops it from taking input.
- `.aria_label(impl Into<SharedString>)`: Names the slider for assistive technology.
- `.format_value_text(impl Fn(f64) -> S) where S: Into<SharedString>`: What assistive technology says instead of the bare number, such as "72.5 kg".
- `.sound(bool)`: Plays a tiny tick per step, higher towards the maximum.
- `.track_focus(&FocusHandle)`: Uses your focus handle, to focus the slider from code.

**`InlineSlider`** A slider with its label and value inside the track. The thumb parts around them, so that they
stay readable as it passes, and comes to rest on one of ten evenly spaced stops.

```rust
use beui::{prelude::*, range_slider::InlineSlider};
InlineSlider::new("size")
    .label("Icon size")
    .min(8.)
    .max(128.)
    .step(8.)
    .default_value(48.)
    .format_value_text(|size| format!("{size} pixels"));
```

Takes GPUI's style methods.

- `InlineSlider::new(id: impl Into<ElementId>)`: Its `step` rounds the values of the stops. A drag passes through the values between them, with as many decimals as the step has.
- `.label(impl Into<SharedString>)`: Short text on the left, which also names the slider for assistive technology.
- `.format(impl Fn(f64) -> S) where S: Into<SharedString>`: Formats the value on the right.
- `.show_ticks(bool)`: Whether to draw a dot at each stop that isn't behind text. On by default.
- `.value(f64)`: The value, for controlled use: it then only moves when you pass another one.
- `.default_value(f64)`: The value it starts from when it keeps its own. 0 by default.
- `.on_change(impl Fn(f64, &mut Window, &mut App))`: Called with the snapped value on every step of a drag and on every key press.
- `.min(f64)`: The lowest value. 0 by default.
- `.max(f64)`: The highest value, which can be reached even when the steps don't land on it. 100 by default.
- `.step(f64)`: The distance between the values it can take. 1 by default.
- `.disabled(bool)`: Dims the slider and stops it from taking input.
- `.aria_label(impl Into<SharedString>)`: Names the slider for assistive technology.
- `.format_value_text(impl Fn(f64) -> S) where S: Into<SharedString>`: What assistive technology says instead of the bare number, such as "72.5 kg".
- `.sound(bool)`: Plays a tiny tick per step, higher towards the maximum.
- `.track_focus(&FocusHandle)`: Uses your focus handle, to focus the slider from code.

**`RulerSlider`** A scale that scrolls under a fixed needle. A flick carries on and settles on the nearest tick.

```rust
use beui::{prelude::*, range_slider::RulerSlider};
RulerSlider::new("weight")
    .aria_label("Weight")
    .min(40.)
    .max(120.)
    .step(0.5)
    .major_every(10)
    .unit("kg")
    .default_value(72.5);
```

Takes GPUI's style methods.

- `RulerSlider::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: the value is kept under it. It goes from 0 to 100 in steps of 1, 14px apart.
- `.gap(impl Into<Pixels>)`: Pixels between two steps. 14 by default.
- `.major_every(usize)`: Makes every nth tick tall and gives it a label. 5 by default, and 0 for none.
- `.unit(impl Into<SharedString>)`: A unit after the value, which assistive technology says too.
- `.value(f64)`: The value, for controlled use: it then only moves when you pass another one.
- `.default_value(f64)`: The value it starts from when it keeps its own. 0 by default.
- `.on_change(impl Fn(f64, &mut Window, &mut App))`: Called with the snapped value on every step of a drag and on every key press.
- `.min(f64)`: The lowest value. 0 by default.
- `.max(f64)`: The highest value, which can be reached even when the steps don't land on it. 100 by default.
- `.step(f64)`: The distance between the values it can take. 1 by default.
- `.disabled(bool)`: Dims the slider and stops it from taking input.
- `.aria_label(impl Into<SharedString>)`: Names the slider for assistive technology.
- `.format_value_text(impl Fn(f64) -> S) where S: Into<SharedString>`: What assistive technology says instead of the bare number, such as "72.5 kg".
- `.sound(bool)`: Plays a tiny tick per step, higher towards the maximum.
- `.track_focus(&FocusHandle)`: Uses your focus handle, to focus the slider from code.

**`WaveSlider`** An equalizer: bars rise into a crest around the value and fall back as it passes. Bars up to
the value are filled.

```rust
use beui::{prelude::*, range_slider::WaveSlider};
WaveSlider::new("gain")
    .aria_label("Gain")
    .default_value(45.);
```

Takes GPUI's style methods.

- `WaveSlider::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: the value is kept under it. It goes from 0 to 100 in steps of 1, over 32 bars.
- `.bars(usize)`: How many bars there are. 32 by default.
- `.value(f64)`: The value, for controlled use: it then only moves when you pass another one.
- `.default_value(f64)`: The value it starts from when it keeps its own. 0 by default.
- `.on_change(impl Fn(f64, &mut Window, &mut App))`: Called with the snapped value on every step of a drag and on every key press.
- `.min(f64)`: The lowest value. 0 by default.
- `.max(f64)`: The highest value, which can be reached even when the steps don't land on it. 100 by default.
- `.step(f64)`: The distance between the values it can take. 1 by default.
- `.disabled(bool)`: Dims the slider and stops it from taking input.
- `.aria_label(impl Into<SharedString>)`: Names the slider for assistive technology.
- `.format_value_text(impl Fn(f64) -> S) where S: Into<SharedString>`: What assistive technology says instead of the bare number, such as "72.5 kg".
- `.sound(bool)`: Plays a tiny tick per step, higher towards the maximum.
- `.track_focus(&FocusHandle)`: Uses your focus handle, to focus the slider from code.

</details>

## Scroll Animation

Smooth scrolling, a bar for progress, parallax, and content that appears as it comes into view.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/scroll-animation.still.webp" width="640" alt="Scroll Animation, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/scroll-animation.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/scroll-animation.webp) · `beui::scroll_animation` · feature `scroll-animation` · difference 0.02, at worst 0.04

```rust
use beui::{prelude::*, scroll_animation::Parallax};
let scroll = gpui::ScrollHandle::new();
Parallax::new("backdrop")
    .container(&scroll)
    .speed(-0.6)
    .child(gpui::img("mountains.jpg"));
```

<details><summary>All options</summary>

**`Parallax`** Drifts its children as they scroll through view, so that they seem nearer or farther than the
rest. With reduced motion they stay where they are.

Takes GPUI's style methods and children.

- `Parallax::new(id: impl Into<ElementId>)`: `id` is unique among its siblings. It drifts up and down by 30px each way.
- `.speed(f32)`: How far it drifts, in hundreds of pixels each way. Positive moves with the scroll like something near, negative against it like something far. 0.1 to 0.5 reads best.
- `.axis(ParallaxAxis)`: The direction it drifts in, `ParallaxAxis::Y` by default. Either way it follows vertical scrolling.
- `.container(impl Into<ScrollSource>)`: What it scrolls in. By default the `SmoothScroll` around it, or else the window.
- `.spring(bool)`: Whether the drift trails the scroll, as it does by default, or stays exactly with it.

**`ScrollProgress`** Shows how far something has scrolled, as a bar along an edge of its positioned parent or as a
ring. It trails the scroll softly.

```rust
use beui::{prelude::*, scroll_animation::ScrollProgress};
let scroll = gpui::ScrollHandle::new();
div()
    .relative()
    .child(
        div()
            .id("article")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&scroll),
    )
    .child(ScrollProgress::bar("read").container(&scroll));
```

Takes GPUI's style methods.

- `ScrollProgress::bar(id: impl Into<ElementId>)`: A bar 2px high along the top of its positioned parent. `id` is unique among its siblings.
- `ScrollProgress::circle(id: impl Into<ElementId>)`: A ring 40px across, in its own text color or the theme's foreground. `id` is unique among its siblings.
- `.container(impl Into<ScrollSource>)`: What it follows. By default the `SmoothScroll` around it. Without either it stays empty.
- `.progress(f32)`: Shows this value, from 0 to 1, instead of a scroll position.
- `.spring(bool)`: Whether it trails the scroll, as it does by default, or stays exactly with it. It never trails with reduced motion.
- `.position(ScrollProgressEdge)`: The edge the bar sits on, `ScrollProgressEdge::Top` by default. Does nothing for a ring.
- `.height(impl Into<Pixels>)`: The bar's thickness, 2px by default. Does nothing for a ring.
- `.size(impl Into<Pixels>)`: The ring's diameter, 40px by default. Does nothing for a bar.
- `.thickness(impl Into<Pixels>)`: How wide the ring's line is, 3px by default. Does nothing for a bar.

**`ScrollReveal`** Fades, slides and sharpens its children in when they scroll into view. With reduced motion they
only fade.

```rust
use beui::{prelude::*, scroll_animation::ScrollReveal};
let scroll = gpui::ScrollHandle::new();
ScrollReveal::new("quote")
    .container(&scroll)
    .child(text("Worth the wait."));
```

Takes GPUI's style methods and children.

- `ScrollReveal::new(id: impl Into<ElementId>)`: `id` is unique among its siblings. Its children are hidden, but take their room, until 30% of it is in view.
- `.y(impl Into<Pixels>)`: How many pixels it slides up, 16 by default.
- `.blur(impl Into<Pixels>)`: How blurred it starts, 8px by default.
- `.duration(Duration)`: How long the children take to come in, 600ms by default.
- `.delay(Duration)`: How long it waits once it is in view, not at all by default.
- `.once(bool)`: Whether it stays once revealed, as it does by default, or hides again out of view.
- `.amount(f32)`: How much of it has to show, from 0 for any part to 1 for all of it. 0.3 by default.
- `.container(impl Into<ScrollSource>)`: What it scrolls in. By default the `SmoothScroll` around it, or else the window.

**`ScrollTo`** A button that glides a `SmoothScroll` to a place in it. It has no look
of its own.

```rust
use beui::{prelude::*, scroll_animation::ScrollTo};
ScrollTo::new("top")
    .to(px(0.))
    .child(text("Back to top").id("label"));
```

Takes GPUI's style methods and children.

- `ScrollTo::new(id: impl Into<ElementId>)`: `id` is unique among its siblings. A press scrolls to the start, unless `to` names another place.
- `.to(impl Into<ScrollTarget>)`: An offset, or the name of a `scroll_target`. The start by default.
- `.offset(Pixels)`: Added to the target, for example to clear something that covers the top.
- `.duration(Duration)`: How long it takes, in place of the scroll box's own duration.
- `.container(&SmoothScrollHandle)`: What it scrolls. By default the `SmoothScroll` around it; without either it does nothing.
- `.track_focus(&FocusHandle)`: Uses this handle instead of one of its own, to focus the button from code.
- `.disabled(bool)`: Takes no presses and no focus from Tab. It looks the same, so change its style yourself.
- `.aria_label(impl Into<SharedString>)`: Names it for a screen reader. Text in it does that too if it has an id.

**`SmoothScroll`** A box that scrolls its children, and glides where the wheel, the keyboard or a
`ScrollTo` sends it. Give it a height, or a width when it is
`horizontal`.

Components inside find it by themselves; from elsewhere, use a `SmoothScrollHandle`. With
reduced motion it scrolls as any other box. The arrow, page, Home and End keys work while it or
something in it has focus, which a press gives it.

```rust
use beui::{prelude::*, scroll_animation::SmoothScroll};
SmoothScroll::new("notes")
    .h_64()
    .children((1..=16).map(|n| text(format!("Section {n}"))));
```

Takes GPUI's style methods and children.

- `SmoothScroll::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: how far it has scrolled is kept under it. It scrolls up and down.
- `.track_scroll(&SmoothScrollHandle)`: Uses this handle instead of one of its own, to read and drive the scrolling from elsewhere.
- `.track_focus(&FocusHandle)`: Uses this handle instead of one of its own, which isn't a tab stop. Where nothing inside takes focus, give it one that is, so that the keys can be reached without a pointer.
- `.duration(Duration)`: How long it takes to get anywhere, 1.2 seconds by default.
- `.lerp(f32)`: The share of the remaining way it covers every sixtieth of a second, 0.1 by default. Only used when the `duration` is zero.
- `.horizontal(bool)`: Scrolls sideways instead of up and down, also with a vertical wheel. Children still stack, so give it a single one that is a row.
- `.wheel_multiplier(f32)`: How many times as far a mouse wheel or trackpad scrolls, 1 by default. A finger on a touchscreen always moves the content along with it.
- `.pinned(impl IntoElement)`: Adds an absolutely positioned child that stays in place while the others scroll beneath it, for what beUI makes `sticky`. It takes no room, so leave some in the content.

**`ScrollToOptions`** How `SmoothScrollHandle::scroll_to` gets to its target. The default glides right there, in the
box's own duration.

- `offset: Pixels`: Added to the target, for example to clear something that covers the top.
- `immediate: bool`: Jumps there instead of gliding.
- `duration: Option<Duration>`: How long it takes, in place of the `SmoothScroll`'s own duration.

**`SmoothScrollHandle`** Reads and drives a `SmoothScroll`. Cheap to clone.

- `SmoothScrollHandle::new()`: Moves nothing until it is given to a box with `SmoothScroll::track_scroll`. Keep it with your state, one for each box.
- `SmoothScrollHandle::enclosing() -> Option<Self>`: The handle of the `SmoothScroll` around the component that is being rendered.
- `.scroll_handle() -> &ScrollHandle`: GPUI's own handle for the element that scrolls.
- `.scroll(&App) -> Pixels`: How far it has scrolled along its axis.
- `.progress(&App) -> f32`: How far it has scrolled, from 0 to 1.
- `.velocity(&App) -> f32`: How fast it scrolls, in pixels per sixtieth of a second. Negative towards the start.
- `.scroll_to(target: impl Into<ScrollTarget>, options: ScrollToOptions, window: &mut Window, cx: &mut App)`: Glides to `target`, or jumps there with reduced motion. Does nothing for a name that no `scroll_target` inside has.

**`ScrollSource`** What a scroll-driven component follows: the `ScrollHandle` of an element that scrolls, or
the handle of a `SmoothScroll`.

Made from `&ScrollHandle`, `&SmoothScrollHandle` with `.into()`.

- `scroll_target(name: impl Into<SharedString>, child: impl IntoElement) -> impl IntoElement`: Names `child` as a place to scroll to in the `SmoothScroll` around it. A `name` that starts with `#` is never found.

**`ParallaxAxis`** The direction a `Parallax` drifts in while the page scrolls up or down.

- `X`: Sideways: while the page scrolls down, to the left with a positive speed.
- `Y` (default): Up and down, along with the scroll or against it.

**`ScrollProgressEdge`** The edge a `ScrollProgress` bar sits on.

- `Top` (default): The top edge of the positioned parent.
- `Bottom`: The bottom edge of the positioned parent.

**`ScrollTarget`** Where to scroll to: an offset in pixels, or the name of a `scroll_target`.

Made from `Pixels`, `&str`, `SharedString` with `.into()`.

- `Offset(Pixels)`: Pixels from the start of the content, kept within how far it can scroll.
- `Named(SharedString)`: The name of a `scroll_target`. A `#` before it is ignored, and an unknown name scrolls nowhere.

</details>

## Select

One choice from a list that opens.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/select.still.webp" width="640" alt="Select, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/select.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/select.webp) · `beui::select` · feature `select` · difference 0.01, at worst 0.43

```rust
use beui::{
    prelude::*,
    select::{Select, SelectItem},
};
Select::new("framework")
    .placeholder("Pick a framework")
    .item(SelectItem::new("next").label("Next.js"))
    .item(SelectItem::new("astro").label("Astro"))
    .default_value("next")
    .on_change(|value, _, _| println!("{value}"));
```

> Popover and Select leave out three beUI bugs. A hover popover reopens on Escape; the closed panel swallows the hover of its trigger; a list's highlight flies in from the corner on first opening.

> Select and Dropdown Menu take the focus with reduced motion too. In beUI they do not, so typing to find a row and the arrow keys do nothing.

> Select can be used by keyboard with reduced motion. In beUI the focus never reaches its list.

<details><summary>All options</summary>

**`Select`** A button that shows the chosen option and unfolds a list of all of them. The list grows out of
the button's edge and then pulls away from it. Opened or closed by a key it does so at once.

The arrow keys, Home, End and typing move between options. The list opens above the button
when there is more room, and scrolls when there is too little.

`Styled` applies to the box around the button. The button fills it, and it fills its parent
unless you give it a width.

Takes GPUI's style methods.

- `Select::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: the chosen value is kept under it. Nothing is chosen at first.
- `.open(bool)`: Whether the list is open, for controlled use, such as to keep only one of several open.
- `.default_open(bool)`: Whether the list starts open when it isn't controlled.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when the list opens or closes, or asks to when controlled.
- `.list_height(impl Into<Pixels>)`: Scrolls the options within this height, even if there is room for more of them.
- `.trigger_style(impl FnOnce(StyleRefinement) -> StyleRefinement)`: Styles the button: `.trigger_style(|trigger| trigger.h_9())`. Its corners are its own.
- `.trigger_content(impl FnOnce(AnyElement, &mut Window, &mut App) -> E) where E: IntoElement`: Puts more than the value into the button. The function gets the value to place, which fills the room it is given in a row.
- `.panel_style(impl FnOnce(StyleRefinement) -> StyleRefinement)`: Styles the list's panel: `.panel_style(|panel| panel.max_h(px(240.)))`. It is as wide as the button unless you say otherwise.
- `.item(SelectItem)`: Adds an option after the ones that are there.
- `.items(impl IntoIterator<Item = SelectItem>)`: Adds options after the ones that are there.
- `.value(Option<impl Into<SharedString>>)`: The chosen value, for controlled use. `None`, or one that no option has, shows the placeholder.
- `.default_value(impl Into<SharedString>)`: The value it starts with when it isn't controlled.
- `.on_change(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the value of the option that is picked.
- `.placeholder(impl Into<SharedString>)`: Shown while nothing is chosen. "Select" by default.
- `.disabled(bool)`: Dims the button and keeps the list closed.
- `.sound(bool)`: Plays a soft sweep as the list opens and closes, and a tick for a pick.
- `.tabular()`: Gives all digits the same width, for options that are numbers or times.
- `.aria_label(impl Into<SharedString>)`: Says what is being chosen, for assistive technology.

**`MorphSelect`** A select whose button itself grows into the panel, and shrinks back when it closes. Opened or
closed by a key it does so at once.

The panel covers what is below the button, whatever room there is. For long lists and buttons
near the end of the window use `Select`.

`Styled` applies to the box around the button, which is 40px high.

```rust
use beui::{
    prelude::*,
    select::{MorphSelect, SelectItem},
};
MorphSelect::new("framework")
    .placeholder("Pick a framework")
    .item(SelectItem::new("next").label("Next.js"))
    .item(SelectItem::new("astro").label("Astro"));
```

Takes GPUI's style methods.

- `MorphSelect::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: the chosen value is kept under it. Nothing is chosen at first.
- `.item(SelectItem)`: Adds an option after the ones that are there.
- `.items(impl IntoIterator<Item = SelectItem>)`: Adds options after the ones that are there.
- `.value(Option<impl Into<SharedString>>)`: The chosen value, for controlled use. `None`, or one that no option has, shows the placeholder.
- `.default_value(impl Into<SharedString>)`: The value it starts with when it isn't controlled.
- `.on_change(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the value of the option that is picked.
- `.placeholder(impl Into<SharedString>)`: Shown while nothing is chosen. "Select" by default.
- `.disabled(bool)`: Dims the button and keeps the list closed.
- `.sound(bool)`: Plays a soft sweep as the list opens and closes, and a tick for a pick.
- `.tabular()`: Gives all digits the same width, for options that are numbers or times.
- `.aria_label(impl Into<SharedString>)`: Says what is being chosen, for assistive technology.

**`SelectItem`** An option of a `Select` or a `MorphSelect`.

Takes GPUI's style methods and children.

- `SelectItem::new(value: impl Into<SharedString>)`: `value` is what the select reports, and has to be different for every option.
- `.label(impl Into<SharedString>)`: The option's text, which the button shows too and typing matches. Without one that is the value.
- `.disabled(bool)`: Dims the option. The pointer and the keyboard pass over it.

</details>

## Shader Background

Moving backgrounds, such as gradients, waves and dots.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/shader-background.still.webp" width="640" alt="Shader Background, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/shader-background.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/shader-background.webp) · `beui::shader_background` · feature `shader-background` · difference 0.11, at worst 0.13

```rust
use beui::{
    prelude::*,
    shader_background::{MeshGradient, ShaderBackground},
};
ShaderBackground::new(
    "background",
    MeshGradient::new()
        .colors([rgb(0xe0eaff), rgb(0x241d9a), rgb(0xf75092)])
        .swirl(0.3),
)
.speed(0.4);
```

<details><summary>All options</summary>

**`ShaderBackground`** Fills its place with one of the shaders, such as a `MeshGradient`, and moves it.

It fills its parent unless it is given a size, and takes children, which go on top. With
reduced motion it stands still, and out of sight too.

Takes GPUI's style methods and children.

- `ShaderBackground::new(id: impl Into<ElementId>, shader: impl Into<Shader>)`: `shader` is one of the variants with its settings, such as `Warp::new()`, or `Warp::new().swirl(0.2)`. `id` is unique among its siblings.
- `.speed(f32)`: How fast it moves: 0 stops it, and below 0 it runs backwards. Every variant has its own default. The still ones, such as `DotGrid`, ignore this.
- `.frame(f32)`: The moment to start at, in milliseconds. Changing it jumps there.
- `.fit(ShaderFit)`: How the shader's box fits the element. Every variant has its own default: `ShaderFit::None` for patterns without an end, and `ShaderFit::Contain` for the others.
- `.scale(f32)`: Zooms the picture: 2 makes it twice as large. Every variant has its own default.
- `.rotation(f32)`: Turns the picture, in degrees.
- `.origin(x: f32, y: f32)`: The point of the box that stays put as the element changes size, from 0 to 1. The middle by default.
- `.offset(x: f32, y: f32)`: Moves the picture, as a fraction of its box, from -1 to 1.
- `.world_size(width: f32, height: f32)`: The box's size in pixels, before it is fitted. 0 follows the element.

**`Shader`** A variant of `ShaderBackground` with its settings. Made from `MeshGradient` and the others.

Made from `MeshGradient`, `GrainGradient`, `DotGrid`, `DotOrbit`, `Warp`, `Waves`, `Water`, `Voronoi`, `Swirl`, `SmokeRing`, `StaticRadialGradient`, `NeuroNoise`, `Metaballs`, `GodRays`, `Spiral`, `Dithering`, `PulsingBorder`, `ColorPanels`, `StaticMeshGradient`, `SimplexNoise`, `PerlinNoise` with `.into()`.

**`variants::MeshGradient`** Spots of color that flow into each other.

- `variants::MeshGradient::new()`: A finished look, with the default of every setting. Give it to `ShaderBackground::new`.
- `.colors(impl IntoIterator<Item = impl Into<Rgba>>)`: The spots, up to 10.
- `.distortion(f32)`: How much noise bends it, from 0 to 1.
- `.swirl(f32)`: How much it swirls, from 0 to 1.
- `.grain_mixer(f32)`: Grain between the colors, from 0 to 1.
- `.grain_overlay(f32)`: Black and white grain on top, from 0 to 1.

**`variants::GrainGradient`** Grainy gradients in seven shapes.

- `variants::GrainGradient::new()`: A finished look, with the default of every setting. Give it to `ShaderBackground::new`.
- `.colors(impl IntoIterator<Item = impl Into<Rgba>>)`: The gradient, up to 7 colors.
- `.color_back(impl Into<Rgba>)`: The background.
- `.softness(f32)`: 0 for hard edges between the colors, 1 for a smooth gradient.
- `.intensity(f32)`: Distortion between the colors, from 0 to 1.
- `.noise(f32)`: Grain on top, from 0 to 1.
- `.shape(GrainShape)`: What the gradient fills.

**`variants::DotGrid`** A still grid of small shapes.

- `variants::DotGrid::new()`: A finished look, with the default of every setting. Give it to `ShaderBackground::new`.
- `.color_back(impl Into<Rgba>)`: The background.
- `.color_fill(impl Into<Rgba>)`: The shapes.
- `.color_stroke(impl Into<Rgba>)`: The outline of the shapes, which only shows when `stroke_width` is above 0.
- `.size(f32)`: How far a shape reaches from its middle, in pixels.
- `.gap_x(f32)`: Pixels from one column to the next.
- `.gap_y(f32)`: Pixels from one row to the next.
- `.stroke_width(f32)`: The width of the outline in pixels, around the shape's size.
- `.size_range(f32)`: How much the sizes vary, from 0 to 1.
- `.opacity_range(f32)`: How much the opacities vary, from 0 to 1.
- `.shape(DotShape)`: The shape of every dot.

**`variants::DotOrbit`** Dots that each circle around their place in a grid.

- `variants::DotOrbit::new()`: A finished look, with the default of every setting. Give it to `ShaderBackground::new`.
- `.colors(impl IntoIterator<Item = impl Into<Rgba>>)`: The dots, up to 10 colors.
- `.color_back(impl Into<Rgba>)`: The background.
- `.size(f32)`: The size of the dots, from 0 to 1.
- `.size_range(f32)`: How much the sizes vary, from 0 to 1.
- `.spreading(f32)`: How far the dots move, from 0 to 1.
- `.steps_per_color(f32)`: How many shades each color gives, from 1 to 4.

**`variants::Warp`** Fields of color bent by noise and swirls, like smoke or marble.

- `variants::Warp::new()`: A finished look, with the default of every setting. Give it to `ShaderBackground::new`.
- `.colors(impl IntoIterator<Item = impl Into<Rgba>>)`: The gradient, up to 10 colors.
- `.proportion(f32)`: Which colors get more room: 0.5 for all the same.
- `.softness(f32)`: 0 for hard edges between the colors, 1 for a smooth gradient.
- `.distortion(f32)`: How much noise bends it, from 0 to 1.
- `.swirl(f32)`: How much it swirls, from 0 to 1.
- `.swirl_iterations(f32)`: How many swirls there are on top of each other, up to 20.
- `.shape_scale(f32)`: The size of the shape underneath, from 0 to 1.
- `.shape(WarpShape)`: The picture that is bent.

**`variants::Waves`** Still lines, from zigzags to waves.

- `variants::Waves::new()`: A finished look, with the default of every setting. Give it to `ShaderBackground::new`.
- `.color_front(impl Into<Rgba>)`: The lines.
- `.color_back(impl Into<Rgba>)`: The background.
- `.shape(f32)`: 0 for zigzags, 1 for waves, 2 and 3 for irregular ones, and anything between.
- `.frequency(f32)`: How close together the waves of a line are, from 0 to 2.
- `.amplitude(f32)`: How high the waves of a line are, from 0 for straight lines to 1.
- `.spacing(f32)`: The space between two lines, from 0 to 2.
- `.proportion(f32)`: How much of the picture is line, from 0 to 1.
- `.softness(f32)`: 0 for sharp lines, 1 for blurred ones.

**`variants::Water`** Light on the surface of water.

beUI's can also ripple an image. That isn't supported here.

- `variants::Water::new()`: A finished look, with the default of every setting. Give it to `ShaderBackground::new`.
- `.color_back(impl Into<Rgba>)`: The background.
- `.color_highlight(impl Into<Rgba>)`: The light.
- `.highlights(f32)`: How strong the highlights are, from 0 to 1.
- `.layering(f32)`: How strong a second layer of light is, from 0 to 1.
- `.waves(f32)`: How much waves bend the light, from 0 to 1.
- `.size(f32)`: The size of the pattern, from 0.01 to 7.

**`variants::Voronoi`** Moving cells with borders between them.

- `variants::Voronoi::new()`: A finished look, with the default of every setting. Give it to `ShaderBackground::new`.
- `.colors(impl IntoIterator<Item = impl Into<Rgba>>)`: The cells, up to 5 colors.
- `.color_glow(impl Into<Rgba>)`: Shines from the edges of the cells when `glow` is above 0.
- `.color_gap(impl Into<Rgba>)`: The borders.
- `.steps_per_color(f32)`: How many shades each color gives, from 1 to 3.
- `.distortion(f32)`: How far the cells move, from 0 to 0.5.
- `.gap(f32)`: The width of the borders, from 0 to 0.1.
- `.glow(f32)`: How strongly the cells shine from their edges, from 0 to 1.

**`variants::Swirl`** Bands of color that twist around the middle.

- `variants::Swirl::new()`: A finished look, with the default of every setting. Give it to `ShaderBackground::new`.
- `.colors(impl IntoIterator<Item = impl Into<Rgba>>)`: The bands, up to 10 colors.
- `.color_back(impl Into<Rgba>)`: The background.
- `.band_count(f32)`: How many bands there are, up to 15. 0 makes rings.
- `.twist(f32)`: How much the bands twist, from 0 for straight ones to 1.
- `.center(f32)`: How far from the middle the bands begin, from 0 to 1.
- `.proportion(f32)`: Which colors get more room: 0.5 for all the same.
- `.softness(f32)`: 0 for hard edges between the colors, 1 for a smooth gradient.
- `.noise_frequency(f32)`: How fine the noise is, from 0 to 1.
- `.noise(f32)`: How much noise bends the bands, from 0 to 1.

**`variants::SmokeRing`** A ring of smoke.

- `variants::SmokeRing::new()`: A finished look, with the default of every setting. Give it to `ShaderBackground::new`.
- `.colors(impl IntoIterator<Item = impl Into<Rgba>>)`: The smoke, up to 10 colors.
- `.color_back(impl Into<Rgba>)`: The background.
- `.noise_scale(f32)`: How fine the noise is, from 0.01 to 5.
- `.noise_iterations(f32)`: How detailed the noise is, from 1 to 8.
- `.radius(f32)`: The size of the ring, from 0 to 1.
- `.thickness(f32)`: How far the smoke reaches out from the ring, from 0.01 to 1.
- `.inner_shape(f32)`: How much of the inside is filled, from 0 to 4.

**`variants::StaticRadialGradient`** A still radial gradient whose focus can be off its middle.

- `variants::StaticRadialGradient::new()`: A finished look, with the default of every setting. Give it to `ShaderBackground::new`.
- `.colors(impl IntoIterator<Item = impl Into<Rgba>>)`: The gradient, up to 10 colors.
- `.color_back(impl Into<Rgba>)`: The background.
- `.radius(f32)`: The size of the gradient, from 0 to 3.
- `.focal_distance(f32)`: How far the focus is from the middle, from 0 to 3.
- `.focal_angle(f32)`: Where the focus is, in degrees.
- `.falloff(f32)`: How the gradient fades, from -1 to 1. 0 is linear.
- `.mixing(f32)`: 0 for hard stripes, 1 for a smooth gradient.
- `.distortion(f32)`: How wavy it is, from 0 to 1.
- `.distortion_shift(f32)`: Where it is wavy, from -1 to 1.
- `.distortion_freq(f32)`: How many waves there are, up to 20.
- `.grain_mixer(f32)`: Grain between the colors, from 0 to 1.
- `.grain_overlay(f32)`: Black and white grain on top, from 0 to 1.

**`variants::NeuroNoise`** A glowing web of soft lines.

- `variants::NeuroNoise::new()`: A finished look, with the default of every setting. Give it to `ShaderBackground::new`.
- `.color_front(impl Into<Rgba>)`: The highlights.
- `.color_mid(impl Into<Rgba>)`: The lines.
- `.color_back(impl Into<Rgba>)`: The background.
- `.brightness(f32)`: How bright the crossings are, from 0 to 1.
- `.contrast(f32)`: How dark it is between the lines, from 0 to 1.

**`variants::Metaballs`** Balls that merge as they meet.

- `variants::Metaballs::new()`: A finished look, with the default of every setting. Give it to `ShaderBackground::new`.
- `.colors(impl IntoIterator<Item = impl Into<Rgba>>)`: The balls, up to 8 colors.
- `.color_back(impl Into<Rgba>)`: The background.
- `.count(f32)`: How many balls there are, from 1 to 20.
- `.size(f32)`: How large the balls are, from 0 to 1.

**`variants::GodRays`** Rays of light from one point.

- `variants::GodRays::new()`: A finished look, with the default of every setting. Give it to `ShaderBackground::new`.
- `.colors(impl IntoIterator<Item = impl Into<Rgba>>)`: The rays, up to 5 colors.
- `.color_back(impl Into<Rgba>)`: The background.
- `.color_bloom(impl Into<Rgba>)`: Laid over the rays, as strong as `bloom`.
- `.density(f32)`: How many rays there are, from 0 to 1.
- `.spotty(f32)`: 0 for long rays, 1 for short ones.
- `.mid_intensity(f32)`: How bright the middle is, from 0 to 1.
- `.mid_size(f32)`: How large the light in the middle is, from 0 to 1.
- `.intensity(f32)`: How strong the rays are, from 0 to 1.
- `.bloom(f32)`: 0 lays the rays over each other, 1 adds up their light.

**`variants::Spiral`** A spiral of one line.

- `variants::Spiral::new()`: A finished look, with the default of every setting. Give it to `ShaderBackground::new`.
- `.color_back(impl Into<Rgba>)`: The background.
- `.color_front(impl Into<Rgba>)`: The line.
- `.density(f32)`: How the turns get closer further out, from 0 to 1, where they don't.
- `.distortion(f32)`: How much the turns are pushed out of shape, from 0 to 1.
- `.stroke_width(f32)`: How much of the picture is line, from 0 to 1.
- `.stroke_taper(f32)`: How much thinner the line gets further out, from 0 to 1.
- `.stroke_cap(f32)`: How much thicker the line is in the middle, from 0 to 1.
- `.noise(f32)`: How much noise bends the line, from 0 to 1.
- `.noise_frequency(f32)`: How fine the noise is, from 0 to 1.
- `.softness(f32)`: 0 for a sharp line, 1 for a blurred one.

**`variants::Dithering`** Moving shapes in two colors and visible pixels.

- `variants::Dithering::new()`: A finished look, with the default of every setting. Give it to `ShaderBackground::new`.
- `.color_back(impl Into<Rgba>)`: The background.
- `.color_front(impl Into<Rgba>)`: The shape.
- `.size(f32)`: The size of the visible pixels.
- `.shape(DitheringShape)`: What moves in the front color.
- `.pattern(DitheringPattern)`: How the pixels of the two colors mix.

**`variants::PulsingBorder`** Lights that run along a border.

- `variants::PulsingBorder::new()`: A finished look, with the default of every setting. Give it to `ShaderBackground::new`.
- `.colors(impl IntoIterator<Item = impl Into<Rgba>>)`: The lights, up to 5 colors.
- `.color_back(impl Into<Rgba>)`: The background.
- `.roundness(f32)`: How round the corners are, from 0 to 1.
- `.thickness(f32)`: How thick the border is, from 0 to 1.
- `.margin_left(f32)`: The space left of the border, from 0 to 1.
- `.margin_right(f32)`: The space right of the border, from 0 to 1.
- `.margin_top(f32)`: The space above the border, from 0 to 1.
- `.margin_bottom(f32)`: The space below the border, from 0 to 1.
- `.softness(f32)`: 0 for a sharp border, 1 for a blurred one.
- `.intensity(f32)`: How strong the lights are, from 0 to 1.
- `.bloom(f32)`: 0 lays the lights over each other, 1 adds them up.
- `.spots(f32)`: How many lights each color has. More than 4 look like 4.
- `.spot_size(f32)`: How long the lights are, from 0 to 1.
- `.pulse(f32)`: How much it beats like a heart, from 0 to 1.
- `.smoke(f32)`: Smoke around the border, from 0 to 1.
- `.smoke_size(f32)`: How large the smoke is, from 0 to 1.
- `.square(bool)`: Keeps the border square instead of following the element's shape.
- `.margin(f32)`: The space on all sides of the border, from 0 to 1.

**`variants::ColorPanels`** Translucent panels that turn around an axis.

- `variants::ColorPanels::new()`: A finished look, with the default of every setting. Give it to `ShaderBackground::new`.
- `.colors(impl IntoIterator<Item = impl Into<Rgba>>)`: The panels, up to 7 colors.
- `.color_back(impl Into<Rgba>)`: The background.
- `.angle1(f32)`: Slants one side of the panels, from -1 to 1.
- `.angle2(f32)`: Slants the other side of the panels, from -1 to 1.
- `.length(f32)`: How long the panels are, from 0 to 3.
- `.blur(f32)`: Blurs the sides of the panels, from 0 to 0.5.
- `.fade_in(f32)`: How transparent the panels are at the axis, from 0 to 1.
- `.fade_out(f32)`: How transparent the panels are at the viewer, from 0 to 1.
- `.density(f32)`: How close the panels are, from 0.25 to 7.
- `.gradient(f32)`: How much a panel takes on the next one's color, from 0 to 1.
- `.edges(bool)`: Highlights the edges of the panels.

**`variants::StaticMeshGradient`** Spots of color blended into each other, standing still.

- `variants::StaticMeshGradient::new()`: A finished look, with the default of every setting. Give it to `ShaderBackground::new`.
- `.colors(impl IntoIterator<Item = impl Into<Rgba>>)`: The spots, up to 10.
- `.positions(f32)`: Where the spots are: a seed from 0 to 100.
- `.wave_x(f32)`: How much waves bend it sideways, from 0 to 1.
- `.wave_x_shift(f32)`: Where those waves start, from 0 to 1.
- `.wave_y(f32)`: How much waves bend it up and down, from 0 to 1.
- `.wave_y_shift(f32)`: Where those waves start, from 0 to 1.
- `.mixing(f32)`: 0 for hard edges between the colors, 1 for a gradual blend.
- `.grain_mixer(f32)`: Grain between the colors, from 0 to 1.
- `.grain_overlay(f32)`: Black and white grain on top, from 0 to 1.

**`variants::SimplexNoise`** Smooth curves of flat color.

- `variants::SimplexNoise::new()`: A finished look, with the default of every setting. Give it to `ShaderBackground::new`.
- `.colors(impl IntoIterator<Item = impl Into<Rgba>>)`: The colors in the order the curves take them, up to 10.
- `.steps_per_color(f32)`: How many shades each color gives, from 1 to 10.
- `.softness(f32)`: 0 for hard edges between the colors, 1 for a smooth gradient.

**`variants::PerlinNoise`** Perlin noise in two colors.

- `variants::PerlinNoise::new()`: A finished look, with the default of every setting. Give it to `ShaderBackground::new`.
- `.color_front(impl Into<Rgba>)`: The shapes.
- `.color_back(impl Into<Rgba>)`: The background.
- `.proportion(f32)`: How much of it is the front color, from 0 to 1.
- `.softness(f32)`: 0 for hard edges between the colors, 1 for a smooth gradient.
- `.octave_count(f32)`: How detailed it is, from 1 to 8.
- `.persistence(f32)`: How strong the details are, from 0.3 to 1.
- `.lacunarity(f32)`: How fine the details are, from 1.5 to 10.

**`ShaderFit`** How a shader's box fits the element. Without a world size the two are the same, except that
the variants with one shape in the middle draw it in a square.

- `None`: The box keeps its `world_size`, however large the element is.
- `Contain`: The box is as large as it can be without reaching past the element.
- `Cover`: The box is just large enough to leave none of the element out.

**`variants::GrainShape`** What a `GrainGradient` colors. `Wave`, `Dots` and `Truchet`, which is made of curved
tiles, go on without an end. The others are one shape in the middle.

- `Wave`, `Dots`, `Truchet`, `Corners`, `Ripple`, `Blob`, `Sphere`

**`variants::DotShape`** The shape of the dots of a `DotGrid`.

- `Circle`, `Diamond`, `Square`, `Triangle`

**`variants::WarpShape`** What a `Warp` bends: a checkerboard, stripes, or one edge between the colors.

- `Checks`, `Stripes`, `Edge`

**`variants::DitheringShape`** What `Dithering` draws. `Simplex`, which is noise, `Warp` and `Dots` go on without an end.
The others are one shape in the middle.

- `Simplex`, `Warp`, `Dots`, `Wave`, `Ripple`, `Swirl`, `Sphere`

**`variants::DitheringPattern`** How `Dithering` turns shades into pixels: at random, or by a Bayer matrix of 2, 4 or 8
pixels each way.

- `Random`, `Two`, `Four`, `Eight`

</details>

## Shared Layout Background

A highlight that glides between the items under the pointer.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/shared-layout-bg.still.webp" width="640" alt="Shared Layout Background, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/shared-layout-bg.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/shared-layout-bg.webp) · `beui::shared_layout_bg` · feature `shared-layout-bg` · difference 0.02, at worst 0.03

```rust
use beui::{prelude::*, shared_layout_bg::SharedLayoutBg};
SharedLayoutBg::new("mail")
    .child(div().py_3().child(text("Inbox")))
    .child(div().py_3().child(text("Drafts")));
```

> Shared Layout Background's highlight goes back to the focused row when the pointer leaves. beUI leaves it on the last hovered row, though its comment says it keeps the keyboard position visible.

<details><summary>All options</summary>

**`SharedLayoutBg`** A list with one highlight that fades in behind the row under the pointer or the keyboard focus,
and glides along as either moves.

Each child is a row. The highlight is painted under the rows, so give them no background.

Takes GPUI's style methods and children.

- `SharedLayoutBg::new(id: impl Into<ElementId>)`: `id` is unique among its siblings. It stacks its children and fills the width of its parent.
- `.inset(impl Into<Pixels>)`: How far the highlight reaches past each side of a row, in pixels. 20 by default.
- `.pill_height(impl Into<Pixels>)`: Highlights only this much of a row from its top, for rows that contain nested rows. The whole row by default.
- `.pill_style(impl FnOnce(StyleRefinement) -> StyleRefinement)`: Restyles the highlight, which is `muted` at 80% with 16px corners.
- `.role(Role)`: What the list is to assistive technology, such as a list or a tree.
- `.aria_label(impl Into<SharedString>)`: Names the list for assistive technology. Does nothing without a `role`.

</details>

## Sortable List

A list that is reordered by dragging or by keyboard.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/sortable-stack.still.webp" width="640" alt="Sortable List, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/sortable-stack.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/sortable-stack.webp) · `beui::sortable_stack` · feature `sortable-stack` · difference 0.18, at worst 0.33

```rust
use beui::{prelude::*, sortable_stack::SortableList};
#[derive(Clone)]
struct Task {
    id: &'static str,
    title: &'static str,
}
fn render(tasks: Vec<Task>) -> impl IntoElement {
    SortableList::new("tasks", |task: &Task| task.id, |task| task.title)
        .default_items(tasks)
        .aria_label("Priorities")
        .render_item(|task, _, _, _| text(task.title))
        .on_items_change(|tasks, _, _| println!("{} is first", tasks[0].title))
}
```

> Sortable List keeps a dragged row under the pointer with reduced motion. In beUI it jumps about 50px away when it passes another.

<details><summary>All options</summary>

**`SortableListGroup`** The rows of a sortable list, in their order. Style it to change the gap between them.

Takes GPUI's style methods.

- `.item(SortableListItem)`: Adds one row after the ones that are there. Keep the order of the list's items.
- `.items(impl IntoIterator<Item = SortableListItem>)`: Adds rows, in the order of the list's items.

**`SortableListHandle`** The button that a row is dragged by, and moved with Up, Down, Home and End. Shows a grip unless
it is given children.

Takes GPUI's style methods and children.

- `.disabled(bool)`: Dims this handle, so that its row can't be moved by it. The other rows still can, and make this one change places.

**`SortableListUndo`** The button that takes the last move back. Says so unless it is given children.

Takes GPUI's style methods and children.

- `.disabled(bool)`: Dims the button and takes no presses. It does so by itself while there is no move to take back.

**`SortableList`** A list whose rows are dragged into another order by a handle.

The other rows make room as one passes them. A focused handle also moves its row with Up, Down,
Home and End, and a button takes the last move back. Style the list to change its root.

Put the parts together yourself for anything else around or in the rows:

```rust
use beui::{prelude::*, sortable_stack::SortableList};
fn render(list: SortableList<SharedString>) -> impl IntoElement {
    list.content(|list, _, _| {
        let rows = list.items().iter().map(|name| {
            list.item(name.clone())
                .child(div().flex_1().child(text(name.clone())))
                .child(list.handle(name.clone()))
        });
        div()
            .child(list.group().items(rows))
            .child(list.undo_button())
    })
}
```

Takes GPUI's style methods.

- `SortableList::new(id: impl Into<ElementId>, item_id: impl Fn(&T) -> I, item_label: impl Fn(&T) -> L) where I: Into<SharedString>, L: Into<SharedString>`: `item_id` tells the items apart, so each needs another one. `item_label` names an item for assistive technology.
- `.items(impl IntoIterator<Item = T>)`: The items in their current order. The list then only asks for another one, with `on_items_change`.
- `.default_items(impl IntoIterator<Item = T>)`: The items that a list which keeps its own order starts with.
- `.on_items_change(impl Fn(&[T], &mut Window, &mut App))`: Called with the items in their new order: during a drag each time a row passes another, and after a move with the keyboard or an undo.
- `.render_item(impl Fn(&T, usize, &mut Window, &mut App) -> E) where E: IntoElement`: Fills a row, after its handle, from an item and its place. The item's label by default.
- `.content(impl Fn(&SortableItems<T>, &mut Window, &mut App) -> E) where E: IntoElement`: Builds everything in the list from its parts, in place of rows and an undo button.
- `.aria_label(impl Into<SharedString>)`: Names the list for assistive technology.
- `.labels(SortableListLabels)`: The list's texts in another language. English by default.
- `.disabled(bool)`: Turns off dragging, moving with the keyboard and undo.
- `.show_undo(bool)`: Whether an undo button follows the rows, as it does by default.
- `.scroll_handle(&ScrollHandle)`: What the list scrolls in, which then scrolls while a row is held near its top or bottom.
- `.item_style(impl FnOnce(StyleRefinement) -> StyleRefinement)`: Styles every row.

**`SortableListItem`** A row of a sortable list, which lays its children out in a line. Without a handle in it, it
can't be moved by hand.

Takes GPUI's style methods and children.

**`SortableItems`** The items of a `SortableList`, the parts to show them with, and what its controls do.

- `.items() -> &[T]`: The items in their current order, also in the middle of a drag.
- `.is_disabled() -> bool`: Whether the list is `disabled`, for controls of your own.
- `.can_undo(&App) -> bool`: Whether there is a move to take back.
- `.move_item(id: &SharedString, to: SortableMove, window: &mut Window, cx: &mut App)`: Moves an item as its handle does with the keyboard.
- `.undo(window: &mut Window, cx: &mut App)`: Takes the last move back.
- `.group() -> SortableListGroup`: Lays out the rows. Keep a header or buttons outside.
- `.item(impl Into<SharedString>) -> SortableListItem`: The row of the item with this id, for the `group`.
- `.handle(impl Into<SharedString>) -> SortableListHandle`: What the row of this item is dragged by. It goes into that row.
- `.undo_button() -> SortableListUndo`: A button that takes the last move back, dimmed while there is none.

**`SortableMove`** Where `SortableItems::move_item` takes an item.

- `Up`: One place towards the start. The first item stays.
- `Down`: One place towards the end. The last item stays.
- `First`: To the start of the list.
- `Last`: To the end of the list.

**`SortableListLabels`** What a `SortableList` says, for translation. `{item}`, `{position}` and `{total}` stand for
the name of an item, its new place and how many there are.

- `label: SharedString`: Names the list for screen readers, "Sortable items" by default, unless it has an `aria_label`.
- `instructions: SharedString`: What screen readers say after the name of a handle: how to move its row.
- `moved: SharedString`: Announced after a move, "{item} moved to position {position} of {total}." by default.
- `restored: SharedString`: Announced after an undo, "Previous order restored." by default.
- `reorder: SharedString`: Names a handle, "Reorder {item}" by default.
- `undo: SharedString`: The text and the name of the undo button, "Undo reorder" by default.

</details>

## Split-Flap

Letters that flip as on an old departure board.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/split-flap.still.webp" width="640" alt="Split-Flap, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/split-flap.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/split-flap.webp) · `beui::split_flap` · feature `split-flap` · difference 0.85, at worst 1.59

```rust
use beui::{prelude::*, split_flap::SplitFlap};
SplitFlap::new("destination", "Lisbon")
    .length(8)
    .initial_value("")
    .type_lg();
```

> Split Flap shows the old letter and its shadow while the top flap falls. In beUI the landing flap already lies over the bottom half, against its own comment.

<details><summary>All options</summary>

**`SplitFlap`** A row of tiles whose flaps turn forward through the alphabet until they show the text, one
tile after another. The tiles scale with the text size.

The lower half keeps the old letter until the new flap comes down on it. In beUI it shows the
new one for a moment while the upper half falls.

Takes GPUI's style methods.

- `SplitFlap::new(id: impl Into<ElementId>, value: impl Into<SharedString>)`: `value` is shown in upper case.
- `.length(usize)`: Number of tiles. Shorter text is padded and longer text is cut. The length of the text by default.
- `.align(SplitFlapAlign)`: Where a text that is shorter than the `length` sits, on the left by default.
- `.initial_value(impl Into<SharedString>)`: What the tiles show at first, before they flip to the value. The value itself by default, so nothing flips as it appears.
- `.characters(impl Into<SharedString>)`: The order of the flaps. A tile only turns forward through it. `SPLIT_FLAP_CHARACTERS` by default; other characters appear in a single flip.
- `.max_flips(usize)`: Most flaps a tile turns per change; it skips the rest. 10 by default.
- `.flip_duration(Duration)`: How long one flap takes to fall: 80ms by default.
- `.stagger(Duration)`: Time between the starts of neighbouring tiles. 30ms by default.
- `.delay(Duration)`: Time before the first tile starts, to cascade several rows.
- `.sound(bool)`: Plays a soft click as flaps land.
- `.on_settled(impl Fn(&mut Window, &mut App))`: Called each time every tile has settled on a new value.
- `.tile_style(impl FnOnce(StyleRefinement) -> StyleRefinement)`: Changes every tile's size, background, text color or corners.

**`SplitFlapAlign`** Where the text of a `SplitFlap` sits when it is shorter than the board.

- `Left` (default): The empty tiles are on the right.
- `Center`: Empty tiles are on both sides. If their number is odd, the right has one more.
- `Right`: The empty tiles are on the left.
- `SPLIT_FLAP_CHARACTERS: &str`: The order of the flaps on every tile, like the drum of a real board.

</details>

## Switch

On or off, with effect at once.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/switch.still.webp" width="640" alt="Switch, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/switch.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/switch.webp) · `beui::switch` · feature `switch` · difference 0.11, at worst 0.12

```rust
use beui::{prelude::*, switch::Switch};
Switch::new("notifications")
    .label("Enable notifications")
    .default_checked(true)
    .on_change(|on, _, _| println!("notifications: {on}"));
```

<details><summary>All options</summary>

**`Switch`** A switch with a weighty thumb. Clicking its label toggles it too.

It keeps its own state, starting from `default_checked`. Pass
`checked` to keep the state yourself.

Takes GPUI's style methods.

- `Switch::new(id: impl Into<ElementId>)`: A switch that is off and has no label. `id` is unique among its siblings, as its state is kept under it.
- `.checked(bool)`: Whether it is on, for controlled use: it then only changes when you pass another value.
- `.default_checked(bool)`: Whether it starts on when it keeps its own state.
- `.on_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when it is toggled, controlled or not.
- `.disabled(bool)`: Dims the switch and stops it from toggling. Its thumb shakes when pressed.
- `.sound(bool)`: Plays a rising blip on, and a falling one off.
- `.label(impl Into<SharedString>)`: Text beside the switch, which also names it for assistive technology.
- `.aria_label(impl Into<SharedString>)`: Names a switch that has no visible label.
- `.track_focus(&FocusHandle)`: Uses your focus handle, to focus the switch from code.

</details>

## Table

Rows and columns with sorting, selection and editing, for tens of thousands of rows.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/table.still.webp" width="640" alt="Table, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/table.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/table.webp) · `beui::table` · feature `table` · difference 0.80, at worst 0.86

```rust
use beui::{
    prelude::*,
    table::{Table, TableColumn, TableSort},
};
struct Person {
    id: u64,
    name: SharedString,
    mrr: u32,
}

fn people(rows: std::rc::Rc<[Person]>) -> Table<Person> {
    Table::new("people", rows)
        .column(
            TableColumn::new("name", "Name")
                .text(|p: &Person| p.name.clone())
                .sortable(true),
        )
        .column(
            TableColumn::new("mrr", "MRR")
                .width(px(110.))
                .text(|p: &Person| format!("${}", p.mrr))
                .sort_by(|p| p.mrr)
                .sortable(true),
        )
        .row_id(|person, _| person.id.to_string())
        .default_sort(TableSort::descending("mrr"))
        .selectable(true)
        .on_selection_change(|ids, _, _| println!("{} selected", ids.len()))
        .rounded(px(16.))
}
```

> Table columns can be made narrower than their content. beUI asks for a fixed layout but its table has no width, so minColumnWidth and truncate do nothing and a narrow window squeezes the columns, where ours keep their width and scroll sideways.

<details><summary>All options</summary>

**`Table`** A table of your own data with a header that stays in place. Its rows can be sorted and
selected and its columns resized and reordered, each only if you turn it on.

It only draws the rows in view, so it scrolls through tens of thousands as smoothly as through
ten. All rows are `row_height` high for that.

Keep the rows in an `Rc<[T]>` and pass a clone, which costs nothing. The table goes through all
of them again when it gets another one, so don't make one from a `Vec` on every render. To
change some, use `Rc::make_mut(&mut rows)`.

It keeps its sorting, selection, column widths and column order itself, starting from
`default_*`. Pass the value without `default_` to keep it yourself: it then only changes when
you pass another.

Takes GPUI's style methods.

- `Table::new(id: impl Into<ElementId>, rows: impl Into<Rc<[T]>>)`: A table of `rows`, which shows nothing of them until it has columns. `id` is unique among its siblings, as the sorting, the selection and the widths are kept under it.
- `.column(TableColumn<T>)`: Adds a column behind the ones before it.
- `.columns(impl IntoIterator<Item = TableColumn<T>>)`: Adds columns to the right of the ones before them.
- `.row_id(impl Fn(&T, usize) -> S) where S: Into<SharedString>`: A stable, unique id for each row, by default its index. Without one, a selection stays with the index when the data changes.
- `.selectable(bool)`: Starts each row with a checkbox, and the header with one for all rows.
- `.selection(impl Into<Rc<[SharedString]>>)`: The ids of the selected rows, for controlled use.
- `.default_selection(impl Into<Rc<[SharedString]>>)`: The ids of the rows that are selected at first.
- `.on_selection_change(impl Fn(&Rc<[SharedString]>, &mut Window, &mut App))`: Called with the ids of all selected rows when the user selects or deselects some.
- `.sort(Option<TableSort>)`: The column to sort by, or `None` for the order of the data, for controlled use.
- `.default_sort(TableSort)`: What the table is sorted by at first, instead of the order of the data. Ignored with `sort`.
- `.on_sort_change(impl Fn(Option<&TableSort>, &mut Window, &mut App))`: Called when a click on a header moves on from ascending to descending to unsorted.
- `.resizable(bool)`: Lets the user drag the right edge of a header to resize its column. From then on every column keeps its width in pixels.
- `.min_column_width(impl Into<Pixels>)`: The least width the user can give a column, 64px by default.
- `.column_widths(impl Into<Rc<[(SharedString, Pixels)]>>)`: Widths by column key, which win over `TableColumn::width`, for controlled use.
- `.default_column_widths(impl Into<Rc<[(SharedString, Pixels)]>>)`: Widths by column key to start from, such as ones you saved.
- `.on_column_resize(impl Fn(&SharedString, Pixels, &mut Window, &mut App))`: Called with the key of a column and its new width when the user has resized it.
- `.on_column_widths_change(impl Fn(&Rc<[(SharedString, Pixels)]>, &mut Window, &mut App))`: Called with the widths of all columns when the user has resized one. This is what `column_widths` takes.
- `.reorderable(bool)`: Gives each header a grip to drag its column to another place.
- `.column_order(impl Into<Rc<[SharedString]>>)`: The keys of the columns in the order to show them, for controlled use.
- `.default_column_order(impl Into<Rc<[SharedString]>>)`: The keys of the columns in the order to start with.
- `.on_column_order_change(impl Fn(&Rc<[SharedString]>, &mut Window, &mut App))`: Called with the keys of all columns in their new order when the user has moved one.
- `.on_cell_edit(impl Fn(&SharedString, &SharedString, &str, &mut Window, &mut App))`: Called with a row's id, a column's key and the new text as the user types in an `editable` cell. The cell shows what the data says next.
- `.on_column_rename(impl Fn(&SharedString, &str, &mut Window, &mut App))`: Turns the titles of columns that can't be sorted into fields, and is called with a column's key and its new title as the user types in one.
- `.on_insert_row(impl Fn(usize, InsertPosition, &mut Window, &mut App))`: Offers to insert rows in a menu at the left edge of the row under the pointer. Called with the index of that row as shown.
- `.on_delete_row(impl Fn(&SharedString, usize, &mut Window, &mut App))`: Offers to delete the row in its menu. Called with its id and its index as shown.
- `.on_insert_column(impl Fn(usize, InsertPosition, &mut Window, &mut App))`: Offers to insert columns in a menu above the column under the pointer. Called with the index of that column as shown.
- `.on_delete_column(impl Fn(&SharedString, usize, &mut Window, &mut App))`: Offers to delete the column in its menu. Called with its key and its index as shown.
- `.row_height(impl Into<Pixels>)`: The height of every row and the header, 48px by default.
- `.height(impl Into<Length>)`: The height of the part that scrolls, with the header, 440px by default. Use this and not GPUI's `h`, which only sets the box around it, so that the rows run over its edge. For a table that fills its parent use `.height(relative(1.)).h_full()`.
- `.overscan(usize)`: How many rows above and below the ones in view count for the width of a column that has none of its own. 10 by default.
- `.on_end_reached(impl Fn(&mut Window, &mut App))`: Called once when the user scrolls near the end, and not again until there are other rows or `loading` is over. For loading the next page. The first one has to be longer than the table is high, or there is nothing to scroll.
- `.loading(bool)`: Shows pulsing rows under the data, or a table full of them if there is none.
- `.skeleton_rows(usize)`: How many pulsing rows to show under the data, 3 by default.
- `.empty_state(impl IntoElement)`: Shown in place of the rows when there are none.
- `.labels(TableLabels)`: Replaces the texts that the table brings along.
- `.aria_label(impl Into<SharedString>)`: Names the table for assistive technology.

**`TableColumn`** One column of a `Table`: what its header says, how wide it is, and what it
shows of each row.

```rust
use beui::{prelude::*, table::TableColumn};
struct Person {
    name: SharedString,
    mrr: u32,
}
let name = TableColumn::new("name", "Name")
    .text(|person: &Person| person.name.clone())
    .sortable(true);
let mrr = TableColumn::new("mrr", "MRR")
    .width(px(110.))
    .cell(|person: &Person, _, _| text(format!("${}", person.mrr)).tabular())
    .sort_by(|person| person.mrr)
    .sortable(true);
```

- `TableColumn::new(key: impl Into<SharedString>, title: impl Into<SharedString>)`: `key` names the column in callbacks and must be unique in the table.
- `.text(impl Fn(&T) -> S) where S: Into<SharedString>`: What the column says about a row. It is cut with an ellipsis when it doesn't fit, sorts the column unless `sort_by` does, and is what an editable cell edits.
- `.cell(impl Fn(&T, &mut Window, &mut App) -> E) where E: IntoElement`: Draws the cells, instead of `text`, which still names them for a screen reader. Without it, only the texts in them that have an `id` are read.
- `.header(impl Fn(&mut Window, &mut App) -> E) where E: IntoElement`: Draws the header, instead of the title. Ignored where `Table::on_column_rename` turns the title into a field.
- `.sortable(bool)`: Lets a click on the header sort by this column, from what `sort_by` or else `text` returns. Without either the rows stay where they are.
- `.sort_by(impl Fn(&T) -> V) where V: Into<SortValue>`: The value to sort by. Numbers sort by size, and before text. Text sorts as a reader expects, so that É is next to E.
- `.width(impl Into<DefiniteLength>)`: A width such as `px(160.)` or `relative(0.2)` of the table. Without one the column is as wide as what it shows, and takes a share of the space that is left.
- `.align(TextAlign)`: Where the title and the cells are, left by default. An `editable` cell can't go right, and a title that can be renamed stays left.
- `.editable(bool)`: Shows the text in a field for `Table::on_cell_edit`. Ignored when the column has a `cell`.

**`TableSort`** The column a table is sorted by.

- `key: SharedString`: The key of the column, as given to `TableColumn::new`. With one the table doesn't have, nothing is sorted.
- `direction: SortDirection`: Whether the smallest or the largest comes first. Equal rows stay in the order of the data.
- `TableSort::ascending(key: impl Into<SharedString>)`: Sorts by the column with this key, smallest first.
- `TableSort::descending(key: impl Into<SharedString>)`: Sorts by the column with this key, largest first.

**`SortValue`** What a column sorts by.

Made from `f32`, `f64`, `i8`, `i16`, `i32`, `i64`, `isize`, `u8`, `u16`, `u32`, `u64`, `usize`, `&str`, `String`, `SharedString` with `.into()`.

- `Number(f64)`: Sorts by size, and before any text. Rust's number types turn into it with `into()`.
- `Text(SharedString)`: Sorts as a reader expects, whatever the case and accents. Strings turn into it with `into()`.

**`SortDirection`** Which end of a sorted column comes first.

- `Ascending`: Smallest first.
- `Descending`: Largest first.

**`InsertPosition`** On which side of a row or column to insert another.

- `Before`: Above the row, or to the left of the column.
- `After`: Below the row, or to the right of the column.

**`TableLabels`** Everything a table says by itself. `{row}` and `{column}` stand for the row's number and the
column's key.

```rust
use beui::table::TableLabels;
TableLabels {
    empty: "No invoices yet".into(),
    ..Default::default()
};
```

- `empty: SharedString`: Shown in place of the rows when there are none, "No data" by default. `Table::empty_state` replaces it.
- `select_all: SharedString`: Name of the checkbox in the header for screen readers, "Select all rows" by default.
- `select_row: SharedString`: Name of a row's checkbox for screen readers, "Select row {row}" by default.
- `cell_label: SharedString`: Name of the field in an editable cell for screen readers, "{column} for row {row}" by default.
- `cell_placeholder: SharedString`: Shown in an editable cell without text, "Empty" by default.
- `column_options: SharedString`: Name of the handle that opens a column's menu, for screen readers, "{column} column options" by default.
- `reorder_column: SharedString`: Name of the grip that moves a column, for screen readers, "Reorder {column} column" by default.
- `rename_column: SharedString`: Name of the field with a column's title, for screen readers, "Rename {column} column" by default.
- `resize_column: SharedString`: Name of the edge that resizes a column, for screen readers, "Resize {column} column" by default.
- `row_options: SharedString`: Name of the handle that opens a row's menu, for screen readers, "Row {row} options" by default.
- `insert_before: SharedString`: In the menus of rows and columns, for above or to the left, "Insert before" by default.
- `insert_after: SharedString`: In the menus of rows and columns, for below or to the right, "Insert after" by default.
- `delete_column: SharedString`: In the menu of a column, "Delete column" by default.
- `delete_row: SharedString`: In the menu of a row, "Delete row" by default.

</details>

## Tabs

Tabs with an optional panel below them, as pills, segments or underlined.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/tabs.still.webp" width="640" alt="Tabs, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/tabs.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/tabs.webp) · `beui::tabs` · feature `tabs` · difference 0.06, at worst 0.12

```rust
use beui::{
    prelude::*,
    tabs::{Tab, Tabs},
};
Tabs::new("tabs")
    .default_value("overview")
    .tab(Tab::new("overview", "Overview"))
    .tab(Tab::new("activity", "Activity"))
    .content("overview", text("High-level summary."))
    .content("activity", text("Recent events."));
```

> Tabs' pill stays in a row that moves. Motion animates it in page coordinates, so it leaves the row and glides back, which the comment on layoutRoot wants to prevent.

<details><summary>All options</summary>

**`Tabs`** A row of tabs, and optionally the panel of the selected one below it.

Arrow keys, Home and End move the selection. A row that is too wide scrolls, with arrows and
faded ends.

Takes GPUI's style methods.

- `Tabs::new(id: impl Into<ElementId>)`: A row without tabs. `id` is unique among its siblings, as the selection is kept under it.
- `.value(impl Into<SharedString>)`: The value of the selected tab, for keeping it yourself. Pair it with `on_change`.
- `.default_value(impl Into<SharedString>)`: The value of the tab that is selected at first. Without it none is, and no panel shows.
- `.on_change(impl Fn(&SharedString, &mut Window, &mut App))`: Called with a tab's value when it is picked, also when it already was.
- `.variant(TabsVariant)`: How the selected tab is marked, `TabsVariant::Pill` by default.
- `.icons(TabsIcons)`: Which tabs show their `icon`, `TabsIcons::Always` by default.
- `.sound(bool)`: Plays a soft tick when another tab is picked.
- `.aria_label(impl Into<SharedString>)`: Names the row of tabs for assistive technology.
- `.labels(TabsLabels)`: Replaces the names of the scroll arrows, which only screen readers hear.
- `.indicator_height(impl Into<Pixels>)`: Thickness of the line in pixels, 1 by default. Only `TabsVariant::Underline` has one.
- `.tab(Tab)`: Adds a tab to the right of the ones before it.
- `.tabs(impl IntoIterator<Item = Tab>)`: Adds tabs to the right of the ones before them.
- `.content(value: impl Into<SharedString>, content: impl IntoElement)`: The panel shown below the row while the tab with this value is selected.
- `.contents(impl IntoIterator<Item = (impl Into<SharedString>, impl IntoElement)>)`: Panels by the value of their tab.
- `.list_style(impl FnOnce(StyleRefinement) -> StyleRefinement)`: Restyles the row of tabs, such as its background or gap.

**`Tab`** One tab of `Tabs`. Its style is that of the button.

Takes GPUI's style methods.

- `Tab::new(value: impl Into<SharedString>, label: impl Into<SharedString>)`: `value` tells the tab from the others in `Tabs::on_change` and `Tabs::content`, and is unique in the row. `label` is its text.
- `.icon(impl Fn() -> E) where E: IntoElement`: An icon before the label. It is drawn more than once, so this takes a function.
- `.disabled(bool)`: Can't be picked, and the arrow keys skip it. It looks no different by itself, so style it too.
- `.indicator_color(impl Into<Hsla>)`: The color of the pill or underline while this tab is selected.
- `.selected_color(impl Into<Hsla>)`: The color of the label where the pill or underline marks it.
- `.press_scale(f32)`: How large the label is while the tab is held down: Tailwind's `active:scale-*`. As large as ever by default. Tabs with an underline don't have it.

**`TabsVariant`** How the selected tab is marked.

- `Pill` (default): A filled shape behind the tab, in a rounded bar.
- `Underline`: A line below the tab, on a thin one along the whole row.
- `Segment`: Like a pill, in a tighter bar.

**`TabsIcons`** Which tabs show their icon.

- `Always` (default): Every tab shows its icon.
- `Selected`: The icon springs open on the selected tab and folds away on the others.

**`TabsLabels`** The words of `Tabs` that no one sees, for screen readers.

- `scroll_left: SharedString`: Name of the arrow at the left of a row that is too wide, "Scroll tabs left" by default.
- `scroll_right: SharedString`: Name of the arrow at the right of a row that is too wide, "Scroll tabs right" by default.

</details>

## Text Animation

Text that appears, shimmers, scrambles or cascades.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/text-animation.still.webp" width="640" alt="Text Animation, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/text-animation.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/text-animation.webp) · `beui::text_animation` · feature `text-animation` · difference 0.06, at worst 0.12

```rust
use beui::{prelude::*, text_animation::TextShimmer};
TextShimmer::new("status", "Loading projects…").type_sm();
```

<details><summary>All options</summary>

**`ChromaticTextReveal`** A sentence that stays while its last word changes, each one painted in by a band of colors that
passes over it. With reduced motion only the first word shows.

```rust
use beui::text_animation::ChromaticTextReveal;
ChromaticTextReveal::new("tagline", "Motion that feels", ["natural.", "alive."]);
```

Takes GPUI's style methods.

- `ChromaticTextReveal::new(id: impl Into<ElementId>, prefix: impl Into<SharedString>, words: impl IntoIterator<Item = W>) where W: Into<SharedString>`: `prefix` is the part that stays, and the `words` take turns behind it. Without words only the prefix shows. `id` is unique among its siblings.
- `.colors(impl IntoIterator<Item = C>) where C: Into<Hsla>`: The colors of the band that paints a word in, from left to right. Blue, cyan, pink, rose and amber by default, and when there are none.
- `.foreground_color(impl Into<Hsla>)`: The color a word keeps. The theme's foreground by default.
- `.duration(Duration)`: How long the band takes to pass over a word: 1.2 seconds by default.
- `.delay(Duration)`: How long a word waits for its band. Not at all by default.
- `.pause_duration(Duration)`: How long a finished word stays: 0.8 seconds by default.
- `.repeat(bool)`: Whether the first word follows the last. On by default.
- `.start_on_view(bool)`: Whether to wait until the text is visible. On by default.
- `.once(bool)`: Whether text that has been visible goes on when it no longer is. On by default.
- `.in_view_margin(impl Into<Pixels>)`: Counts the text as visible this many pixels before it scrolls in, or after it if negative.
- `.tracking(f32)`: Space between letters in em, 0 by default: CSS `letter-spacing`.

**`TextReveal`** Text that rises into focus word by word when it first appears. Give it a new id to replay it.
With reduced motion the words only fade.

```rust
use beui::{prelude::*, text_animation::TextReveal};
use std::time::Duration;
TextReveal::new("title", "Motion that feels considered.")
    .type_3xl()
    .semibold();
TextReveal::lines("lines", ["One line,", "then another."]).stagger(Duration::from_millis(50));
```

Takes GPUI's style methods and children.

- `TextReveal::new(id: impl Into<ElementId>, text: impl Into<SharedString>)`: `text` breaks into lines where it has to. `id` is unique among its siblings, and a new one plays the text again.
- `TextReveal::lines(id: impl Into<ElementId>, lines: impl IntoIterator<Item = L>) where L: Into<SharedString>`: Puts each string on a line of its own.
- `.role(Role)`: What it is to assistive technology, such as a heading. A label by default.
- `.split(TextRevealSplit)`: Whether words or letters come in one after the other, `TextRevealSplit::Word` by default.
- `.stagger(Duration)`: Time between two words or characters, 90ms by default.
- `.delay(Duration)`: Time before the first word or letter comes in. None by default.
- `.blur(impl Into<Pixels>)`: How blurred each word or letter starts, 12px by default.
- `.y_offset(impl Into<DefiniteLength>)`: How far below its place each word or letter starts, in pixels or as a fraction of the line's height. 40% by default.
- `.spring(Transition)`: How words or letters rise to their place, a slow and heavy spring by default. Their fade and blur keep their own time.
- `.while_in_view(bool)`: Waits until the text is visible, instead of playing as soon as it is drawn.
- `.once(bool)`: With `while_in_view`, whether it stays once it has played, as it does by default, or hides again out of view.
- `.tracking(f32)`: Space between letters in em, 0 by default: CSS `letter-spacing`.
- `.balance()`: CSS `text-wrap: balance`: lines of about the same width.

**`TextScramble`** Text that runs through random letters whenever it changes, and settles from left to right.
With reduced motion it changes at once.

```rust
use beui::{prelude::*, text_animation::TextScramble};
let running = true;
let status = if running {
    "Running the checks"
} else {
    "Preparing the update"
};
TextScramble::new("status", status).mono();
```

Takes GPUI's style methods.

- `TextScramble::new(id: impl Into<ElementId>, text: impl Into<SharedString>)`: The first `text` is there at once, and any other one after it comes out of the random letters. `id` is unique among its siblings and has to stay the same for that.
- `.duration(Duration)`: How long it takes to settle. By default 0.42 to 0.76 seconds, depending on the length.
- `.glyphs(impl Into<SharedString>)`: The characters it runs through. Without any the text changes at once.
- `.tracking(f32)`: Space between letters in em, 0 by default: CSS `letter-spacing`.
- `.tabular()`: Gives all digits the same width: Tailwind's `tabular-nums`.

**`TextShimmer`** Muted text with a highlight that keeps sweeping over it, for something that is loading.

Takes GPUI's style methods.

- `TextShimmer::new(id: impl Into<ElementId>, text: impl Into<SharedString>)`: `text` is what shows and what a screen reader reads. `id` is unique among its siblings, and the sweep starts over when it changes.
- `.duration(Duration)`: How long one sweep takes: 2.5 seconds by default.
- `.tracking(f32)`: Space between letters in em, 0 by default: CSS `letter-spacing`.

**`TextCascade`** Text whose letters drop away one by one as the new ones land whenever it changes, like an
`ActionSwapText` cascade.

```rust
use beui::text_animation::TextCascade;
let saved = true;
TextCascade::new("status", if saved { "Saved" } else { "Saving" });
```

Takes GPUI's style methods.

- `TextCascade::new(id: impl Into<ElementId>, text: impl Into<SharedString>)`: The first `text` is there at once, and any other one after it cascades in. `id` is unique among its siblings and has to stay the same for that.
- `.tracking(f32)`: Space between letters in em, 0 by default: CSS `letter-spacing`.

**`TextRevealSplit`** What a `TextReveal` brings in at a time.

- `Word` (default): Word by word.
- `Char`: Letter by letter. Lines still only break between words.

</details>

## Theme Toggle

Switches the app between light and dark, with a reveal over the window.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/theme-toggle.still.webp" width="640" alt="Theme Toggle, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/theme-toggle.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/theme-toggle.webp) · `beui::theme_toggle` · feature `theme-toggle` · difference 0.13, at worst 0.27

```rust
use beui::{
    prelude::*,
    theme_toggle::{ThemeToggle, ThemeVariant},
};
ThemeToggle::new("theme")
    .variant(ThemeVariant::Circle)
    .icon_size(20.)
    .p_2p5();
```

<details><summary>All options</summary>

**`ThemeToggle`** A button that switches the app's `Theme` between light and dark, showing a sun or a moon, and
reveals the new one over the whole window. With reduced motion the theme changes at once.
To remember the choice, observe the global `Theme`.

Takes GPUI's style methods.

- `ThemeToggle::new(id: impl Into<ElementId>)`: A button as large as its icon, without padding or a background. `id` is unique among its siblings.
- `.variant(ThemeVariant)`: The shape in which the new theme appears, `ThemeVariant::Rectangle` by default.
- `.start(RevealStart)`: Where the new theme appears first, `RevealStart::BottomUp` by default. `ThemeVariant::Blinds` ignores it.
- `.icon_size(impl Into<Pixels>)`: Width and height of the sun and the moon, 24px by default.
- `.themes(light: Theme, dark: Theme)`: The themes to switch between, beUI's own by default. The button goes by their `dark` field, which has to be `true` for the second one only.
- `.labels(ThemeToggleLabels)`: Its words, for translation.

**`ThemeReveal`** Changes the app's theme with a reveal over one window. Comes from `theme_reveal`.

- `.switch(theme: Theme, variant: ThemeVariant, start: RevealStart, window: &mut Window, cx: &mut App)`: Makes `theme` the app's, and reveals it over the window. Other windows change at once.
- `.layer(window: &mut Window, cx: &mut App) -> Option<impl IntoElement>`: What hides the new theme until it is revealed. It goes anywhere in the element, on every render.
- `theme_reveal(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> ThemeReveal`: Changes the theme with beUI's reveal, for controls other than `ThemeToggle`.

**`ThemeVariant`** How the new theme takes over the window.

- `Rectangle` (default): A growing rectangle.
- `Circle`: A growing circle.
- `CircleBlur`: A growing circle that comes into focus.
- `Blinds`: Slats that open across the window like a shutter.

**`RevealStart`** Where a reveal starts. Blinds start everywhere.

- `TopLeft`
- `TopRight`
- `BottomLeft`
- `BottomRight`
- `Center`
- `BottomUp` (default): The whole bottom edge, or its middle for a circle.

**`ThemeToggleLabels`** What a `ThemeToggle` is called for assistive technology.

- `to_light: SharedString`: Name of the button while the app is dark, "Switch to light mode" by default.
- `to_dark: SharedString`: Name of the button while the app is light, "Switch to dark mode" by default.

</details>

## Tilt Card

Tilts its content towards the pointer.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/tilt-card.still.webp" width="640" alt="Tilt Card, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/tilt-card.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/tilt-card.webp) · `beui::tilt_card` · feature `tilt-card` · difference 0.07, at worst 0.10

```rust
use beui::{prelude::*, tilt_card::TiltCard};
TiltCard::new("premium")
    .w(px(280.))
    .p_8()
    .child(text("Tilt me"));
```

<details><summary>All options</summary>

**`TiltCard`** A surface that leans towards the pointer in 3D, with a soft highlight under it. Its look comes
from the caller. It stays flat with reduced motion.

Takes GPUI's style methods and children.

- `TiltCard::new(id: impl Into<ElementId>)`: A card that is flat until the pointer is over it, with corners of 16px and no background. `id` is unique among its siblings.
- `.max(f32)`: The range from edge to edge in degrees, so each edge leans half of it. 12 by default.
- `.glare(bool)`: Whether to show the highlight, as it does by default.

</details>

## Timeline

Events by date, one in focus, moved by dragging.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/timeline.still.webp" width="640" alt="Timeline, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/timeline.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/timeline.webp) · `beui::timeline` · feature `timeline` · difference 0.20, at worst 0.23

```rust
use beui::{
    prelude::*,
    timeline::{Timeline, TimelineEvent},
};
use jiff::civil::date;

Timeline::new("history")
    .event(TimelineEvent::new(
        "beta",
        date(2025, 6, 12),
        "Private beta opens",
    ))
    .event(
        TimelineEvent::new("launch", date(2026, 1, 9), "Launch")
            .media(div().size_full().bg(rgb(0x3b82f6)))
            .meta(text("1,204 likes")),
    )
    .default_value("launch")
    .on_change(|id, _, _| println!("{id}"));
```

> Arc Picker and Timeline go on after being caught, and Wheel Picker and Timeline go back when the app refuses a value. beUI leaves them between two choices.

<details><summary>All options</summary>

**`Timeline`** Events along a track, with one in focus in the middle.

Drag or flick it, scroll sideways, click a card, or use the arrow keys, Home and End.

Takes GPUI's style methods.

- `Timeline::new(id: impl Into<ElementId>)`: A timeline without events. `id` is unique among its siblings, as the event in focus is kept under it.
- `.event(TimelineEvent)`: Adds an event to the right of the ones before it. They aren't sorted, so add the earliest first.
- `.events(impl IntoIterator<Item = TimelineEvent>)`: Adds events to the right of the ones before them. They aren't sorted, so give the earliest first.
- `.value(impl Into<SharedString>)`: The event in focus, for keeping it yourself. Pair it with `on_change`.
- `.default_value(impl Into<SharedString>)`: The event in focus at first, instead of the first one.
- `.on_change(impl Fn(&SharedString, &mut Window, &mut App))`: Called when another event comes into focus, also in the middle of a drag.
- `.item_width(impl Into<Pixels>)`: The width of the card in focus, 340 by default. It shrinks to fit a narrow timeline.
- `.height(impl Into<Pixels>)`: How high the timeline is, 600px by default. The years behind the cards grow with it.
- `.years(bool)`: Large years behind the cards. On by default.
- `.ruler(bool)`: Ticks between the cards. On by default.
- `.cables(bool)`: Lines from the top and bottom to the cards in the middle. On by default.
- `.format_date(impl Fn(Date) -> SharedString)`: Writes the date on a card, and for screen readers. "Mar 4 ’24" by default.
- `.format_year(impl Fn(Date) -> SharedString)`: Writes a year behind the cards. "’24" by default.
- `.aria_label(impl Into<SharedString>)`: Names the timeline for assistive technology. "Timeline" by default.
- `.hint(impl Into<SharedString>)`: Tells assistive technology how to use it, "Use the left and right arrow keys to move between events." by default.

**`TimelineEvent`** One card of a `Timeline`.

- `TimelineEvent::new(id: impl Into<SharedString>, date: impl Into<Date>, title: impl Into<SharedString>)`: `id` is the event's value and must be unique.
- `.media(impl IntoElement)`: The picture in the card. The card itself is the button, so this can't take input.
- `.meta(impl IntoElement)`: Adds to the line under the picture: a number, a tag, a count of reactions.

</details>

## Tooltip

A few words about what the pointer or the focus is on.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/tooltip.still.webp" width="640" alt="Tooltip, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/tooltip.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/tooltip.webp) · `beui::tooltip` · feature `tooltip` · difference 0.05, at worst 0.36

```rust
use beui::{prelude::*, tooltip::Tooltip};
let copy = div().child(lucide::COPY);
Tooltip::new("copy-tip").label("Copy").child(copy);
```

> A tooltip stays when its button is pressed by keyboard. In beUI, Enter on a button with whileTap counts as a tap and closes it, against its own comment.

<details><summary>All options</summary>

**`Tooltip`** Shows a label by an element while the pointer rests on it, or while it has focus from the
keyboard. The element keeps its own place in the layout and all its handlers.

It stays while the pointer moves onto it, and leaves on Escape or a press anywhere, which also
do what they do without it. Nothing links the two for a screen reader: say the same in the
trigger's `aria_description`, or in its `aria_label` if it has no text.

Takes GPUI's style methods.

- `Tooltip::new(id: impl Into<ElementId>)`: A tooltip that shows nothing until it has a `label` or `content`. `id` is unique among its siblings.
- `.child(impl IntoElement)`: The element it describes.
- `.label(impl Into<SharedString>)`: What it says. Nothing shows for an empty label; to hide one that is showing, prefer `disabled`, which lets it fade out.
- `.content(impl IntoElement)`: Any content in place of a `label`.
- `.side(Side)`: The side it prefers, `Side::Top` by default. It goes to the opposite one when only that has room.
- `.align(Align)`: How it lines up with the trigger, `Align::Center` by default.
- `.side_offset(impl Into<Pixels>)`: The gap to the trigger: 8px by default, and 12px from a followed cursor.
- `.arrow(bool)`: Draws an arrow that points at the trigger.
- `.anchor(Bounds<Pixels>)`: Shows it by this box, in window coordinates, instead of by a child. Nothing opens it then but `open`. For charts, whose marks aren't elements.
- `.anchor_point(x: f32, y: f32)`: Points at one point of the trigger, as fractions of its width and height.
- `.follow_cursor(bool)`: Stays by the pointer while it is over the trigger. Opened by other means it uses the trigger, or its `anchor_point`.
- `.delay(Duration)`: How long the pointer rests on the trigger before it shows: 120ms, or as the `TooltipProvider` says. Keyboard focus shows it at once.
- `.close_delay(Duration)`: How long it stays after the pointer has left: not at all, or as the `TooltipProvider` says.
- `.disabled(bool)`: Never shows, for example while the text it repeats is visible.
- `.open(bool)`: Makes it controlled: it shows exactly while this is `true`.
- `.default_open(bool)`: Whether it starts open when it isn't controlled.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called when it opens or closes, or asks to when controlled.

**`TooltipSurface`** The look of a tooltip, for one that is placed by other means, such as a chart's. `Tooltip`
does the placing itself.

```rust
use beui::{prelude::*, tooltip::TooltipSurface};
fn readout(open: bool, window: &mut Window, cx: &mut App) -> Option<TooltipSurface> {
    let (enter, exit) = (TooltipSurface::ENTER, TooltipSurface::EXIT);
    presence("readout", open, enter, exit, window, cx).map(|presence| {
        TooltipSurface::new()
            .progress(presence.progress)
            .child(text("42 visits"))
    })
}
```

Takes GPUI's style methods and children.

- `TooltipSurface::ENTER`: How a `Tooltip` appears, over 180ms, to give to `presence`.
- `TooltipSurface::EXIT`: How a `Tooltip` leaves, over 120ms, to give to `presence`.
- `TooltipSurface::new()`: An empty surface that has fully appeared. It stays where you put it.
- `.progress(f32)`: How far it has appeared, from 0 to 1: `presence`'s progress.
- `.side(Side)`: The side of its anchor it is on, which it grows out of. From its centre by default.

**`TooltipProvider`** Sets how long the tooltips inside its child wait. They work without one.

- `TooltipProvider::new(child: impl IntoElement)`: Wraps one element with all the tooltips in it. What isn't set here comes from a provider further out, or is the default.
- `.delay(Duration)`: How long the pointer rests on a trigger before its tooltip shows. 120ms by default.
- `.close_delay(Duration)`: How long a tooltip stays after the pointer has left. Not at all by default.
- `.skip_delay(Duration)`: For this long after one tooltip has closed, others show at once. 300ms by default.

</details>

## Wave Reveal

Changes from one screen to another behind a wave.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/wave-reveal.still.webp" width="640" alt="Wave Reveal, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/wave-reveal.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/wave-reveal.webp) · `beui::wave_reveal` · feature `wave-reveal` · difference 0.44, at worst 0.78

```rust
use beui::{prelude::*, wave_reveal::WaveReveal};
let upgraded = false;
WaveReveal::new("plan")
    .revealed(upgraded)
    .child(text("Upgrade to Pro"))
    .revealed_content(text("You're now on Pro"));
```

<details><summary>All options</summary>

**`WaveReveal`** Carries one screen into the next with a colorful wave. The card pulls toward what was pressed,
the wave leaves from there and bends the screens as it passes, and its color lingers on the
edges.

The first screen is its child and the second its `revealed_content`.
Both get the size of the larger one, and are clipped to its rounded corners. Inside another
element's `effect`, give it an opaque background, because the wave can't blur what is behind
that.

Takes GPUI's style methods and children.

- `WaveReveal::new(id: impl Into<ElementId>)`: Shows its child until `revealed` is set, and plays no wave as it appears. `id` is unique among its siblings, as the screen that shows is kept under it.
- `.revealed_content(impl IntoElement)`: The screen the wave carries in when `revealed` turns on.
- `.revealed(bool)`: Which screen shows. Every change plays the wave towards the other one.
- `.kind(WaveRevealType)`: The shape of the wave's front, `WaveRevealType::Vertical` by default.
- `.source(&BoundsTracker)`: The element the wave leaves from, such as a confirm button. Without it the wave leaves from a press inside just before. `WaveRevealType::Center` ignores both.
- `.duration(Duration)`: How long the wave takes to cross the screen: 1.6 seconds by default. Gathering before it and the glow after it take about 1.3 more.
- `.colors(impl IntoIterator<Item = impl Into<Hsla>>)`: Colors of the wave and of the glow it leaves on the edges: amber, sky, pink, peach and cyan by default. It takes up to 64.
- `.distortion(impl Into<Pixels>)`: How far the wave swells the screens under it, in pixels. 26 by default, and 0 turns it off.
- `.on_reveal_complete(impl Fn(bool, &mut Window, &mut App))`: Called when a wave finishes, with the `revealed` it carried in.

**`WaveRevealType`** The shape of the wave's front, and where it leaves from when nothing was pressed.

- `Vertical` (default): A wide arc that travels up or down, from the bottom edge.
- `Horizontal`: A tall arc that travels sideways, from the left edge.
- `Center`: A ring from the centre, wherever the press was.

</details>

## Wheel Picker

A wheel of choices, as for a time on a phone.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/wheel-picker.still.webp" width="640" alt="Wheel Picker, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/wheel-picker.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/wheel-picker.webp) · `beui::wheel_picker` · feature `wheel-picker` · difference 0.13, at worst 0.13

```rust
use beui::{prelude::*, wheel_picker::WheelPicker};
WheelPicker::new("size", ["Small", "Medium", "Large"])
    .aria_label("Size")
    .default_value("Medium")
    .on_change(|size, _, _| println!("{size}"));
```

> Wheel Picker, Color Picker thumbs and presets show their focus. beUI hides it.

> Arc Picker and Timeline go on after being caught, and Wheel Picker and Timeline go back when the app refuses a value. beUI leaves them between two choices.

<details><summary>All options</summary>

**`WheelPicker`** A 3D drum of options that coasts when flicked and always comes to rest on one of them.

Drag it, scroll it, or step it with the arrow keys, Home and End. It fills the width it is
given and sets its own height. Put several side by side for dates and times.

It keeps its own state, starting from `default_value`. Pass
`value` to keep the state yourself.

Takes GPUI's style methods.

- `WheelPicker::new(id: impl Into<ElementId>, options: impl IntoIterator<Item = impl Into<WheelPickerOption>>)`: `options` go from top to bottom, and their values must be unique. `id` is unique among its siblings, as the selection is kept under it.
- `.value(impl Into<SharedString>)`: The selected value, for controlled use. The wheel glides there when it changes.
- `.default_value(impl Into<SharedString>)`: The value it starts with when it keeps its own state. The first option by default.
- `.on_change(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the new value whenever another row reaches the centre, also during a drag. A flick only reports the row it comes to rest on.
- `.visible_count(usize)`: How many rows show, 5 by default. An even number shows one more, and 3 is the least. More rows make a flatter curve.
- `.item_height(impl Into<Pixels>)`: Row height in pixels. 36 by default.
- `.disabled(bool)`: Dims the wheel and stops it from being moved.
- `.sound(bool)`: Ticks as each row passes the centre.
- `.aria_label(impl Into<SharedString>)`: Names the wheel for assistive technology. It has no name by default.
- `.track_focus(&FocusHandle)`: Uses your focus handle, to focus the wheel from code.

**`WheelPickerOption`** A row of a `WheelPicker`. A string becomes one with itself as both value and label.

Made from `SharedString`, `&str`, `String` with `.into()`.

- `label: SharedString`: The text on the row.
- `value: SharedString`: What `WheelPicker::value` and `WheelPicker::on_change` call it. It has to be unique in the wheel.
- `WheelPickerOption::new(value: impl Into<SharedString>, label: impl Into<SharedString>)`: `value` is what the app gets, and `label` is what the row says.

</details>
