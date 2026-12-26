<!-- Written by parity/pages.mjs -->
# Blocks

[Motion](motion.md) · [Micro interactions](micro-interactions.md) · **Blocks** · [Agents and chat](agents.md) · [Charts](charts.md) · [Casino](casino.md) · [Sounds](sounds.md) · [All components by purpose](README.md)

This library is on the left, beUI in Chrome on the right. Click a picture to play it. The numbers are
[explained here](../../README.md#how-close-it-is).

"All options" has everything public in the component's module. Methods return the component unless
something else is written. The [guide](../GUIDE.md) says how to use a value or a handler from your view.

## 404 / Not Found

Whole pages for something that isn't there, in five designs.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/not-found.still.webp" width="640" alt="404 / Not Found, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/not-found.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/not-found.webp) · `beui::not_found` · feature `not-found` · difference 0.48, at worst 0.49

```rust
use beui::not_found::NotFoundGlitch;
NotFoundGlitch::new("missing").on_home(|_, _, _| { /* go home */ });
```

<details><summary>All options</summary>

**`NotFoundGlitch`** A 404 page whose code runs through random letters as it appears, and splits into two colors
under the pointer. With reduced motion it stands still.

Takes GPUI's style methods.

- `NotFoundGlitch::new(id: impl Into<ElementId>)`: Says 404 over two buttons, as wide as its parent and at least 420px high. `id` is unique among its siblings.
- `.code(impl Into<SharedString>)`: The big code, "404" by default.
- `.title(impl Into<SharedString>)`: The heading under the code. "Page not found" by default.
- `.description(impl Into<SharedString>)`: The line under the heading. "The page you are looking for moved, vanished, or never existed." by default.
- `.home_label(impl Into<SharedString>)`: The label of the first button, "Back home" by default.
- `.browse_label(impl Into<SharedString>)`: The label of the second button, "Browse components" by default.
- `.on_home(impl Fn(&ClickEvent, &mut Window, &mut App))`: Called when the first button is clicked or Enter is pressed on it. Without this the button is there but does nothing.
- `.on_browse(impl Fn(&ClickEvent, &mut Window, &mut App))`: Called when the second button is clicked or Enter is pressed on it. Without this the button is there but does nothing.

**`NotFoundMagnetic`** A 404 page whose digits lean towards the pointer. With reduced motion they stand still.

```rust
use beui::not_found::NotFoundMagnetic;
NotFoundMagnetic::new("missing").on_home(|_, _, _| { /* go home */ });
```

Takes GPUI's style methods.

- `NotFoundMagnetic::new(id: impl Into<ElementId>)`: Says 404 over two buttons, as wide as its parent and at least 420px high. `id` is unique among its siblings.
- `.code(impl Into<SharedString>)`: The big code, "404" by default.
- `.title(impl Into<SharedString>)`: The heading under the code. "Page not found" by default.
- `.description(impl Into<SharedString>)`: The line under the heading. "The page you are looking for moved, vanished, or never existed." by default.
- `.home_label(impl Into<SharedString>)`: The label of the first button, "Back home" by default.
- `.browse_label(impl Into<SharedString>)`: The label of the second button, "Browse components" by default.
- `.on_home(impl Fn(&ClickEvent, &mut Window, &mut App))`: Called when the first button is clicked or Enter is pressed on it. Without this the button is there but does nothing.
- `.on_browse(impl Fn(&ClickEvent, &mut Window, &mut App))`: Called when the second button is clicked or Enter is pressed on it. Without this the button is there but does nothing.

**`NotFoundSpotlight`** A 404 page whose code shows only in a spotlight that follows the pointer. With reduced
motion all of it shows.

```rust
use beui::not_found::NotFoundSpotlight;
NotFoundSpotlight::new("missing").on_home(|_, _, _| { /* go home */ });
```

Takes GPUI's style methods.

- `NotFoundSpotlight::new(id: impl Into<ElementId>)`: Says 404 over two buttons, as wide as its parent and at least 420px high. `id` is unique among its siblings.
- `.code(impl Into<SharedString>)`: The big code, "404" by default.
- `.title(impl Into<SharedString>)`: The heading under the code. "Page not found" by default.
- `.description(impl Into<SharedString>)`: The line under the heading. "The page you are looking for moved, vanished, or never existed." by default.
- `.home_label(impl Into<SharedString>)`: The label of the first button, "Back home" by default.
- `.browse_label(impl Into<SharedString>)`: The label of the second button, "Browse components" by default.
- `.on_home(impl Fn(&ClickEvent, &mut Window, &mut App))`: Called when the first button is clicked or Enter is pressed on it. Without this the button is there but does nothing.
- `.on_browse(impl Fn(&ClickEvent, &mut Window, &mut App))`: Called when the second button is clicked or Enter is pressed on it. Without this the button is there but does nothing.

**`NotFoundStacked`** A 404 page on a stack of cards that fans out under the pointer. With reduced motion it
stays closed.

```rust
use beui::not_found::NotFoundStacked;
NotFoundStacked::new("missing").caption("not in this deck");
```

Takes GPUI's style methods.

- `NotFoundStacked::new(id: impl Into<ElementId>)`: Says 404 over two buttons, as wide as its parent and at least 420px high. `id` is unique among its siblings.
- `.code(impl Into<SharedString>)`: The big code, "404" by default.
- `.title(impl Into<SharedString>)`: The heading under the code. "Page not found" by default.
- `.description(impl Into<SharedString>)`: The line under the heading. "The page you are looking for moved, vanished, or never existed." by default.
- `.home_label(impl Into<SharedString>)`: The label of the first button, "Back home" by default.
- `.browse_label(impl Into<SharedString>)`: The label of the second button, "Browse components" by default.
- `.on_home(impl Fn(&ClickEvent, &mut Window, &mut App))`: Called when the first button is clicked or Enter is pressed on it. Without this the button is there but does nothing.
- `.on_browse(impl Fn(&ClickEvent, &mut Window, &mut App))`: Called when the second button is clicked or Enter is pressed on it. Without this the button is there but does nothing.
- `.caption(impl Into<SharedString>)`: The line under the code, shown in capitals. "Out of the deck" by default.

**`NotFoundTerminal`** A 404 page as a terminal that types what went wrong.

```rust
use beui::not_found::NotFoundTerminal;
NotFoundTerminal::new("missing").error("open: no such document");
```

Takes GPUI's style methods.

- `NotFoundTerminal::new(id: impl Into<ElementId>)`: Says 404 over two buttons, as wide as its parent and at least 420px high. `id` is unique among its siblings.
- `.code(impl Into<SharedString>)`: The big code, "404" by default.
- `.title(impl Into<SharedString>)`: The heading under the code. "Page not found" by default.
- `.description(impl Into<SharedString>)`: The line under the heading. "The page you are looking for moved, vanished, or never existed." by default.
- `.home_label(impl Into<SharedString>)`: The label of the first button, "Back home" by default.
- `.browse_label(impl Into<SharedString>)`: The label of the second button, "Browse components" by default.
- `.on_home(impl Fn(&ClickEvent, &mut Window, &mut App))`: Called when the first button is clicked or Enter is pressed on it. Without this the button is there but does nothing.
- `.on_browse(impl Fn(&ClickEvent, &mut Window, &mut App))`: Called when the second button is clicked or Enter is pressed on it. Without this the button is there but does nothing.
- `.error(impl Into<SharedString>)`: What the terminal answers. "cd: no such file or directory: /page" by default.

</details>

## Availability Scheduler

The hours of each day of a week.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/availability-scheduler.still.webp" width="640" alt="Availability Scheduler, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/availability-scheduler.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/availability-scheduler.webp) · `beui::availability_scheduler` · feature `availability-scheduler` · difference 0.10, at worst 0.45

```rust
use beui::availability_scheduler::{AvailabilityScheduler, WeekAvailability};
AvailabilityScheduler::new("hours")
    .default_value(WeekAvailability::default())
    .step(15)
    .on_change(|week, _, _| {
        for (weekday, day) in week.days() {
            println!("{weekday:?}: {:?}", day.hours());
        }
    });
```

> Availability Scheduler's switches keep their thumbs in their tracks while rows glide. In beUI they drift up to 1.2px out.

<details><summary>All options</summary>

**`AvailabilityScheduler`** The hours of a week. Each day is switched on and off, has one or more ranges of time, and can
give its hours to other days.

A range always ends after it starts, on the same day: choosing one end past the other moves
that too.

It keeps its own state, starting from `default_value`. Pass
`value` to keep the state yourself.

Takes GPUI's style methods.

- `AvailabilityScheduler::new(id: impl Into<ElementId>)`: Starts with Monday to Friday from 9 to 5. `id` must be unique among its siblings.
- `.value(WeekAvailability)`: The hours, for controlled use: they then only change when you pass others.
- `.default_value(WeekAvailability)`: The hours it starts with when it keeps its own state.
- `.on_change(impl Fn(&WeekAvailability, &mut Window, &mut App))`: Called with the whole week when anything in it changes, controlled or not.
- `.step(u32)`: Minutes between the times to choose from, 30 by default. A time in between that is already set can be kept.
- `.format(impl Fn(Time) -> SharedString)`: Writes the times another way. "9:00 AM" by default.
- `.labels(AvailabilitySchedulerLabels)`: Replaces the names of the days and the other texts, which are in English.

**`DayAvailability`** The hours of a day. They are kept while it is not `enabled`, for when it is again.

The `ranges` are as they were entered: in any order, and they may overlap. Use
`hours` to find out when someone is available.

- `enabled: bool`: Whether the day is switched on. While it is off, its ranges are kept but don't count.
- `ranges: Vec<TimeRange>`: The times as they were entered, in any order, also while the day is off.
- `DayAvailability::open(ranges: impl IntoIterator<Item = TimeRange>)`: A day with these hours.
- `DayAvailability::closed()`: A day without hours.
- `.hours() -> Vec<TimeRange>`: The times this comes down to: in order, with ranges that overlap or touch as one. None while the day is not `enabled`.

**`TimeRange`** Hours of one day, from `start` until `end`. The last minute there is to end at is 23:59, which
stands for midnight.

- `start: Time`: When it begins.
- `end: Time`: When it ends, on the same day.
- `TimeRange::new(start: Time, end: Time)`: Doesn't check the times. `DayAvailability::hours` skips a range that doesn't end after it starts.

**`WeekAvailability`** The hours of every day of a week: `week[Weekday::Monday]`. By default Monday to Friday from 9
to 5.

```rust
use beui::availability_scheduler::{DayAvailability, TimeRange, WeekAvailability};
use jiff::civil::{Weekday, time};

let mut week = WeekAvailability::default();
let morning = TimeRange::new(time(10, 0, 0, 0), time(12, 30, 0, 0));
week[Weekday::Saturday] = DayAvailability::open([morning]);
assert!(!week[Weekday::Sunday].enabled);
```

- `WeekAvailability::closed()`: A week without hours.
- `.days() -> impl Iterator<Item = (Weekday, &DayAvailability)>`: The days from Monday on.

**`AvailabilitySchedulerLabels`** What an `AvailabilityScheduler` says. `{day}` is the name of a weekday.

- `weekdays: [SharedString; 7]`: Names of the days from Monday on, in the rows and wherever `{day}` stands.
- `toggle_day: SharedString`: Name of the switch of a day for screen readers, "Toggle {day} availability" by default.
- `unavailable: SharedString`: Shown in place of the times of a day that is off, "Unavailable" by default.
- `add_time: SharedString`: Tooltip of the plus button of a day, "Add time" by default.
- `add_range: SharedString`: Name of the plus button for screen readers, "Add time range to {day}" by default.
- `remove: SharedString`: Tooltip of the cross beside a range, "Remove" by default.
- `remove_range: SharedString`: Name of the cross beside a range for screen readers, "Remove time range" by default.
- `copy_times: SharedString`: Tooltip of the copy button of a day, "Copy times" by default.
- `copy_day: SharedString`: Name of the copy button for screen readers, "Copy {day} hours to other days" by default.
- `copy_to: SharedString`: Heading of the list of days to copy to, "Copy times to" by default.
- `every_day: SharedString`: Text of the button that copies to all other days at once, "Every day" by default.
- `apply: SharedString`: Text of the button that copies to the days that are ticked, "Apply" by default.
- `start: SharedString`: Name of the first time of a range for screen readers, "Start" by default.
- `end: SharedString`: Name of the second time of a range for screen readers, "End" by default.

</details>

## Bloom Menu

A button that grows into a grid of actions.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/bloom-menu.still.webp" width="640" alt="Bloom Menu, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/bloom-menu.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/bloom-menu.webp) · `beui::bloom_menu` · feature `bloom-menu` · difference 0.10, at worst 0.68

```rust
use beui::{bloom_menu::*, prelude::*};
BloomMenu::new("create")
    .items([
        BloomItem::new("Doc", lucide::FILE_TEXT),
        BloomItem::new("Table", lucide::TABLE),
    ])
    .on_select(|label, _, _| println!("{label}"));
```

<details><summary>All options</summary>

**`BloomMenu`** A button that grows into a menu from its middle, in every direction. Its items show up from the
middle outwards. The layout around it stays as it is.

The arrow keys walk the grid, and Escape, Tab or a press outside close it.

Takes GPUI's style methods.

- `BloomMenu::new(id: impl Into<ElementId>)`: Has the text "Create" and six sample items until you set `label` and `items`. `id` must be unique among its siblings.
- `.item(BloomItem)`: Adds one entry, as `items` does for several. The first one replaces the samples.
- `.items(impl IntoIterator<Item = BloomItem>)`: The entries, in rows of three, in place of the default ones: six things to create.
- `.label(impl Into<SharedString>)`: The text of the button and the title of the menu. "Create" by default.
- `.close_label(impl Into<SharedString>)`: Names the close button. "Close menu" by default.
- `.on_select(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the label of the item that is picked, before the menu closes.

**`BloomItem`** An entry of a `BloomMenu`.

- `BloomItem::new(label: impl Into<SharedString>, icon: Icon)`: `label` has to be unique in the menu, and is what `BloomMenu::on_select` is given.

</details>

## Card Dealer

A deck, a hand and a discard pile of playing cards.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/card-dealer.still.webp" width="640" alt="Card Dealer, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/card-dealer.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/card-dealer.webp) · `beui::card_dealer` · feature `card-dealer` · difference 0.18, at worst 0.32

```rust
use beui::{card_dealer::*, prelude::*};
CardDealer::new("table")
    .cards([
        DealerCard::new("A", DealerZone::Hand, "Ace of spades"),
        DealerCard::new("K", DealerZone::Deck, "King of spades"),
    ])
    .face(|card, _, _| {
        div()
            .size_full()
            .bg(rgb(0xffffff))
            .child(text(card.id.clone()))
    })
    .on_select(|id, _, _| println!("played {id}"));
```

<details><summary>All options</summary>

**`CardDealer`** A card table with a face-down deck, a fanned hand and a discard pile. Moving a card is just a
change of its zone: it arcs across the table to its new place and flips on the way. Cards hop
over each other when the hand is reordered, and lift while hovered or focused.

Takes GPUI's style methods.

- `CardDealer::new(id: impl Into<ElementId>)`: An empty table, 320px high and as wide as its parent. Where the cards are is kept under `id`, so it must be unique among its siblings.
- `.card(DealerCard)`: Adds one card on top of its zone. For the whole table use `cards`.
- `.cards(impl IntoIterator<Item = DealerCard>)`: Every card on the table. The order within each zone is that of the stack and of the fan, with the top card last.
- `.face(impl Fn(&DealerCard, &mut Window, &mut App) -> E) where E: IntoElement`: Draws the front of a card, which is clipped to rounded corners.
- `.back(impl Fn(&DealerCard, &mut Window, &mut App) -> E) where E: IntoElement`: Draws the back of a card, which has stripes by default.
- `.on_select(impl Fn(&SharedString, &mut Window, &mut App))`: Makes the cards in the hand buttons, and is called with the id of one that is pressed.
- `.card_size(width: impl Into<Pixels>, height: impl Into<Pixels>)`: Size of a card in pixels. 84 by 120 by default.
- `.spread(impl Into<Pixels>)`: The most space from one card in the hand to the next, in pixels. 46 by default.
- `.angle(f32)`: The turn from one card in the hand to the next, in degrees. 5 by default.
- `.aria_label(impl Into<SharedString>)`: Names the table for assistive technology. "Card table" by default.

**`DealerCard`** A card on a `CardDealer`'s table.

- `id: SharedString`: Unique on the table. A card that keeps its id flies when its zone changes.
- `zone: DealerZone`: Where it lies now. Pass another zone for the same id and the card flies there.
- `label: SharedString`: Names it for assistive technology while it is in the hand.
- `DealerCard::new(id: impl Into<SharedString>, zone: DealerZone, label: impl Into<SharedString>)`: `id` is what `CardDealer::on_select` is given, and `label` names the card for screen readers. What the card shows comes from `CardDealer::face`.

**`DealerZone`** Where on the table a card is.

- `Deck`: Face down at the top left.
- `Hand`: Fanned out at the bottom.
- `Pile`: Face up at the top right.

</details>

## Card Folder

A card in a purse that lifts out.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/card-folder.still.webp" width="640" alt="Card Folder, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/card-folder.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/card-folder.webp) · `beui::card_folder` · feature `card-folder` · difference 0.57, at worst 0.76

```rust
use beui::{card_folder::CardFolder, prelude::*};
CardFolder::new("card", "Travel card")
    .card_number("4242 4242 4242 0806")
    .expiry("08/29")
    .cvv("123")
    .card(div().size_full().bg(rgb(0x202120)));
```

> Card Folder shows its whole number beside a long title. beUI cuts off the last digits.

<details><summary>All options</summary>

**`CardFolder`** A payment card tucked into a stitched pocket. A press folds the pocket away and brings the card
forward, and another puts it back. The eye on the pocket shows the card's number and code.

It is 384px wide, and as high as a card is. Give it another width, not another height.

Takes GPUI's style methods.

- `CardFolder::new(id: impl Into<ElementId>, title: impl Into<SharedString>)`: The title is on the front of the pocket.
- `.card_number(impl Into<SharedString>)`: The whole number, of which only the last four digits show until it is revealed. All but the digits is left out.
- `.expiry(impl Into<SharedString>)`: The expiry date as text, such as `"08/29"`.
- `.cvv(impl Into<SharedString>)`: The security code, hidden until it is revealed.
- `.card(impl IntoElement)`: The face of the card, which fills it.
- `.open(bool)`: Makes it controlled: the card is out exactly while this is `true`.
- `.default_open(bool)`: Whether the card is out at first.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called when the card comes out or goes back, or should when controlled.
- `.details_visible(bool)`: Makes the details controlled: number and code show exactly while this is `true`.
- `.default_details_visible(bool)`: Whether number and code show at first.
- `.on_details_visible_change(impl Fn(bool, &mut Window, &mut App))`: Called when number and code are shown or hidden, or should be when controlled.
- `.on_click(impl Fn(&mut Window, &mut App))`: Called after a press on the folder has brought the card out or put it back.
- `.on_action(impl Fn(&mut Window, &mut App))`: Adds a button for further actions to the top right corner. It is light, for a dark card.
- `.aria_label(impl Into<SharedString>)`: Names the folder, in place of a description of the card.
- `.action_label(impl Into<SharedString>)`: Names the actions button.
- `.disabled(bool)`: Dims it and stops the folder, the eye and the actions button from being pressed or reached with Tab. Code can still open it with `open`.
- `.labels(CardFolderLabels)`: Replaces all texts.

**`CardFolderLabels`** What a `CardFolder` says, for translation. `{title}`, `{last_four}` and `{expiry}` stand for
those of the card.

- `open: SharedString`: Name of the folder for screen readers while the card is in it, "Open {title}, card ending in {last_four}, expires {expiry}" by default. `CardFolder::aria_label` wins over it.
- `close: SharedString`: Name of the folder for screen readers while the card is out, "Close {title}, card ending in {last_four}, expires {expiry}" by default.
- `show_details: SharedString`: Name of the eye button for screen readers while the number is hidden, "Show card details" by default.
- `hide_details: SharedString`: Name of the eye button for screen readers while the number shows, "Hide card details" by default.
- `expiry: SharedString`: Heading of the expiry date on the pocket, "Expiry" by default. It is written in capitals.
- `cvv: SharedString`: Heading of the security code on the pocket, "CVV" by default. It is written in capitals.
- `actions: SharedString`: Names the actions button. "Open actions for {title}" by default.

</details>

## Command Palette

A window of commands with search, for Cmd+K.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/command-palette.still.webp" width="640" alt="Command Palette, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/command-palette.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/command-palette.webp) · `beui::command_palette` · feature `command-palette` · difference 0.15, at worst 1.71

```rust
use beui::{
    command_palette::{CommandItem, CommandPalette},
    prelude::*,
};
CommandPalette::new("commands").items([
    CommandItem::new("home", "Go to Home")
        .group("Navigation")
        .icon(lucide::HOUSE)
        .hint("G H")
        .on_select(|_, _| println!("home")),
    CommandItem::new("new", "Create document").group("Actions"),
]);
```

> Command Palette keeps the arrow keys' row when the list scrolls under a resting pointer. In Chrome the row that slides under the pointer takes the highlight away from the keyboard.

> Command Palette keeps its rows while it closes with a search typed. beUI empties the list in the same moment, visible for about two frames.

<details><summary>All options</summary>

**`CommandPalette`** A dialog that finds and runs commands from the keyboard, opened with ⌘K or Ctrl+K.

Typing filters the commands, the arrow keys move the active row while the field keeps focus,
Enter runs it, and Escape closes. Render it all the time, closed too: that is when it listens
for its shortcut. It covers the window wherever it is rendered, and takes no space there.

Takes GPUI's style methods.

- `CommandPalette::new(id: impl Into<ElementId>)`: Closed and without commands; it opens with ⌘K or Ctrl+K. The recent commands and whether it is open are kept under `id`, so it must be unique among its siblings.
- `.item(CommandItem)`: Adds one command to search. For a whole list use `items`.
- `.items(impl IntoIterator<Item = CommandItem>)`: The commands to search.
- `.shortcut(impl Into<SharedString>)`: ⌘ or Ctrl with this key opens and closes the palette. "k" by default; "" turns it off.
- `.placeholder(impl Into<SharedString>)`: Hint in the search field. "Type a command or search…" by default.
- `.empty_message(impl Into<SharedString>)`: Shown when no command matches. "No results found." by default.
- `.open(bool)`: Makes the caller decide whether the palette is open, from what `on_open_change` reports.
- `.default_open(bool)`: Whether the palette starts open. Without effect together with `open`.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called when the shortcut, a choice, Escape or a click on the scrim opens or closes the palette.
- `.recent(bool)`: Lists the commands people pick first, under "Recent", while the search is empty. They are remembered while the app runs; to keep them longer, save what `on_recents_change` reports and pass it to `default_recents`.
- `.recent_limit(usize)`: How many recent commands to keep. 5 by default.
- `.default_recents(impl IntoIterator<Item = I>) where I: Into<SharedString>`: The ids of the recent commands to start with, newest first.
- `.on_recents_change(impl Fn(&[SharedString], &mut Window, &mut App))`: Called with the ids of the recent commands, newest first, when they change.
- `.labels(CommandPaletteLabels)`: Replaces the texts that have no method of their own.

**`CommandItem`** A command of a `CommandPalette`.

- `CommandItem::new(id: impl Into<SharedString>, label: impl Into<SharedString>)`: `id` has to be unique in the palette. `label` is shown and searched.
- `.group(impl Into<SharedString>)`: Heading the command is listed under, which is searched too. "Results" by default.
- `.hint(impl Into<SharedString>)`: Shortcut shown as a key at the end of the row, such as "⌘K".
- `.keywords(impl IntoIterator<Item = K>) where K: Into<SharedString>`: Other words that find this command. One of more than three words counts as a description, which only matches when nothing else does.
- `.icon(Icon)`: Shown before the label.
- `.badge(impl IntoElement)`: Shown after the label, such as a status tag.
- `.on_select(impl Fn(&mut Window, &mut App))`: Called when the command is chosen, before the palette closes. Focus is back where it was by then, so `window.dispatch_action(..)` reaches what the user was working in.

**`CommandPaletteLabels`** The palette's other texts, for translation.

- `close: SharedString`: Names the scrim for assistive technology. "Close command palette" by default.
- `dialog: SharedString`: Names the dialog. "Command palette" by default.
- `list: SharedString`: Names the list. "Commands" by default.
- `results: SharedString`: Heading of the commands without a group. "Results" by default.
- `navigate: SharedString`: Beside the up and down keys at the bottom of the palette, "Navigate" by default.
- `select: SharedString`: Beside the Enter key at the bottom of the palette, "Select" by default.
- `dismiss: SharedString`: Beside the Esc key at the bottom of the palette, "Close" by default.
- `recent: SharedString`: Heading of the recent commands. "Recent" by default.
- `clear_recent: SharedString`: The button at the bottom that forgets the recent commands, "Clear recent" by default.

</details>

## Dynamic Island

A pill that changes size with what it shows, as on a phone.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/dynamic-island.still.webp" width="640" alt="Dynamic Island, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/dynamic-island.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/dynamic-island.webp) · `beui::dynamic_island` · feature `dynamic-island` · difference 0.40, at worst 0.62

```rust
use beui::{
    dynamic_island::{DynamicIsland, DynamicIslandView},
    prelude::*,
};
let ringing = true;
DynamicIsland::new("island")
    .view(ringing.then_some("call"))
    .compact(text("9:41").id("time"))
    .child(
        DynamicIslandView::new("call")
            .gap_4()
            .child(text("Incoming call").id("title")),
    );
```

<details><summary>All options</summary>

**`DynamicIsland`** A black pill, as at the top of an iPhone, that springs open to the size of the view it shows.

Pin it to the top of its parent, so that views unfurl downward. The size follows the content,
also when that changes while a view is open. Assistive technology hears the texts with an id of
a view that opens.

Takes GPUI's style methods.

- `DynamicIsland::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: its size and the view that leaves are kept under it. Give it a `compact` part, or it shrinks to nothing while no view is open.
- `.view(Option<impl Into<SharedString>>)`: The id of the view to show, or `None` for the compact pill. With an id that no view has, the island shrinks to nothing.
- `.compact(impl IntoElement)`: Adds to what the pill shows while no view is open. Its parts sit side by side.
- `.child(DynamicIslandView)`: Adds a view. All of them are given in every frame, so that one can still leave.
- `.children(impl IntoIterator<Item = DynamicIslandView>)`: Adds views. All of them are given in every frame, so that one can still leave.

**`DynamicIslandView`** What a `DynamicIsland` shows while its view is this one. A row with some padding, which its
styles can change.

Takes GPUI's style methods and children.

- `DynamicIslandView::new(id: impl Into<SharedString>)`: `id` is what `DynamicIsland::view` names it by.

</details>

## Expandable Action Bar

A row of icons that show their labels on hover.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/expandable-action-bar.still.webp" width="640" alt="Expandable Action Bar, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/expandable-action-bar.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/expandable-action-bar.webp) · `beui::expandable_action_bar` · feature `expandable-action-bar` · difference 0.54, at worst 1.09

```rust
use beui::{expandable_action_bar::*, prelude::*};
ExpandableActionBar::new("actions")
    .item(
        ExpandableActionBarItem::new("copy", "Copy")
            .icon(lucide::COPY)
            .shortcut("C"),
    )
    .item(
        ExpandableActionBarItem::new("alerts", "Alerts")
            .icon(lucide::BELL)
            .badge("3"),
    )
    .on_action(|id, _, _| println!("{id}"));
```

> Expandable Action Bar scrolls when it is wider than its space. beUI says so in a comment, but in plain Chrome the wheel does not move it.

<details><summary>All options</summary>

**`ExpandableActionBar`** A pill of icon buttons that shows their labels while the pointer or the keyboard is on it.

Running an action collapses it again. beUI's way for fingers, where the first tap only
expands the bar, is left out, and so are the browser's tooltips, which repeat the labels.

Takes GPUI's style methods.

- `ExpandableActionBar::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: whether the bar is expanded is kept under it.
- `.item(ExpandableActionBarItem)`: Adds a button to the right end.
- `.items(impl IntoIterator<Item = ExpandableActionBarItem>)`: Adds buttons to the right end, after those there are.
- `.expanded(bool)`: Makes it controlled: the labels show exactly while this is `true`.
- `.default_expanded(bool)`: Whether the labels show at first, when uncontrolled.
- `.on_expanded_change(impl Fn(bool, &mut Window, &mut App))`: Called when the bar expands or collapses, or asks to when controlled.
- `.active(Option<impl Into<SharedString>>)`: The item to mark as active. With `None` the items' own `active` decides.
- `.on_action(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the id of the item whose action runs.
- `.size(ExpandableActionBarSize)`: `ExpandableActionBarSize::Md` by default, with 32px buttons.
- `.expand_on_hover(bool)`: Whether the pointer expands the bar. On by default.
- `.expand_on_focus(bool)`: Whether focus expands the bar, as it does by default. If not, running an action doesn't collapse it either.
- `.collapse_delay(Duration)`: How long the bar stays expanded after the pointer or focus has left. 90ms by default.
- `.render_item(impl Fn(&SharedString, ExpandableActionBarItemState, &mut Window, &mut App) -> E) where E: IntoElement`: Draws what is in each button, in place of its icon, label, badge and shortcut.

**`ExpandableActionBarItem`** One action of an `ExpandableActionBar`.

- `ExpandableActionBarItem::new(id: impl Into<SharedString>, label: impl Into<SharedString>)`: `id` is unique in the bar and is what the bar's handlers get. `label` shows beside the icon while the bar is expanded, and always names the button.
- `.icon(impl IntoElement)`: The icon, in a box of 14px or 16px by the bar's size. Without one the box stays empty.
- `.animated_icon(impl FnOnce(bool, &mut Window, &mut App) -> E) where E: IntoElement`: An icon that is told whether the pointer is on its button, in place of `icon`.
- `.badge(impl Into<SharedString>)`: A small count, in the button's corner while the bar is collapsed and after the label while it is expanded.
- `.shortcut(impl Into<SharedString>)`: A keyboard hint after the label, in windows at least 640 pixels wide. It is only a hint: binding the key is up to you.
- `.disabled(bool)`: Fades it, and takes no presses and no focus from Tab.
- `.active(bool)`: Highlights the item while the pointer is on no other. See also `ExpandableActionBar::active`.
- `.on_click(impl Fn(&mut Window, &mut App))`: Called when the action runs, before `ExpandableActionBar::on_action`.

**`ExpandableActionBarItemState`** What `ExpandableActionBar::render_item` is told about an item.

- `expanded: bool`: Whether the bar is expanded or on its way there.
- `active: bool`: Whether the item is marked as active, by itself or by the bar. The pointer has no part in it.

**`ExpandableActionBarSize`** How large the buttons, icons and labels of an `ExpandableActionBar` are.

- `Sm`: 28px buttons with 14px icons and 12px text.
- `Md` (default): 32px buttons with 16px icons and 14px text.

</details>

## Expandable Tabs

A bar of icons in which the selected one shows its label, with a panel above.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/expandable-tabs.still.webp" width="640" alt="Expandable Tabs, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/expandable-tabs.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/expandable-tabs.webp) · `beui::expandable_tabs` · feature `expandable-tabs` · difference 0.07, at worst 1.26

```rust
use beui::{
    expandable_tabs::{ExpandableTabs, ExpandableTabsItem},
    prelude::*,
};
ExpandableTabs::new("nav").item(
    ExpandableTabsItem::new("inbox", "Inbox")
        .icon(lucide::INBOX)
        .content(|_, _| div().w(px(240.)).child(text("Nothing new."))),
);
```

<details><summary>All options</summary>

**`ExpandableTabs`** A bar of icons. Pressing one opens its panel above the bar and shows its label; pressing it
again, pressing outside or Escape closes the panel.

It grows upwards, so align it to the bottom of its place.

Takes GPUI's style methods.

- `ExpandableTabs::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: which tab is open is kept under it.
- `.item(ExpandableTabsItem)`: Adds a tab to the right end.
- `.items(impl IntoIterator<Item = ExpandableTabsItem>)`: Adds tabs to the right end, after those there are.
- `.value(Option<impl Into<SharedString>>)`: Makes it controlled: the id of the open tab, or `None` for only the bar. Change it in `on_change`.
- `.default_value(impl Into<SharedString>)`: The id of the tab that is open at first.
- `.on_change(impl Fn(Option<&SharedString>, &mut Window, &mut App))`: Called with the id of the tab that opens, or `None` when the panel closes.
- `.aria_label(impl Into<SharedString>)`: Names the bar for screen readers, "Navigation tabs" by default.

**`ExpandableTabsItem`** One tab of `ExpandableTabs`.

- `ExpandableTabsItem::new(id: impl Into<SharedString>, label: impl Into<SharedString>)`: `id` is unique in the bar, for `value` and `on_change`. `label` shows beside the icon while the tab is open, and names the tab and its panel for screen readers.
- `.icon(impl IntoElement)`: The tab's icon, 16 pixels wide.
- `.content(impl Fn(&mut Window, &mut App) -> E) where E: IntoElement`: The panel, which should have a width of its own. All of them are measured to find the size of the open shell, so this is called often.

</details>

## Feedback Widget

A button in a corner that opens a form for feedback.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/feedback-widget.still.webp" width="640" alt="Feedback Widget, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/feedback-widget.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/feedback-widget.webp) · `beui::feedback_widget` · feature `feedback-widget` · difference 0.07, at worst 0.59

```rust
use beui::{feedback_widget::FeedbackWidget, prelude::*};
div()
    .relative()
    .size_full()
    .child(
        FeedbackWidget::new("feedback").on_submit(|feedback, _, cx| {
            cx.background_spawn(async move {
                println!("{}", feedback.message);
                Ok::<_, std::io::Error>(())
            })
        }),
    );
```

> Feedback Widget shows its form when reopened while it closes, and gives focus back. In beUI the panel stays empty then and focus is lost on Escape.

<details><summary>All options</summary>

**`FeedbackWidget`** A round button in a corner of its positioned parent that grows into a form, sends what is
written there, and thanks or offers another try.

Escape and a press outside close it, except while it is sending.

Takes GPUI's style methods.

- `FeedbackWidget::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: the message and what the widget shows are kept under it. It is placed absolutely, so its parent has to be `relative`.
- `.on_submit(impl Fn(FeedbackData, &mut Window, &mut App) -> Task<Result<(), E>>) where E: Debug`: Sends the feedback. The form waits for the task, and an error keeps the message for another try. Without this the user is thanked, but nothing is sent.
- `.position(FeedbackPosition)`: The corner of the parent it sits in, bottom right by default.
- `.title(impl Into<SharedString>)`: Heads the form and names the button. Overrides the one in `labels`.
- `.placeholder(impl Into<SharedString>)`: Shows in the empty field. Overrides the one in `labels`.
- `.icon(impl IntoElement)`: The icon of the button, 20 pixels in size. A speech bubble by default.
- `.labels(FeedbackLabels)`: Replaces all texts. `title` and `placeholder` win over the ones in here.

**`FeedbackData`** What the user wrote.

- `message: SharedString`: As typed. Never blank.

**`FeedbackPosition`** The corner a `FeedbackWidget` sits in and grows from.

- `BottomRight` (default), `BottomLeft`

**`FeedbackLabels`** The texts of a `FeedbackWidget`, in English by default.

- `title: SharedString`: Heads the form and names the button, the panel and the field for screen readers. "Help us improve" by default.
- `placeholder: SharedString`: Shown in the empty field, "Share an idea or report a bug" by default.
- `close: SharedString`: Name of the form's close button for screen readers, "Close" by default.
- `cancel: SharedString`: Text of the button that closes the form without sending, "Cancel" by default.
- `submit: SharedString`: Text of the button that sends the message, "Submit" by default. It is disabled while the field is blank.
- `sending: SharedString`: Shown on the submit button until the task is done, "Sending" by default.
- `sent_title: SharedString`: Heads the thanks, "Thanks!" by default. They close by themselves after 1.6 seconds.
- `sent_description: SharedString`: Text under the heading of the thanks, "Your feedback helps us build something better." by default.
- `error_title: SharedString`: Heads what shows when sending failed, "Something went wrong" by default.
- `error_description: SharedString`: Text under the heading of the error, "We couldn't send your feedback. Please try again." by default.
- `retry: SharedString`: Text of the button that sends the same message again after an error, "Try again" by default.

</details>

## File Upload

Two parts: files to attach, with links and audio, and a queue with progress.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/file-upload.still.webp" width="640" alt="File Upload, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/file-upload.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/file-upload.webp) · `beui::file_upload` · feature `file-upload` · difference 0.06, at worst 0.26

```rust
use beui::{file_upload::*, prelude::*};
AttachmentUpload::new("attachments")
    .default_value([AttachmentUploadItem::new(
        "brief",
        "launch-brief.pdf",
        AttachmentKind::File,
    )
    .size(32_400_000)])
    .on_files_added(|added, _, _| {
        for file in added {
            println!("uploading {:?}", file.path);
        }
    });
```

> Attachment Upload's playing recordings pulse and its removing rows spin from the start. In beUI both stand still in rows that were there at first.

<details><summary>All options</summary>

**`FileUpload`** A dropzone over a queue of files, each with its progress, a way to remove it and, when it
failed, to try again.

Files come from the Finder or, when the dropzone is pressed, from the system's dialog. The app
uploads them: it starts in `on_files_added` and
`on_retry`, stops in `on_remove`, and reports by changing
the items it gives to `value`.

```rust
use beui::{file_upload::*, prelude::*};
struct Assets {
    files: Vec<FileUploadItem>,
}
impl Assets {
    fn upload(&mut self, _: &FileUploadItem, _: &mut gpui::Context<Self>) {}
}
impl Render for Assets {
    fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        FileUpload::new("assets")
            .value(self.files.clone())
            .on_files_added(cx.listener(|this, added: &[FileUploadItem], _, cx| {
                this.files.extend_from_slice(added);
                for file in added {
                    this.upload(file, cx);
                }
                cx.notify();
            }))
            .on_remove(cx.listener(|this, removed: &FileUploadItem, _, cx| {
                this.files.retain(|file| file.id != removed.id);
                cx.notify();
            }))
    }
}
```

Takes GPUI's style methods.

- `FileUpload::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: the queue is kept under it, unless `value` is given.
- `.value(impl IntoIterator<Item = FileUploadItem>)`: Makes the queue controlled: it shows these, whose ids must differ. Needed to show progress, which the app reports by changing the items.
- `.default_value(impl IntoIterator<Item = FileUploadItem>)`: The files in the queue at first, when no `value` is given.
- `.on_change(impl Fn(&[FileUploadItem], &mut Window, &mut App))`: Called with the whole queue when files are added, removed or tried again. It is based on what was last drawn: where uploads change the items all the time, make each change to your own list in the other handlers instead, or the last bit of progress may be undone.
- `.on_files_added(impl Fn(&[FileUploadItem], &mut Window, &mut App))`: Called with the new files, whose `path` says where they are. They show as uploading.
- `.on_files_rejected(impl Fn(&[PathBuf], FileRejection, &mut Window, &mut App))`: Called with what was chosen or dropped and not added, once for each reason. The queue itself says nothing about it.
- `.on_remove(impl Fn(&FileUploadItem, &mut Window, &mut App))`: Called with a file when its remove button is pressed, for cancelling its upload.
- `.on_retry(impl Fn(&FileUploadItem, &mut Window, &mut App))`: Called with a file when its retry button is pressed, reset to uploading. Failed files have that button also without this.
- `.accept(impl Into<SharedString>)`: The files that can be chosen in the dialog, as HTML has it: `"image/*,.pdf"`. It leaves the others out of what was chosen. As in beUI, dropped files are not checked.
- `.multiple(bool)`: Whether several files can be chosen or dropped at once, as by default.
- `.max_files(usize)`: The most files the queue takes. More are left out, and the dropzone locks once it is full.
- `.disabled(bool)`: Turns the dropzone off. Files in the queue can still be removed.
- `.variant(FileUploadVariant)`: How the dropzone is laid out, `FileUploadVariant::Default` by default.
- `.title(impl Into<SharedString>)`: The heading in the dropzone, in place of the one in `labels`.
- `.description(impl Into<SharedString>)`: The line under the heading, in place of the one in `labels`.
- `.browse_label(impl Into<SharedString>)`: The text of the pill that looks like a button, in place of the one in `labels`.
- `.labels(FileUploadLabels)`: Replaces all texts. `title`, `description` and `browse_label` win over the ones in here.

**`AttachmentUpload`** A dropzone over a list of attachments: files, links, images with a preview, and recordings.

Files come from the Finder or, when the dropzone is pressed, from the system's dialog. New ones
show a short upload of their own, which lasts as long as the app gives them
`AttachmentStatus::Uploading`, and ends at once if it gives them
`AttachmentStatus::Failed`. For uploads whose progress should show, or that the user can
cancel, use `FileUpload`: a row here has no remove button while it uploads.

Takes GPUI's style methods.

- `AttachmentUpload::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: the list and its uploads are kept under it.
- `.value(impl IntoIterator<Item = AttachmentUploadItem>)`: Makes the list controlled: it shows these, whose ids must differ. Nothing is added or removed unless you do it, such as in `on_change`.
- `.default_value(impl IntoIterator<Item = AttachmentUploadItem>)`: The attachments in the list at first, when no `value` is given.
- `.on_change(impl Fn(&[AttachmentUploadItem], &mut Window, &mut App))`: Called with the whole list when attachments are added or removed.
- `.on_files_added(impl Fn(&[AttachmentUploadItem], &mut Window, &mut App))`: Called with the new files, whose `path` says where they are.
- `.on_files_rejected(impl Fn(&[PathBuf], FileRejection, &mut Window, &mut App))`: Called with what was chosen or dropped and not added, once for each reason. The list itself says nothing about it.
- `.on_remove(impl Fn(&AttachmentUploadItem, &mut Window, &mut App))`: Called with an attachment about 0.4 seconds after its remove button was pressed, when it leaves the list.
- `.on_retry(impl Fn(&AttachmentUploadItem, &mut Window, &mut App))`: Called with a failed attachment when its retry button is pressed. Without this it has none.
- `.on_audio_toggle(impl Fn(&AttachmentUploadItem, &mut Window, &mut App))`: Called with a recording when its play or pause button is pressed.
- `.playing(Option<impl Into<SharedString>>)`: The id of the recording that is playing, if any.
- `.accept(impl Into<SharedString>)`: The files that can be chosen in the dialog, as HTML has it: `"image/*,.pdf"`. It leaves the others out of what was chosen. As in beUI, dropped files are not checked.
- `.multiple(bool)`: Whether several files can be chosen or dropped at once, as by default.
- `.max_files(usize)`: The most attachments the list takes, after which the dropzone locks. 12 by default.
- `.max_file_size(u64)`: The largest file allowed, in bytes. 500 MB by default.
- `.disabled(bool)`: Turns the dropzone off. Attachments can still be removed.
- `.title(impl Into<SharedString>)`: The heading in the dropzone, in place of the one in `labels`.
- `.description(impl Into<SharedString>)`: The line under that heading, which is the largest size by default.
- `.attachments_label(impl Into<SharedString>)`: The heading over the list, in place of the one in `labels`.
- `.labels(AttachmentLabels)`: Replaces all texts. `title`, `description` and `attachments_label` win over the ones in here.

**`AttachmentUploadItem`** One row of an `AttachmentUpload`.

- `id: SharedString`: Tells it from the others in the list, so it must be unique there.
- `name: SharedString`: The file name or title to show. It also names the row's buttons for screen readers.
- `kind: AttachmentKind`: What the row looks like, `AttachmentKind::File` by default.
- `size: Option<u64>`: File size in bytes. Not shown for links and recordings.
- `href: Option<SharedString>`: What a link opens, and the source of an image that has no `preview`. Links have their button only for `http`, `https` and `mailto`, so that an address from elsewhere can't start an app or open a file.
- `preview: Option<ImageSource>`: The picture of an image, for its thumbnail and the preview. `href` is used without it.
- `current_time: Duration`: The position in a recording.
- `duration: Duration`: The length of a recording.
- `status: AttachmentStatus`: How its upload is going, `AttachmentStatus::Idle` by default.
- `error: Option<SharedString>`: What went wrong, shown while the status is `AttachmentStatus::Failed`. Without it `AttachmentLabels::upload_failed` shows.
- `path: Option<PathBuf>`: Where the file is on this computer, set only for one that the user chose here.
- `AttachmentUploadItem::new(id: impl Into<SharedString>, name: impl Into<SharedString>, kind: AttachmentKind)`: `id` is unique in the list, `name` is shown, and `kind` decides what the row looks like.
- `.size(u64)`: File size in bytes. Not shown for links and recordings.
- `.href(impl Into<SharedString>)`: What a link opens, and the source of an image that has no preview.
- `.preview(impl Into<ImageSource>)`: The picture of an image.
- `.current_time(Duration)`: The position in a recording.
- `.duration(Duration)`: The length of a recording.
- `.status(AttachmentStatus)`: How its upload is going, `AttachmentStatus::Idle` by default.
- `.error(impl Into<SharedString>)`: What went wrong, shown while the status is `AttachmentStatus::Failed`.

**`FileUploadItem`** A file in the queue of a `FileUpload`.

- `id: SharedString`: Tells it from the others in the queue, so it must be unique there.
- `name: SharedString`: Its extension picks the icon and the kind that the row shows.
- `size: u64`: File size in bytes, written after the kind as KB, MB and so on.
- `mime: Option<SharedString>`: The MIME type, for the icon and for a name without an extension.
- `progress: f32`: How much is uploaded, from 0 to 100. Only shown while uploading: a file that is done always shows 100.
- `status: FileUploadStatus`: How far its upload is, `FileUploadStatus::Queued` by default.
- `error: Option<SharedString>`: What went wrong, shown while the status is `FileUploadStatus::Error`.
- `path: Option<PathBuf>`: Where the file is on this computer, set only for one that the user chose here.
- `FileUploadItem::new(id: impl Into<SharedString>, name: impl Into<SharedString>, size: u64)`: A file that waits for its upload. `id` is unique in the queue, and `size` is in bytes.
- `.mime(impl Into<SharedString>)`: Its type, such as "application/pdf", which the icon goes by.
- `.progress(f32)`: How much is uploaded, from 0 to 100. Only shown while the status is `FileUploadStatus::Uploading`.
- `.status(FileUploadStatus)`: How far its upload is, `FileUploadStatus::Queued` by default.
- `.error(impl Into<SharedString>)`: What went wrong, shown while the status is `FileUploadStatus::Error`.

**`AttachmentKind`** What an attachment is, which decides how its row looks.

- `File` (default): Shows an icon, the name and the size.
- `Link`: Has a button that opens its `href`.
- `Image`: Has a thumbnail that opens a preview.
- `Audio`: Has a play button and shows the position. The app does the playing.

**`AttachmentStatus`** How far along an attachment is.

- `Idle` (default): At rest, with a remove button. The other statuses have none.
- `Uploading`: Fills the row with green and has no button at its end.
- `Complete`: Shows a green check in place of the remove button. Go back to `Idle` for a row that can be removed.
- `Failed`: Shows `AttachmentUploadItem::error` and a retry button, or only a warning icon without `AttachmentUpload::on_retry`. The row can't be removed meanwhile.

**`FileRejection`** Why files were turned away.

- `NotAFile`: Folders, and other things that aren't files.
- `Unreadable`: They are gone, or the app isn't allowed to look at them.
- `NotAccepted`: They were chosen in the dialog although `accept` leaves them out.
- `TooLarge`: Larger than `max_file_size`.
- `TooMany`: There is no room for them, or only one can be added at a time.

**`FileUploadStatus`** How far along a file is.

- `Queued` (default): Waits for its upload, without a progress bar.
- `Uploading`: Shows a spinner and a bar with `FileUploadItem::progress`.
- `Success`: Shows a green check and a full bar.
- `Error`: Shows `FileUploadItem::error` and a retry button.

**`FileUploadVariant`** How the dropzone of a `FileUpload` is laid out.

- `Default` (default): A row.
- `Centered`: A tall block with everything in its middle.

**`AttachmentLabels`** What an `AttachmentUpload` says, for translation. `{name}` stands for the name of an
attachment.

- `title: SharedString`: Heading of the dropzone, "Drag and drop or browse files" by default.
- `description: SharedString`: Line under the heading of the dropzone, "Maximum {size} file size" by default. `{size}` is the largest file allowed.
- `attachments: SharedString`: Heading over the list and its name for screen readers, "Attachments" by default.
- `limit_title: SharedString`: Heading of the dropzone while the list is full, "Attachment limit reached" by default.
- `limit_description: SharedString`: Line under the heading while the list is full, "{count} of {max} attachments added" by default.
- `uploading: SharedString`: Name of a row's progress for screen readers, "Uploading {name}" by default.
- `upload_complete: SharedString`: Tooltip of the check at the end of a row, "Upload complete" by default.
- `upload_complete_for: SharedString`: Read out by screen readers when an upload is complete, "Upload complete for {name}" by default.
- `removing_attachment: SharedString`: Tooltip of the spinner while a row is on its way out, "Removing attachment" by default.
- `removing: SharedString`: Read out by screen readers while a row is on its way out, "Removing {name}" by default.
- `upload_failed: SharedString`: Shown in the row of a failed attachment that has no error text, "Upload failed" by default. Also the tooltip of its warning icon.
- `upload_failed_for: SharedString`: Read out by screen readers when an upload failed and there is no retry button, "Upload failed for {name}" by default.
- `retry_upload: SharedString`: Tooltip of the retry button, "Retry upload" by default.
- `retry: SharedString`: Name of the retry button for screen readers, "Retry {name}" by default.
- `remove_attachment: SharedString`: Tooltip of the remove button, "Remove attachment" by default.
- `remove: SharedString`: Name of the remove button for screen readers, "Remove {name}" by default.
- `click_to_preview: SharedString`: Text in the tooltip of an image's thumbnail, "Click to preview" by default.
- `preview: SharedString`: Name of an image's thumbnail for screen readers, "Preview {name}" by default.
- `preview_of: SharedString`: Name of the open preview for screen readers, "Preview of {name}" by default.
- `close_preview: SharedString`: Name of what closes the preview, for screen readers: its button and the area around it. "Close image preview" by default.
- `play: SharedString`: Name of a recording's button for screen readers while it doesn't play, "Play {name}" by default.
- `pause: SharedString`: Name of a recording's button for screen readers while it plays, "Pause {name}" by default.
- `open: SharedString`: Name of the button that opens a link, for screen readers. "Open {name}" by default.
- `web: SharedString`: Shown at the end of a link's row, where files have their size. "Web" by default.

**`FileUploadLabels`** What a `FileUpload` says, for translation. `{name}` stands for the name of a file.

- `title: SharedString`: Heading of the dropzone, "Drop files here" by default.
- `description: SharedString`: Line under the heading of the dropzone, "Add files to the upload queue" by default.
- `browse: SharedString`: Text of the pill in the dropzone that looks like a button, "Browse" by default.
- `limit_title: SharedString`: Heading of the dropzone while the queue is full, "Upload limit reached" by default.
- `limit_description: SharedString`: Line under the heading while the queue is full, "{count} of {max} files added" by default.
- `queued: SharedString`: Name of a waiting file's status icon for screen readers, "Queued" by default.
- `uploading: SharedString`: Name of the spinner for screen readers while a file uploads, "Uploading" by default.
- `success: SharedString`: Name of an uploaded file's check for screen readers, "Uploaded" by default.
- `error: SharedString`: Name of a failed file's status icon for screen readers, "Failed" by default.
- `retry: SharedString`: Tooltip and name of the retry button, "Retry {name}" by default.
- `remove: SharedString`: Tooltip and name of the remove button, "Remove {name}" by default.
- `progress: SharedString`: Name of a file's progress bar for screen readers, "{name} upload progress" by default.

</details>

## Fixtures

The rounds of a tournament, as a tree or a wheel.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/knockout-bracket.still.webp" width="640" alt="Fixtures, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/knockout-bracket.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/knockout-bracket.webp) · `beui::knockout_bracket` · feature `knockout-bracket` · difference 0.09, at worst 1.32

```rust
use beui::{
    knockout_bracket::{KnockoutBracket, Match, MatchSide, Round, Team, Winner},
    prelude::*,
};
let side = |name, score| MatchSide::new(Team::new(name)).score(score);
KnockoutBracket::new("cup").rounds([
    Round::new(
        "Semi-finals",
        [
            Match::new("sf-1", side("Cloud9", 2), side("T1", 1))
                .winner(Winner::Home)
                .badge("BO3"),
            Match::new("sf-2", side("G2", 0), side("Fnatic", 2))
                .winner(Winner::Away)
                .badge("BO3"),
        ],
    ),
    Round::new(
        "Final",
        [Match::new("f", MatchSide::tbd(), MatchSide::tbd()).date("Sat, 14 Mar")],
    ),
]);
```

> Knockout Bracket moves the focus to the other arrow when one goes away. beUI drops it.

> Knockout Bracket shows the label of an arrow that slides under a resting pointer only once the pointer moves. beUI shows it at once.

<details><summary>All options</summary>

**`KnockoutBracket`** A knockout tournament as columns of cards, three rounds at a time. Paging on moves the cards
closer together around the rounds that are left. It scrolls sideways where it has no room for
its 846 pixels.

Takes GPUI's style methods.

- `KnockoutBracket::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: the round it is paged to is kept under it. Draws nothing without `rounds`.
- `.round(Round)`: Adds one round, after those there are. Start with the widest.
- `.rounds(impl IntoIterator<Item = Round>)`: The whole draw, the widest round first. Each round has half the matches of the one before it, and the winners of a round's matches `2k` and `2k + 1` meet in match `k` of the next.
- `.initial_round(usize)`: The index of the round in the first column at first: 1 by default, or the last one that has a round after it.
- `.third_place(Match)`: The play-off between the losers of the semi-finals, which goes below the bracket.
- `.third_place_label(impl Into<SharedString>)`: The heading of the `third_place` match, in place of the one in `labels`.
- `.labels(KnockoutBracketLabels)`: Replaces the bracket's own texts, which are in English by default.

**`KnockoutWheel`** A knockout tournament as a wheel: the first round's teams around the rim, a ring for each round
inside it, and the champion in the middle, whose way there is lit.

Pointing at a mark, or moving to it with the arrow keys, lights only that one and tells its
match. Up goes towards the middle, down away from it, left and right around the ring. The wheel
is 512 to 544 pixels wide, and scrolls sideways where it has less room.

```rust
use beui::{
    knockout_bracket::{KnockoutWheel, Match, MatchSide, Round, Team, Winner},
    prelude::*,
};
let side = |name, score| MatchSide::new(Team::new(name)).score(score);
KnockoutWheel::new("cup").rounds([
    Round::new(
        "Semi-finals",
        [
            Match::new("sf-1", side("Cloud9", 2), side("T1", 1)).winner(Winner::Home),
            Match::new("sf-2", side("G2", 0), side("Fnatic", 2)).winner(Winner::Away),
        ],
    ),
    Round::new(
        "Final",
        [Match::new("f", side("Cloud9", 3), side("Fnatic", 1)).winner(Winner::Home)],
    ),
]);
```

Takes GPUI's style methods.

- `KnockoutWheel::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: which mark has focus is kept under it. The wheel is empty without `rounds`.
- `.round(Round)`: Adds one round, after those there are. Start with the widest.
- `.rounds(impl IntoIterator<Item = Round>)`: The whole draw, the widest round first. Each round has half the matches of the one before it, and the winners of a round's matches `2k` and `2k + 1` meet in match `k` of the next.
- `.initial_round(usize)`: The index of the outermost round to draw. The teams that played it are the rim. All rounds by default.
- `.labels(KnockoutWheelLabels)`: Replaces the wheel's own texts, which are in English by default.

**`Team`** Who plays, with a logo, a flag, or their initials.

Pictures given by URL, which the flags are too, need an HTTP client in the app
(`cx.set_http_client`). Without one, or if a picture can't be loaded, the initials stand in.

- `Team::new(name: impl Into<SharedString>)`: `name` is what the team is called. The initials of its first two words show until there is a `logo` or a `code`.
- `.logo(impl Into<ImageSource>)`: Any square picture, from a URL, a file, an asset or memory. It wins over the `code`, and is drawn as it is, so it has to be readable on both themes.
- `.code(impl Into<SharedString>)`: Shows a country's flag, loaded from flagcdn.com. `code` is its ISO 3166-1 alpha-2 code in lower case. England is `gb-eng`.

**`MatchSide`** One of the two sides of a `Match`.

- `MatchSide::new(team: Team)`: A side whose team is known, without a score yet.
- `MatchSide::tbd()`: A place that isn't decided yet.
- `.score(impl Into<f64>)`: Goals or points. Leave it out for a match that hasn't been played: the wheel only writes a result if both sides have one.
- `.penalties(impl Into<f64>)`: Goals in the shootout. Set them on both sides.

**`Match`** Two sides playing each other.

- `Match::new(id: impl Into<SharedString>, home: MatchSide, away: MatchSide)`: `id` has to be unique in the tournament. `home` is the upper row of the bracket's card, and comes from the first of the two matches that lead here.
- `.date(impl Into<SharedString>)`: The day, already formatted.
- `.time(impl Into<SharedString>)`: The time, already formatted, which comes after the date.
- `.status(MatchStatus)`: Whether it is over. Without this, a match is finished once it has a `winner`.
- `.winner(Winner)`: Marks this side and dims the other one in the bracket, and takes the team on to the next ring of the wheel.
- `.badge(impl Into<SharedString>)`: Says how it ended in place of "FT", such as "AET" or "Forfeit".

**`Round`** The matches that are played at the same stage, from the top of the bracket down.

- `Round::new(name: impl Into<SharedString>, matches: impl IntoIterator<Item = Match>)`: `name` heads the round's column, and `matches` go from the top of the bracket down. Their order decides which winners meet.

**`Winner`** Which side of a `Match` won.

- `Home`: The first side given to `Match::new`, the upper row of the bracket's card.
- `Away`: The second side given to `Match::new`, the lower row of the bracket's card.

**`MatchStatus`** How far a `Match` is.

- `Upcoming`: Not over yet. The bracket's card has no "FT" and doesn't mark a winner, even if there is one.
- `Finished`: Over. The bracket's card says "FT", or the match's own `badge`, also without a winner.

**`KnockoutBracketLabels`** The bracket's texts, for translation. The parts in braces are filled in.

- `label: SharedString`: Name of the bracket for screen readers, "Tournament bracket" by default.
- `previous_round: SharedString`: Tooltip and name of the button that pages back, "Previous round" by default.
- `next_round: SharedString`: Tooltip and name of the button that pages on, "Next round" by default.
- `showing: SharedString`: Read out by screen readers after paging, "Showing {rounds}" by default. `{rounds}` is a list with an English "and".
- `third_place: SharedString`: Heading of the match for third place, "Third place play-off" by default.
- `tbd: SharedString`: Shown in place of a team that isn't known yet, "TBD" by default.
- `full_time: SharedString`: Badge of a finished match that has none of its own, "FT" by default.
- `full_time_penalties: SharedString`: Badge of a finished match that went to penalties, "FT (P)" by default.
- `side_score: SharedString`: How a screen reader reads out one side of a match, "{team} {score}" by default.
- `side_score_penalties: SharedString`: How a screen reader reads out a side with penalties, "{team} {score} ({penalties} on penalties)" by default.
- `match_result: SharedString`: How a screen reader reads out a finished match, "{round}: {home}, {away}" by default.
- `match_versus: SharedString`: How a screen reader reads out a match that isn't over, "{round}: {home} versus {away}" by default.
- `winner: SharedString`: Ends what a screen reader reads out for a match with a winner, "{team} won" by default.

**`KnockoutWheelLabels`** The wheel's texts, for translation. The parts in braces are filled in.

- `label: SharedString`: Name of the wheel for screen readers while there is no champion, "Tournament wheel" by default.
- `label_with_champion: SharedString`: Name of the wheel for screen readers once the final has a winner, "Tournament wheel, won by {team}" by default.
- `tbd: SharedString`: Shown in place of a team that isn't known, and as the tooltip of a match without a winner. "TBD" by default.
- `versus: SharedString`: Writes the teams of a match, "{home} v {away}" by default.
- `result: SharedString`: Writes a match with its score, "{teams} · {home}–{away}" by default. `{teams}` is what `versus` makes.
- `result_penalties: SharedString`: Writes a match with penalties, "{teams} · {home}–{away} ({homePenalties}–{awayPenalties} pens)" by default.
- `caption: SharedString`: Tooltip of a match that has a winner, "{round} · {match}" by default.

</details>

## Flight Seat Map

The seats of a plane, to pick from.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/flight-seat-map.still.webp" width="640" alt="Flight Seat Map, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/flight-seat-map.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/flight-seat-map.webp) · `beui::flight_seat_map` · feature `flight-seat-map` · difference 0.77, at worst 0.80

```rust
use beui::{flight_seat_map::*, prelude::*};
let layout = SeatMapLayout::new(["A", "B", "C", "", "D", "E", "F"])
    .section(SeatSection::new(1, 2).kind(SeatType::Premium).price(89.))
    .section(SeatSection::new(3, 12))
    .exit_rows([4]);
FlightSeatMap::new("seats", layout)
    .passengers([SeatPassenger::new("p1", "Maya Chen")])
    .taken(["1A", "3C"])
    .on_change(|seats, _, _| println!("{seats:?}"));
```

<details><summary>All options</summary>

**`FlightSeatMap`** A 3D aircraft cabin for picking seats on a booking.

The floor tips away from the viewer, every seat stands as a cushion and seatback, and a
passenger's head pops up over the seat they pick. The seats are one tab stop with arrow key
movement, and a summary totals the chosen ones. It keeps the selection itself unless
`value` is given.

Takes GPUI's style methods.

- `FlightSeatMap::new(id: impl Into<ElementId>, layout: SeatMapLayout)`: `id` is unique among its siblings: the selection is kept under it. Without `passengers` no seat can be picked.
- `.passenger(SeatPassenger)`: Adds someone who needs a seat.
- `.passengers(impl IntoIterator<Item = SeatPassenger>)`: Everyone who needs a seat. One passenger makes it a single-seat picker.
- `.taken(impl IntoIterator<Item = impl Into<SharedString>>)`: Seats that are already taken, such as "12A".
- `.value(SeatSelection)`: Makes the selection controlled: these seats show, by the passengers' ids. Keep what `on_change` gives you, or picking does nothing.
- `.default_value(SeatSelection)`: The selected seats at first, when the map keeps them.
- `.on_change(impl Fn(&SeatSelection, &mut Window, &mut App))`: Called with the whole selection whenever a passenger's seat changes.
- `.price_format(NumberFormat)`: How seat prices are written. Whole dollars by default.
- `.tilt(f32)`: How far the cabin floor tips away from the viewer, in degrees. 42 by default, and 0 draws it flat from above.
- `.sound(bool)`: Plays a pop when a head lands in a seat, a flick when a seat is given up, a click when switching passengers and a buzz on a taken seat.
- `.labels(FlightSeatMapLabels)`: Replaces the map's own texts, which are in English by default.

**`SeatSection`** A run of rows that share a seat type and price.

- `SeatSection::new(from: u32, to: u32)`: Rows `from` to `to`, including both, of standard seats that the fare includes.
- `.kind(SeatType)`: How its seats are sold, `SeatType::Standard` by default. It decides their color and what they are called, not their price.
- `.price(f64)`: The price of each seat. 0 is for seats included in the fare.

**`SeatMapLayout`** The cabin's shape: which seat letters sit where, and which rows exist.

- `SeatMapLayout::new(columns: impl IntoIterator<Item = impl Into<SharedString>>)`: Seat letters from left to right. An empty string is an aisle, as in `["A", "B", "C", "", "D", "E", "F"]`.
- `.section(SeatSection)`: Adds rows behind those there are.
- `.sections(impl IntoIterator<Item = SeatSection>)`: Adds rows behind those there are, from front to back.
- `.exit_row(u32)`: Adds a row with an emergency exit beside it, marked in green at both edges of the floor.
- `.exit_rows(impl IntoIterator<Item = u32>)`: Rows with an emergency exit beside them, marked in green at both edges of the floor.
- `.skip_rows(impl IntoIterator<Item = u32>)`: Row numbers the airline leaves out, such as 13.

**`SeatPassenger`** Someone travelling on the booking who needs a seat.

- `SeatPassenger::new(id: impl Into<SharedString>, name: impl Into<SharedString>)`: `id` has to be unique on the booking, and is the key in a `SeatSelection`. The initials of `name` show on the map.

**`SeatSelection`** is `BTreeMap<SharedString, SharedString>`: The seat of each passenger, such as "12A", by the passenger's id. Those without a seat aren't in it.

**`SeatType`** How a seat is sold.

- `Standard` (default): An ordinary seat.
- `ExtraLegroom`: One with more room in front.
- `Premium`: A seat of a premium cabin.

**`FlightSeatMapLabels`** The words of a `FlightSeatMap`. `{seat}` and `{name}` are filled in.

- `map: SharedString`: Name of the cabin for screen readers, "Seat map" by default.
- `seat: SharedString`: Name of a seat, in its tooltip and for screen readers. "Seat {seat}" by default.
- `window: SharedString`: Position of a seat at the cabin's wall, in its tooltip, its passenger's row and for screen readers. "Window" by default.
- `middle: SharedString`: Position of a seat between others, in the same places as `window`. "Middle" by default.
- `aisle: SharedString`: Position of a seat at an aisle, in the same places as `window`. "Aisle" by default.
- `standard: SharedString`: Name of `SeatType::Standard`, in the legend, a seat's tooltip and its passenger's row. "Standard" by default.
- `extra_legroom: SharedString`: Name of `SeatType::ExtraLegroom`, in the same places as `standard`. "Extra legroom" by default.
- `premium: SharedString`: Name of `SeatType::Premium`, in the same places as `standard`. "Premium" by default.
- `available: SharedString`: Read out by screen readers for a free seat, "Available" by default.
- `taken: SharedString`: Shown for seats that are sold, in the legend and their tooltips. "Taken" by default.
- `legend: SharedString`: Name of the legend for screen readers, "Seat types" by default.
- `selected_for: SharedString`: Read out by screen readers for a seat that a passenger has, "selected for {name}" by default.
- `included: SharedString`: Shown in place of a price of 0, "Included" by default.
- `passengers: SharedString`: Name of the list of passengers for screen readers, "Passengers" by default.
- `no_seat: SharedString`: Shown for a passenger who has no seat and isn't being seated now, "No seat yet" by default.
- `total: SharedString`: Shown before the sum of all prices, "Total" by default.
- `selected: SharedString`: Name of the color of the booking's own seats in the legend, "Selected" by default.
- `clear: SharedString`: Tooltip and name of the button that gives up a passenger's seat, "Remove seat for {name}" by default.
- `announce: SharedString`: Read out by screen readers when a seat is picked, "Seat {seat} selected for {name}" by default.
- `announce_cleared: SharedString`: Read out by screen readers when a seat is given up, "Seat removed for {name}" by default.
- `hint: SharedString`: Shown for the passenger who is being seated, "Pick a seat for {name}" by default. `{name}` is only the first name here.

</details>

## Infinite Masonry

Cards of different heights in columns, which loads more at the end.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/infinite-masonry.still.webp" width="640" alt="Infinite Masonry, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/infinite-masonry.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/infinite-masonry.webp) · `beui::infinite_masonry` · feature `infinite-masonry` · difference 1.50, at worst 16.20

```rust
use beui::{infinite_masonry::InfiniteMasonry, prelude::*};
let photos = std::rc::Rc::new(vec!["dawn.jpg"]);
let (count, loading) = (photos.len(), false);
InfiniteMasonry::new("photos", count, move |index, _, _| {
    gpui::img(photos[index]).w_full().into_any_element()
})
.h(px(544.))
.has_more(count < 100)
.loading(loading)
.on_load_more(|_, _| println!("fetch the next page"));
```

> Infinite Masonry asks for the next page as soon as its end comes near. beUI looks only when its set of visible cards changes, about 0.2s later in the clip.

<details><summary>All options</summary>

**`InfiniteMasonry`** A scrolling feed of cards of different heights in as many columns as fit. It only draws the
cards near the visible ones, and asks for more as the end comes near.

Give it a height. Items get the width of their column and are as high as they like. Tab reaches
it when there is something to scroll, and then the arrow, page, Home, End and space keys work.

Takes GPUI's style methods.

- `InfiniteMasonry::new(id: impl Into<ElementId>, count: usize, render_item: impl Fn(usize, &mut Window, &mut App) -> AnyElement)`: `count` items, each drawn by `render_item` from its index. `id` is unique among its siblings: the scroll position is kept under it.
- `.item_key(impl Fn(usize) -> K) where K: Into<ElementId>`: A unique name for an item that stays with it when others come before it. Its index by default.
- `.estimate_size(impl Fn(usize) -> f32)`: About how high an item is, in pixels, before it was first drawn. 240 by default. It decides which column an item goes to.
- `.on_load_more(impl Fn(&mut Window, &mut App))`: Called when the end comes near and there is more. Set `loading` until the items are there.
- `.has_more(bool)`: Whether more items can load. If not, the `end_state` shows.
- `.loading(bool)`: Shows a placeholder at the end of each column.
- `.render_loading_item(impl Fn(usize, &mut Window, &mut App) -> AnyElement)`: Draws a placeholder in place of the default one.
- `.error(impl IntoElement)`: Why the last page didn't load, in a card at the end. Nothing more is asked for until this is left out again.
- `.on_retry(impl Fn(&ClickEvent, &mut Window, &mut App))`: Adds a button to the `error` card, and is called when that is pressed. Does nothing without an error.
- `.empty_state(impl IntoElement)`: Shown when there are no items and none to load, in place of the default message.
- `.end_state(impl IntoElement)`: Shown below the last item when there are no more.
- `.min_column_width(impl Into<Pixels>)`: The narrowest a column gets before there is one less, 208px by default.
- `.max_columns(usize)`: The most columns, 4 by default.
- `.gap(impl Into<Pixels>)`: The space between items, 12px by default.
- `.overscan(usize)`: How many items it draws past the visible ones in each column, 4 by default.
- `.prefetch(usize)`: Asks for more when this many items from the end shows, 3 by default.
- `.animate_items(bool)`: Whether items that come later fade and slide in, as they do by default.
- `.aria_label(impl Into<SharedString>)`: Names the feed for screen readers, "Infinite masonry feed" by default.
- `.empty_label(title: impl Into<SharedString>, description: impl Into<SharedString>)`: Title and description of the message shown without items, "No items yet" by default. An `empty_state` replaces it.
- `.error_label(impl Into<SharedString>)`: The title of the `error` card, "Couldn't load more" by default.
- `.retry_label(impl Into<SharedString>)`: Text of the button that `on_retry` adds, "Try again" by default.
- `.loading_label(impl Into<SharedString>)`: Read out by screen readers while more items load, "Loading more items" by default.

</details>

## Liquid Action Menu

A round button whose actions flow out of it.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/liquid-action-menu.still.webp" width="640" alt="Liquid Action Menu, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/liquid-action-menu.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/liquid-action-menu.webp) · `beui::liquid_action_menu` · feature `liquid-action-menu` · difference 0.06, at worst 0.26

```rust
use beui::{liquid_action_menu::*, prelude::*};
LiquidActionMenu::new("actions").items([
    LiquidAction::new("upload", "Upload file")
        .icon(lucide::UPLOAD)
        .on_select(|_, _| println!("uploading")),
    LiquidAction::new("note", "New note").icon(lucide::SQUARE_PEN),
]);
```

<details><summary>All options</summary>

**`LiquidActionMenu`** A round button whose actions bud off it as drops of liquid, spread into pills with labels, and
melt back in when it closes. The pills keep their place in the layout while it is closed.

Escape and a press outside close it. With reduced motion the pills only fade.

Takes GPUI's style methods.

- `LiquidActionMenu::new(id: impl Into<ElementId>)`: A round button with a plus and no actions yet. `id` is unique among its siblings, and whether the menu is open is kept under it.
- `.item(LiquidAction)`: Adds one action below those that are there.
- `.items(impl IntoIterator<Item = LiquidAction>)`: Adds actions, shown from top to bottom on either side of the trigger.
- `.open(bool)`: Controls whether it is open.
- `.default_open(bool)`: Whether it is open at first.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called when it opens or closes, or asks to if `open` controls it.
- `.side(LiquidSide)`: Whether the actions stand above or below the trigger. `LiquidSide::Top` by default. It doesn't look for room.
- `.align(LiquidAlign)`: Which edges of the pills and the trigger are in line. `LiquidAlign::End` by default, the right ones.
- `.gap(impl Into<Pixels>)`: Space from pill to pill and from the trigger to the nearest one. 10px by default.
- `.close_on_select(bool)`: Whether it closes when an action is picked, which it does by default.
- `.icon(impl IntoElement)`: What is in the trigger, which turns by 45 degrees while the menu is open. A plus by default.
- `.aria_label(impl Into<SharedString>)`: Names the trigger for assistive technology. "Actions" by default.

**`LiquidAction`** An action of a `LiquidActionMenu`.

- `LiquidAction::new(id: impl Into<SharedString>, label: impl Into<SharedString>)`: `id` has to be unique in the menu.
- `.icon(Icon)`: Goes before the label.
- `.disabled(bool)`: Shows the action but blocks picking it.
- `.on_select(impl Fn(&mut Window, &mut App))`: Called when the action is picked, before the menu closes.

**`LiquidSide`** Which way the actions go from the trigger.

- `Top` (default): The actions stand above the trigger.
- `Bottom`: The actions stand below the trigger.

**`LiquidAlign`** How the pills line up with the trigger.

- `Start`: The left edges of the pills are in line with that of the trigger.
- `Center`: The pills are centred on the trigger.
- `End` (default): The right edges of the pills are in line with that of the trigger.

</details>

## Morphing Search

A search field, or chips, that grows into its results.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/morphing-search.still.webp" width="640" alt="Morphing Search, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/morphing-search.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/morphing-search.webp) · `beui::morphing_search` · feature `morphing-search` · difference 0.02, at worst 0.14

```rust
use beui::{
    morphing_search::{MorphingSearch, MorphingSearchItem},
    prelude::*,
};
MorphingSearch::new("search")
    .placeholder("Find components")
    .items([MorphingSearchItem::new("tokens", "Design tokens")
        .description("Color, type, and motion")
        .keywords(["theme", "styles"])
        .icon(lucide::PALETTE)])
    .on_select(|id, _, _| println!("{id}"));
```

<details><summary>All options</summary>

**`MorphingSearch`** A search field, or a compact icon, that grows into a panel of results over the page.

It opens on a click, or on a key pressed while no text field has focus. The arrow keys move the
active result while the field keeps focus, Enter chooses it, and Escape or a click beside the
panel closes. Focus returns to where it was.

Takes GPUI's style methods.

- `MorphingSearch::new(id: impl Into<ElementId>)`: A closed field without items, which opens on a click or the F key. `id` is unique among its siblings, and whether it is open is kept under it.
- `.item(MorphingSearchItem)`: Adds one item after those that are there, as `items` does.
- `.items(impl IntoIterator<Item = MorphingSearchItem>)`: Adds what can be found, by title, description and keywords. All of it shows before anything is typed.
- `.placeholder(impl Into<SharedString>)`: Hint in the field, which also names it. "Search" by default.
- `.shortcut(impl Into<SharedString>)`: Opens the search when pressed on its own while no text field has focus. "f" by default; "" turns it off.
- `.icon_only(bool)`: Shows a round button with an icon in place of the closed field.
- `.empty_message(impl Into<SharedString>)`: Shown when nothing matches. "No results found." by default.
- `.open(bool)`: Makes the caller decide whether the panel is open, from what `on_open_change` reports.
- `.default_open(bool)`: Whether the panel starts open. Without effect together with `open`.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when the panel opens or closes, or asks to if `open` controls it.
- `.on_query_change(impl Fn(&str, &mut Window, &mut App))`: Called with the query as the user types, and with "" as the panel opens and closes.
- `.on_select(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the id of the chosen item, before the panel closes.
- `.labels(MorphingSearchLabels)`: Replaces the names that only assistive technology reads.

**`MorphingSearchChips`** A search bar that collects terms as chips, and grows a card of recent searches and suggestions.

Enter adds the active row as a chip. Backspace at the start of the field selects the last chip,
and again removes it; the arrow keys walk over the chips. Delete removes the active recent
search. Escape clears the text first and then closes the card.

It keeps its values itself. To control one, pass it with `chips`,
`query`, `recents` or `open` and update it from
what the handler of the same name reports.

```rust
use beui::{morphing_search::MorphingSearchChips, prelude::*};
MorphingSearchChips::new("filters")
    .placeholder("Search inspiration")
    .default_recents(["dashboards", "empty states"])
    .suggestions(["dashboards", "dark mode", "onboarding"])
    .max_chips(4)
    .on_chips_change(|chips, _, _| println!("{chips:?}"));
```

Takes GPUI's style methods.

- `MorphingSearchChips::new(id: impl Into<ElementId>)`: An empty search bar without suggestions. `id` is unique among its siblings, and the chips, the text and the recent searches are kept under it.
- `.chips(impl IntoIterator<Item = T>) where T: Into<SharedString>`: The chips, for a caller that keeps them.
- `.default_chips(impl IntoIterator<Item = T>) where T: Into<SharedString>`: The chips to start with.
- `.on_chips_change(impl Fn(&[SharedString], &mut Window, &mut App))`: Called with all chips when one is added or removed.
- `.query(impl Into<SharedString>)`: The text in the field, for a caller that keeps it.
- `.default_query(impl Into<SharedString>)`: The text to start with.
- `.on_query_change(impl Fn(&str, &mut Window, &mut App))`: Called with the new text when it is typed or cleared, which also happens when it becomes a chip.
- `.recents(impl IntoIterator<Item = T>) where T: Into<SharedString>`: Recent searches, newest first, for a caller that keeps them.
- `.default_recents(impl IntoIterator<Item = T>) where T: Into<SharedString>`: The recent searches to start with, newest first. They are remembered while the app runs; to keep them longer, save what `on_recents_change` reports.
- `.on_recents_change(impl Fn(&[SharedString], &mut Window, &mut App))`: Called with all recent searches when one is added or removed.
- `.max_recents(usize)`: How many recent searches to keep. 5 by default.
- `.suggestions(impl IntoIterator<Item = T>) where T: Into<SharedString>`: Terms offered while typing.
- `.filter(impl Fn(&str, &str) -> bool)`: Whether a suggestion matches what is typed. By default it has to contain it, in any case. Pass `|_, _| true` for suggestions that already arrive filtered.
- `.max_suggestions(usize)`: How many matches to list under what is typed. 6 by default.
- `.loading(bool)`: Whether suggestions are on their way, which shows a spinner in the panel.
- `.max_chips(usize)`: The most chips allowed at once, without a limit by default. A term beyond it isn't added, which only assistive technology is told.
- `.normalize(impl Fn(&str) -> Option<String>)`: Cleans up a term before it becomes a chip, or rejects it with `None`. By default the spaces around it go.
- `.empty_state(impl IntoElement)`: Shown while the field is empty and there are no recent searches.
- `.side(SearchSide)`: Which way the panel grows. Up by default.
- `.open(bool)`: Whether the panel is open, for a caller that decides.
- `.default_open(bool)`: Whether the panel is open at first, unless `open` controls it. It shows only when there is something in it.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when the panel opens or closes, or asks to if `open` controls it. It opens as soon as the field gets the focus.
- `.disabled(bool)`: Fades it, keeps the panel closed and takes no text, no focus and no presses on chips.
- `.placeholder(impl Into<SharedString>)`: Hint in the empty field. "Search" by default. The bar at rest is as wide as this needs.
- `.aria_label(impl Into<SharedString>)`: Names the field for assistive technology. "Search" by default.
- `.actions(impl IntoElement)`: Controls at the end of the bar, such as filter buttons.
- `.labels(MorphingSearchChipsLabels)`: Replaces the English texts, on screen and for assistive technology.

**`MorphingSearchItem`** A result of a `MorphingSearch`.

- `MorphingSearchItem::new(id: impl Into<SharedString>, title: impl Into<SharedString>)`: `id` has to be unique in the search. `title` is shown and searched.
- `.description(impl Into<SharedString>)`: Smaller text under the title, which is searched too.
- `.keywords(impl IntoIterator<Item = K>) where K: Into<SharedString>`: Words that find this result but are not shown.
- `.icon(Icon)`: Shown before the title.
- `.on_select(impl Fn(&mut Window, &mut App))`: Called when this result is chosen, before the search's own `on_select`. Focus is back where it was by then.

**`SearchSide`** The way the panel of a `MorphingSearchChips` grows.

- `Top` (default): Up from the bar, over what is above it.
- `Bottom`: Down from the bar, over what is below it.
- `Auto`: Up, unless there is no room there and more below.

**`MorphingSearchChipsLabels`** The other texts of a `MorphingSearchChips`, for translation.

- `suggestions: SharedString`: The heading over the matches while something is typed, which also names their list. "Suggestions" by default.
- `recent: SharedString`: The heading over the recent searches while the field is empty. "Recent" by default.
- `recent_searches: SharedString`: Names the list of recent searches for assistive technology. "Recent searches" by default.
- `clear: SharedString`: On the button that removes all recent searches. "Clear" by default.
- `searching: SharedString`: Shown with a spinner while suggestions are `loading`. "Searching…" by default.
- `remove_filter: SharedString`: Names the button of a chip for assistive technology. `{term}` stands for the chip. "Remove filter {term}" by default.
- `hint: SharedString`: Tells assistive technology how the field works: which keys add a chip, remove one and remove a recent search.
- `filter_limit: SharedString`: Announced by assistive technology when a chip would be one too many. `{max}` is how many there can be. "Up to {max} filters" by default.
- `filter_added: SharedString`: Announced by assistive technology when a chip is added. "Added filter {term}" by default.
- `filter_removed: SharedString`: Announced by assistive technology when a chip is removed. "Removed filter {term}" by default.
- `filter_marked: SharedString`: Announced by assistive technology when Backspace has selected the last chip. "{term} selected. Press Backspace again to remove it." by default.
- `recent_removed: SharedString`: Announced by assistive technology when one recent search is removed. "Removed {term} from recent searches" by default.
- `recents_cleared: SharedString`: Announced by assistive technology when all recent searches are removed. "Cleared recent searches" by default.

**`MorphingSearchLabels`** What a `MorphingSearch` tells assistive technology, for translation.

- `close: SharedString`: Names what closes the search when pressed: everything beside the panel. "Close search" by default.
- `dialog: SharedString`: Names the panel for screen readers. "Search" by default.
- `results: SharedString`: Names the list of results for screen readers. "Search results" by default.

</details>

## Morphing Tabs

Tabs that can be reordered, the selected one joined to its panel.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/morphing-tabs.still.webp" width="640" alt="Morphing Tabs, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/morphing-tabs.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/morphing-tabs.webp) · `beui::morphing_tabs` · feature `morphing-tabs` · difference 0.78, at worst 0.86

```rust
use beui::{
    morphing_tabs::{MorphingTab, MorphingTabs},
    prelude::*,
};
MorphingTabs::new("rooms")
    .aria_label("Rooms")
    .tab(MorphingTab::new("general", "General").content(|_, _| text("The common room.")))
    .tab(MorphingTab::new("archive", "Archive").content(|_, _| text("Past rooms.")))
    .on_order_change(|ids, _, _| println!("{ids:?}"));
```

<details><summary>All options</summary>

**`MorphingTabs`** Tabs whose active one grows out of the panel below, and which can be dragged into another
order.

Left and right move the selection, and with Alt they move the tab itself. The order is kept
here; `on_order_change` reports it.

Takes GPUI's style methods.

- `MorphingTabs::new(id: impl Into<ElementId>)`: Draws nothing until it gets a tab. `id` is unique among its siblings, and the order of the tabs and the active one are kept under it.
- `.tab(MorphingTab)`: Adds a tab with an id that no other has. A new tab goes to the end: the order given counts only at first, as the user may have changed it since.
- `.tabs(impl IntoIterator<Item = MorphingTab>)`: Adds many tabs, each as `tab` does.
- `.value(Option<impl Into<SharedString>>)`: The active tab, for keeping it yourself. Pair it with `on_change`. The first enabled tab stands in for `None`, a disabled tab or one that is gone.
- `.default_value(impl Into<SharedString>)`: The tab that is active at first, instead of the first enabled one.
- `.on_change(impl Fn(&SharedString, &mut Window, &mut App))`: Called with a tab's id when it is picked, or takes over from an active one that is gone.
- `.on_order_change(impl Fn(&[SharedString], &mut Window, &mut App))`: Called with all ids in their new order after a drag or a move by keyboard.
- `.on_close(impl Fn(&SharedString, &mut Window, &mut App))`: Gives every tab a close button. Leave the tab out when this is called with its id.
- `.aria_label(impl Into<SharedString>)`: Names the row of tabs. "Tabs" by default.
- `.close_label(impl Into<SharedString>)`: Names the close buttons, with the tab's own label for `{label}`. "Close {label}" by default.

**`MorphingTab`** One tab of `MorphingTabs` and the panel it opens.

- `MorphingTab::new(id: impl Into<SharedString>, label: impl Into<SharedString>)`: `id` names it in callbacks and in the order.
- `.icon(impl IntoElement)`: An icon before the label, in a 32px square.
- `.disabled(bool)`: Stops it from being picked or dragged.
- `.content(impl Fn(&mut Window, &mut App) -> E) where E: IntoElement`: The panel while this tab is active. It is drawn a moment longer than that, while it fades, so this takes a function.

</details>

## Multi-chain Swap

Exchanges one token for another, across chains.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/swap.still.webp" width="640" alt="Multi-chain Swap, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/swap.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/swap.webp) · `beui::swap` · feature `swap` · difference 0.14, at worst 2.89

```rust
use beui::{
    prelude::*,
    swap::{Chain, MultiChainSwap, Token},
};
MultiChainSwap::new("swap")
    .chains([Chain::new("eth", "Ethereum", "Ξ").tone(rgb(0x627eea), gpui::white())])
    .tokens([
        Token::new("eth", "ETH", "Ether", "eth")
            .balance(1.245)
            .usd(3142.),
        Token::new("usdc", "USDC", "USD Coin", "eth")
            .balance(4521.)
            .usd(1.),
    ])
    .default_from("eth")
    .default_to("usdc")
    .network_fee("$1.20")
    .slippage("0.10%")
    .eta("≈ 12s")
    .on_swap(|order, _, _| println!("{order:?}"));
```

<details><summary>All options</summary>

**`MultiChainSwap`** A card for swapping one token for another, on the same network or across two. Its token
buttons open a picker inside the card.

The rate comes from the tokens' prices. The fee, the slippage and the time are those of beUI's demo
until you set them. All numbers shown are `f64`s, as beUI's are, so send the text of the
`SwapOrder` to an exchange and not something computed from them.

Takes GPUI's style methods.

- `MultiChainSwap::new(id: impl Into<ElementId>)`: A card with made-up tokens on well-known networks until it is given others. `id` is unique among its siblings, as the pair and the amount are kept under it.
- `.chain(Chain)`: One of the `chains`.
- `.chains(impl IntoIterator<Item = Chain>)`: The networks that the picker filters by. Some well-known ones by default.
- `.token(Token)`: One of the `tokens`.
- `.tokens(impl IntoIterator<Item = Token>)`: The tokens to pick from. A few with made-up balances by default. One whose chain is unknown is left out, and without any the card stays empty.
- `.default_from(impl Into<SharedString>)`: The id of the token to sell at first. "eth-eth" by default. The first token that is free stands in for an id that isn't among the tokens.
- `.default_to(impl Into<SharedString>)`: The id of the token to buy at first. "sol-sol" by default.
- `.network_fee(impl Into<SharedString>)`: The fee as shown below the fields, already formatted. "$0.42" by default, which is made up.
- `.slippage(impl Into<SharedString>)`: The slippage as shown below the fields, already formatted. "0.50%" by default, which is made up.
- `.eta(impl Into<SharedString>)`: How long the swap takes, already formatted. "≈ 24s" by default, which is made up.
- `.on_change(impl Fn(&SwapOrder, &mut Window, &mut App))`: Called when the pair, the amount or the address has changed, such as to work out the fee.
- `.on_swap(impl Fn(&SwapOrder, &mut Window, &mut App))`: Called when the large button is pressed, for an amount above zero that a known balance covers. Without a handler the press does nothing.
- `.on_settings(impl Fn(&mut Window, &mut App))`: Called when the button with the gear is pressed. The button is always there, and does nothing without this.
- `.labels(SwapLabels)`: Replaces the texts of the card and its picker, which are English by default.

**`Chain`** A network that tokens live on.

- `Chain::new(id: impl Into<SharedString>, name: impl Into<SharedString>, symbol: impl Into<SharedString>)`: `id` is what tokens refer to. `symbol` is the short glyph inside its dot.
- `.tone(background: impl Into<Hsla>, foreground: impl Into<Hsla>)`: The colors of its dot and of the glyph inside. The primary ones by default.

**`Token`** A token to swap.

- `Token::new(id: impl Into<SharedString>, symbol: impl Into<SharedString>, name: impl Into<SharedString>, chain: impl Into<SharedString>)`: `id` has to be unique among the tokens. `chain` is the id of the `Chain` it lives on.
- `.address(impl Into<SharedString>)`: Its contract, which the picker shows instead of the balance and searches.
- `.balance(f64)`: What the wallet holds. The Max button takes it, and a larger amount can't be swapped.
- `.usd(f64)`: The price of one token in US dollars, for the value and the rate. A token without one is swapped one to one, as in beUI.
- `.trending(bool)`: Lists it first in the picker while nothing is filtered.
- `.popular(bool)`: Lists it in the picker's row of popular tokens, which has room for six.

**`SwapOrder`** What a `MultiChainSwap` is set to.

- `from: SharedString`: The id of the token to sell.
- `to: SharedString`: The id of the token to buy.
- `amount: SharedString`: How much to sell, as typed: digits with at most one point.
- `address: Option<SharedString>`: Where the bought tokens go, if somewhere else. Only an address that looks right gets here, and the button says so.
- `SwapOrder::new(from: impl Into<SharedString>, to: impl Into<SharedString>, amount: impl Into<SharedString>)`: The ids of the tokens to sell and to buy, and how much to sell.
- `.address(impl Into<SharedString>)`: Sets where the bought tokens go, if somewhere else. The address isn't checked here.

**`SwapLabels`** The card's texts, for translation. The parts in braces are filled in.

- `title: SharedString`: Heading at the top of the card, "Swap" by default.
- `settings: SharedString`: Name of the gear button for screen readers, "Settings" by default.
- `reverse: SharedString`: Tooltip and name of the button between the fields, "Reverse direction" by default.
- `enter_amount: SharedString`: On the large button while the amount is empty or zero, "Enter an amount" by default.
- `insufficient: SharedString`: On the large button while the amount is more than the balance, "Insufficient {symbol}" by default. `{symbol}` is the token to sell.
- `swap_and_send: SharedString`: On the large button when the tokens go to another address, "Swap + Send to {address}" by default.
- `swap_tokens: SharedString`: On the large button when the swap can go ahead, "Swap {from} → {to}" by default. Both are symbols.
- `send_to_other: SharedString`: On the row that opens the address field, "Send to different address" by default.
- `send_to: SharedString`: Takes the place of `send_to_other` once a valid address is typed, "To: {address}" by default.
- `address_placeholder: SharedString`: Shown in the empty address field and its name for screen readers, "0x... or name.eth" by default.
- `clear_address: SharedString`: Name of the button that empties an address field with a wrong address, "Clear address" by default.
- `close: SharedString`: Name of what closes the token picker, for screen readers, "Close" by default.
- `select_from_token: SharedString`: Name of the picker for the token to sell, for screen readers, "Select from token" by default.
- `select_to_token: SharedString`: Name of the picker for the token to buy, for screen readers, "Select to token" by default.
- `search_placeholder: SharedString`: Shown in the picker's empty search field and its name for screen readers, "Search name or paste address" by default.
- `all_chains: SharedString`: On the picker's button that shows the tokens of every network, "All" by default.
- `popular: SharedString`: Above the picker's popular tokens, in capitals, "Most popular" by default.
- `results: SharedString`: Above the picker's list while something is typed, in capitals, "Results" by default.
- `trending: SharedString`: Above the picker's list while nothing is filtered, in capitals, "Trending" by default.
- `tokens: SharedString`: Above the picker's list while a network is chosen, in capitals, "Tokens" by default.
- `empty: SharedString`: Shown and read out when the picker finds nothing, "No tokens found" by default.
- `you_pay: SharedString`: Above the amount to sell, in capitals, and the name of its field, "You pay" by default.
- `you_get: SharedString`: Above the amount to buy, in capitals, "You get" by default.
- `rate: SharedString`: Before the rate below the fields, "Rate" by default.
- `network_fee: SharedString`: Before the `network_fee`, "Network fee" by default.
- `slippage: SharedString`: Before the `slippage`, "Slippage" by default.
- `eta: SharedString`: Before the `eta`, "ETA" by default.
- `max: SharedString`: On the button that sells the whole balance, in capitals, "Max" by default.

</details>

## Notification Stack

Notifications in a stack that opens to a list.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/notification-stack.still.webp" width="640" alt="Notification Stack, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/notification-stack.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/notification-stack.webp) · `beui::notification_stack` · feature `notification-stack` · difference 0.51, at worst 0.52

```rust
use beui::{
    notification_stack::{NotificationStack, NotificationStackItem},
    prelude::*,
};
let items = [
    NotificationStackItem::new("import", "Orders import failed").description("42s ago"),
    NotificationStackItem::new("sync", "Product sync fixed").description("5m ago"),
];
NotificationStack::new("notifications", items).on_view_all(|_, _| println!("open the inbox"));
```

<details><summary>All options</summary>

**`NotificationStack`** Notification cards that lie on one another, and spring into a list while the pointer rests on
them or they have the focus.

The list opens upwards over what is there, and the stack keeps its own place in the layout. A
press on the list follows `on_view_all`, or closes it, as Escape does.

Takes GPUI's style methods.

- `NotificationStack::new(id: impl Into<ElementId>, items: impl IntoIterator<Item = NotificationStackItem>)`: The newest notification comes first, and is on top. Their ids must differ.
- `.expanded(bool)`: Makes it controlled: it is a list exactly while this is `true`.
- `.default_expanded(bool)`: Whether it is a list at first.
- `.on_expanded_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when it opens or closes, or asks to when controlled.
- `.on_view_all(impl Fn(&mut Window, &mut App))`: Called when the list is pressed, which closes it otherwise.
- `.max_visible(usize)`: The most cards to show, 3 by default and at least 1. The count is that of all items.
- `.labels(NotificationStackLabels)`: Replaces all texts.

**`NotificationStackItem`** One card of a `NotificationStack`.

- `NotificationStackItem::new(id: impl Into<SharedString>, title: impl Into<SharedString>)`: `id` tells it from the others.
- `.description(impl Into<SharedString>)`: Smaller text under the title.
- `.trailing(impl Fn(&mut Window, &mut App) -> E) where E: IntoElement`: What is in the top right corner, such as a time. It takes the pointer's presses for the whole stack, so it should not be a control.

**`NotificationStackLabels`** What a `NotificationStack` says, for translation.

- `collapsed: SharedString`: The text under the cards while they lie on one another, after their count. "Notifications" by default.
- `expanded: SharedString`: The text under the cards while they are a list. "View all" by default.
- `empty: SharedString`: Shown in place of the cards when there are no notifications. "All caught up" by default.
- `collapsed_aria: SharedString`: Names the stack for assistive technology. `{count}` is how many notifications there are. "Notifications: {count}. Expand notifications." by default.
- `expanded_aria: SharedString`: Names the list for assistive technology, with `{count}` and with the text under it for `{label}`. "Notifications: {count}. {label}." by default.

</details>

## OTP Input

A code of single digits, with error and success.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/otp-input.still.webp" width="640" alt="OTP Input, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/otp-input.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/otp-input.webp) · `beui::otp_input` · feature `otp-input` · difference 0.02, at worst 0.16

```rust
use beui::{
    otp_input::{OtpInput, OtpStatus},
    prelude::*,
};
OtpInput::new("code")
    .label("Verification code")
    .hint("We sent it to your phone.")
    .status(OtpStatus::Idle)
    .on_complete(|code, _, _| println!("check {code}"));
```

> OTP Input goes on at the first empty slot after the app sets or clears the code. beUI keeps the old slot, so after a wrong code is cleared the first digit lands in the last one.

<details><summary>All options</summary>

**`OtpInput`** A row of slots for a one-time code, which takes typing, a pasted code and arrow keys as one
input.

Takes GPUI's style methods.

- `OtpInput::new(id: impl Into<ElementId>)`: Six empty slots. `id` is unique among its siblings, and the digits are kept under it.
- `.length(usize)`: How many slots there are. 6 by default.
- `.value(impl Into<SharedString>)`: The digits, for keeping them yourself. Pair it with `on_change`.
- `.default_value(impl Into<SharedString>)`: The digits at first.
- `.on_change(impl Fn(&str, &mut Window, &mut App))`: Called with the digits after every edit, also one that leaves them the same. Empty slots between digits are left out.
- `.on_complete(impl Fn(&str, &mut Window, &mut App))`: Called with the code when the user fills the last empty slot, after `on_change`. A `value` from the app doesn't call it.
- `.label(impl Into<SharedString>)`: Text above the slots, which also names the input for assistive technology. A press on it focuses the input.
- `.hint(impl Into<SharedString>)`: Text below the slots while idle.
- `.success_message(impl Into<SharedString>)`: Text below the slots on success.
- `.error_message(impl Into<SharedString>)`: Text below the slots on an error.
- `.status(OtpStatus)`: What the app found out about the code: it colors the slots and picks the text below them. `OtpStatus::Idle` by default.
- `.mask(bool)`: Shows dots instead of the digits.
- `.disabled(bool)`: Fades the slots, and takes no digits and no focus.
- `.auto_focus(bool)`: Takes the focus when it first shows.
- `.labels(OtpInputLabels)`: Replaces what it says to assistive technology.

**`OtpStatus`** What the caller found out about the code.

- `Idle` (default): Nothing yet, as while the user types. Shows the hint.
- `Error`: Turns the slots red, and shakes them as it sets in.
- `Success`: Turns the slots green and draws a check after them.

**`OtpInputLabels`** What an `OtpInput` says to assistive technology. Words in braces are filled in.

- `label: SharedString`: Names the input unless it has a `label`. "One-time passcode" by default.
- `progress: SharedString`: How far the code is, for `{progress}` in other texts and after pasting. "{entered} of {total} digits entered." by default.
- `entered: SharedString`: Said after a digit is typed. "{digit}. {progress}" by default.
- `masked_digit: SharedString`: Said for `{digit}` when the digits are masked. "Digit" by default.
- `deleted: SharedString`: Said after a digit is deleted. "Deleted. {progress}" by default.
- `position: SharedString`: Said after the arrow keys move to another slot. "{slot}, digit {position} of {total}." by default.
- `filled: SharedString`: Said for `{slot}` when it is filled and the digits are masked. "Filled" by default.
- `empty: SharedString`: Said for `{slot}` when it has no digit. "Empty" by default.
- `verified: SharedString`: Names the check that shows on success. "Verified" by default.

</details>

## Overflow Actions

A row of actions with a button for the rest.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/overflow-actions.still.webp" width="640" alt="Overflow Actions, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/overflow-actions.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/overflow-actions.webp) · `beui::overflow_actions` · feature `overflow-actions` · difference 0.39, at worst 0.85

```rust
use beui::{
    overflow_actions::{OverflowActionItem, OverflowActions},
    prelude::*,
};
OverflowActions::new("actions")
    .primary_action(OverflowActionItem::new("pin", "Pin").icon(lucide::PIN))
    .overflow_action(OverflowActionItem::new("branch", "Branch").icon(lucide::GIT_BRANCH))
    .on_action(|id, _, _| println!("{id}"));
```

<details><summary>All options</summary>

**`OverflowActions`** A pill of actions whose toggle springs it open to show some more.

beUI's tooltips of the browser are left out, as they only repeat the names.

Takes GPUI's style methods.

- `OverflowActions::new(id: impl Into<ElementId>)`: A collapsed rail with only its toggle, which is there even without extra actions. `id` is unique among its siblings, and whether the rail is expanded is kept under it.
- `.primary_action(OverflowActionItem)`: Adds an action that always shows.
- `.primary_actions(impl IntoIterator<Item = OverflowActionItem>)`: Adds many actions that always show, each as `primary_action` does.
- `.overflow_action(OverflowActionItem)`: Adds an action that shows only while the rail is expanded. Add it while collapsed too, so that it can move in and out.
- `.overflow_actions(impl IntoIterator<Item = OverflowActionItem>)`: Adds many actions that show while the rail is expanded, each as `overflow_action` does.
- `.expanded(bool)`: Controls whether the extra actions show. Without it the rail keeps track itself.
- `.default_expanded(bool)`: Whether the extra actions show at first, when uncontrolled.
- `.on_expanded_change(impl Fn(bool, &mut Window, &mut App))`: Called when the rail expands or collapses, or asks to when controlled.
- `.on_action(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the id of the action that is pressed.
- `.collapse_on_action(bool)`: Hides the extra actions after any action.
- `.size(OverflowActionsSize)`: The size of all buttons, `OverflowActionsSize::Md` by default.
- `.open_label(impl Into<SharedString>)`: Names the toggle while the rail is collapsed. "Show extra actions" by default.
- `.close_label(impl Into<SharedString>)`: Names the toggle while the rail is expanded. "Hide extra actions" by default.

**`OverflowActionItem`** One button of `OverflowActions`.

- `OverflowActionItem::new(id: impl Into<SharedString>, label: impl Into<SharedString>)`: `id` is what `OverflowActions::on_action` is given, and must be unique among all actions of the rail. `label` stands on the button.
- `.icon(impl IntoElement)`: Goes before the label, in a box of 14px or 16px that depends on the rail's size.
- `.disabled(bool)`: Fades the button, and takes no presses and no focus.
- `.aria_label(impl Into<SharedString>)`: Names the button for assistive technology in place of its label.
- `.on_click(impl Fn(&mut Window, &mut App))`: Called when the button is pressed, before `OverflowActions::on_action`.

**`OverflowActionsSize`** How large the buttons of `OverflowActions` are.

- `Sm`: Buttons of 32px with 12px text, in a rail 42px high.
- `Md` (default): Buttons of 36px with 14px text, in a rail 50px high.

</details>

## Prediction Market

A market to list, and a ticket to trade on it.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/prediction-market.still.webp" width="640" alt="Prediction Market, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/prediction-market.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/prediction-market.webp) · `beui::prediction_market` · feature `prediction-market` · difference 0.31, at worst 0.40

```rust
use beui::{
    prediction_market::{PredictionMarket, PredictionMarketOutcome},
    prelude::*,
};
PredictionMarket::new("ticket")
    .outcomes([
        PredictionMarketOutcome::new("yes", "Yes", 0.167),
        PredictionMarketOutcome::new("no", "No", 0.834),
    ])
    .balance(500.)
    .positions([("yes", 125.), ("no", 48.)])
    .on_trade(|order, quote, _, _| println!("{order:?} for {}", quote.payout));
```

> Swap and Prediction Market read decimal commas, Swap's Max types every digit. In beUI 1,5 becomes 15 and 1e-7 becomes 17.

> Prediction Market shows the selected outcome in the color its code asks for, and Max never exceeds the shares held. beUI's tabs cover that color, and rounding can exceed them.

<details><summary>All options</summary>

**`PredictionMarket`** A ticket for buying and selling shares in an outcome. It works out the payout, and says why an
order can't be placed.

`on_trade` comes 650ms after the press, once the ticket shows the trade as
filled, whatever the app does with it. Amounts are `f64`s, as beUI's are numbers, so send the
order's own text to an exchange rather than the numbers in the quote.

Takes GPUI's style methods.

- `PredictionMarket::new(id: impl Into<ElementId>)`: Starts with demo data: Up and Down, 500 dollars, and 24 and 16 shares. Set outcomes, balance and positions for a real market. `id` is unique among its siblings.
- `.outcome(PredictionMarketOutcome)`: Adds one outcome after those that are there, as `outcomes` does.
- `.outcomes(impl IntoIterator<Item = PredictionMarketOutcome>)`: Adds what can happen, a button each. Up and Down with demo prices by default. With an empty list the ticket is empty.
- `.value(PredictionMarketOrder)`: The order, for keeping it yourself. Pair it with `on_change`.
- `.default_value(PredictionMarketOrder)`: The order at first: to buy the first outcome, without an amount, by default.
- `.on_change(impl Fn(&PredictionMarketOrder, &mut Window, &mut App))`: Called with the whole order when any of it changes.
- `.on_trade(impl Fn(&PredictionMarketOrder, &PredictionMarketQuote, &mut Window, &mut App))`: Called with a valid order and what it comes to, once it shows as filled.
- `.on_sign_in(impl Fn(&mut Window, &mut App))`: Called when the button for connecting is pressed, which is there while not `authenticated`.
- `.authenticated(bool)`: Whether the user can trade, which is so by default. Otherwise there is a button to connect in place of the payout.
- `.order_type_label(impl Into<SharedString>)`: The text beside the tabs. "Market" by default.
- `.on_order_type(impl Fn(&mut Window, &mut App))`: Called when the text beside the tabs is pressed, such as to offer other types of orders.
- `.balance(f64)`: Dollars to buy with, which are the most an order may cost. 500 by default.
- `.positions(impl IntoIterator<Item = (S, f64)>) where S: Into<SharedString>`: The shares held in each outcome, by its id, which are the most that can be sold. An outcome that isn't in it has none. By default 24 of `up` and 16 of `down`.
- `.quick_amounts(impl IntoIterator<Item = f64>)`: What the buttons under the amount add to it. 10, 50, 100 and 500 by default.
- `.min_trade(f64)`: The fewest dollars to buy for. 1 by default.
- `.labels(PredictionMarketLabels)`: Replaces the English texts, on screen and for assistive technology.

**`PredictionMarketCard`** A market in a list: its question, its outcomes with a button each, and a bookmark. It fills the
height of its container.

```rust
use beui::{
    prediction_market::{MarketOutcome, PredictionMarketCard},
    prelude::*,
};
PredictionMarketCard::new("game", "Boston Celtics vs. Los Angeles Lakers")
    .category("Basketball")
    .status("Sunday · 7:30 PM")
    .volume("$2.4M")
    .volume_history([12., 18., 15., 26., 20., 32., 29., 38.])
    .outcome(MarketOutcome::new("celtics", "Celtics", 0.51).color(rgb(0x34d399)))
    .outcome(MarketOutcome::new("lakers", "Lakers", 0.49).color(rgb(0xfbbf24)))
    .on_outcome_click(|picked, _, _| println!("{picked:?}"));
```

Takes GPUI's style methods.

- `PredictionMarketCard::new(id: impl Into<ElementId>, title: impl Into<SharedString>)`: `title` is the market's question.
- `.icon(impl IntoElement)`: A picture or icon that goes into a round frame of 48 pixels beside the title. A picture from the web, such as `gpui::img(url)`, needs an HTTP client in the app.
- `.category(impl Into<SharedString>)`: Goes under the title, after the status.
- `.volume(impl Into<SharedString>)`: What has been traded, already formatted, such as "$2.4M".
- `.volume_history(impl IntoIterator<Item = f64>)`: The volume over time, oldest first, for a small chart. It takes two samples or more.
- `.status(impl Into<SharedString>)`: When it takes place, or how far it is.
- `.live(bool)`: Shows the status in red with a dot, for a game being played.
- `.outcome(MarketOutcome)`: Adds an outcome below the others. Its button says yes or no in turn: see `MarketSide`.
- `.outcomes(impl IntoIterator<Item = MarketOutcome>)`: Adds many outcomes, each as `outcome` does.
- `.on_outcome_click(impl Fn(&PredictionMarketSelection, &mut Window, &mut App))`: Called when the button of an outcome is pressed. The card doesn't remember which.
- `.bookmarked(bool)`: Whether it is bookmarked, for keeping that yourself. Pair it with `on_bookmark_change`.
- `.default_bookmarked(bool)`: Whether it is bookmarked at first.
- `.on_bookmark_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when the bookmark is pressed.
- `.labels(PredictionMarketCardLabels)`: Replaces the English texts, on screen and for assistive technology.

**`MarketOutcome`** An outcome on a `PredictionMarketCard`.

- `MarketOutcome::new(id: impl Into<SharedString>, label: impl Into<SharedString>, probability: f64)`: `probability` is from 0 to 1. The card shows it and the payout that follows from it.
- `.icon(impl IntoElement)`: A picture or icon that goes into a round frame of 32 pixels before the label. A picture from the web, such as `gpui::img(url)`, needs an HTTP client in the app.
- `.color(impl Into<Hsla>)`: The color of the line that shows the probability, such as a team's. Green by default.

**`PredictionMarketSelection`** The outcome that was picked on a `PredictionMarketCard`.

- `outcome: SharedString`: The id of the `MarketOutcome` whose button was pressed.
- `side: MarketSide`: What that button says. It follows from the outcome's place in the card, not from its label.

**`PredictionMarketQuote`** What a `PredictionMarketOrder` comes to.

- `amount: f64`: Dollars when buying, shares when selling.
- `price: f64`: Dollars per share, between 0.01 and 0.99.
- `shares: f64`: Shares bought or sold.
- `payout: f64`: Dollars won if the outcome comes true, or received for the shares.
- `error: Option<SharedString>`: Why the order can't be placed.

**`PredictionMarketOutcome`** What can happen, with the price of a share in it.

- `PredictionMarketOutcome::new(id: impl Into<SharedString>, label: impl Into<SharedString>, price: f64)`: `price` is from 0 to 1 dollar. One labelled "No" or "Down" is red.
- `.negative(bool)`: Whether it is red, for labels in other languages.

**`PredictionMarketOrder`** What is filled in on the ticket.

- `mode: PredictionMarketMode`: Whether to buy or to sell, which decides what `amount` counts.
- `outcome: SharedString`: The id of an outcome. One that doesn't exist, such as the empty one, stands for the first.
- `amount: SharedString`: As typed: dollars when buying, shares when selling.
- `PredictionMarketOrder::new(outcome: impl Into<SharedString>, amount: impl Into<SharedString>)`: The id of the outcome to buy, and for how much.
- `.mode(PredictionMarketMode)`: Whether to buy, as it does by default, or to sell, when the amount counts shares.

**`MarketSide`** What the button of an outcome says, which only depends on its place in the card.

- `Yes`: The first outcome, the third and so on, with a green button.
- `No`: The second outcome, the fourth and so on, with a red button.

**`PredictionMarketMode`** Whether an order buys or sells shares.

- `Buy` (default): Buys shares for a number of dollars, up to the balance.
- `Sell`: Sells a number of shares, up to those that are held.

**`PredictionMarketCardLabels`** The card's texts, for translation. The parts in braces are filled in.

- `payout_hint: SharedString`: The tooltip that explains the multiple beside an outcome.
- `payout_for: SharedString`: Names the multiple beside an outcome for assistive technology. "Potential payout for {outcome}" by default.
- `volume: SharedString`: The line under the outcomes with what has been traded. "{volume} vol." by default.
- `bookmark: SharedString`: Names the bookmark button for assistive technology. "Bookmark {title}" by default.
- `trade: SharedString`: Names the button of an outcome for assistive technology. "Trade {outcome} at {percent}%" by default.
- `percent: SharedString`: On the button of an outcome at rest. "{percent}%" by default.
- `yes: SharedString`: On a `MarketSide::Yes` button in place of the percentage, under the pointer or with keyboard focus. "Yes" by default.
- `no: SharedString`: On a `MarketSide::No` button in place of the percentage, under the pointer or with keyboard focus. "No" by default.

**`PredictionMarketLabels`** The ticket's texts, for translation. The parts in braces are filled in.

- `buy: SharedString`: On the tab for buying. "Buy" by default.
- `sell: SharedString`: On the tab for selling. "Sell" by default.
- `order_type: SharedString`: Stands beside the tabs unless there is an `order_type_label`. "Market" by default.
- `amount: SharedString`: Stands over the field when buying, and names it for assistive technology. "Amount" by default.
- `shares: SharedString`: Stands over the field when selling, and names it for assistive technology. "Shares" by default.
- `max: SharedString`: On the button that fills in the whole balance or all shares held. "Max" by default.
- `to_win: SharedString`: Beside the payout when buying. "To win" by default.
- `to_receive: SharedString`: Beside the payout when selling. "To receive" by default.
- `avg_price: SharedString`: The price of a share, under the title of the payout. "Avg. Price {price}" by default.
- `trade: SharedString`: On the main button when the order can be placed. "Trade" by default.
- `trading: SharedString`: On the main button while the order is being placed. "Trading" by default.
- `trade_filled: SharedString`: On the main button once the order is placed, until it is changed. "Trade filled" by default.
- `connect: SharedString`: On the button for users who aren't `authenticated`. "Connect" by default.
- `enter_amount: SharedString`: On the main button while there is no amount. "Enter an amount" by default.
- `minimum: SharedString`: On the main button when buying for less than `min_trade`, which is `{amount}`. "Minimum {amount}" by default.
- `insufficient_balance: SharedString`: On the main button when the amount is more than the balance. "Insufficient balance" by default.
- `not_enough_shares: SharedString`: On the main button when more shares would be sold than are held. "Not enough shares" by default.

</details>

## Project Folder

A folder that shows its files on hover and opens over the page.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/project-folder.still.webp" width="640" alt="Project Folder, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/project-folder.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/project-folder.webp) · `beui::project_folder` · feature `project-folder` · difference 0.06, at worst 0.67

```rust
use beui::{
    prelude::*,
    project_folder::{ProjectFolder, ProjectFolderPreview},
};
fn render() -> impl IntoElement {
    let page = |name: &'static str| {
        ProjectFolderPreview::new(name, move |_, _| div().size_full().p_2().child(text(name)))
    };
    ProjectFolder::new("brand", "Brand direction").previews([page("Logo"), page("Colors")])
}
```

<details><summary>All options</summary>

**`ProjectFolder`** A folder with cards in it. They fan out while the pointer is over the folder or it has focus,
and a click lays them out over the whole window.

Escape, a press beside the cards and a button bring them back into the folder. Style the folder
to change its button.

Takes GPUI's style methods.

- `ProjectFolder::new(id: impl Into<ElementId>, title: impl Into<SharedString>)`: `title` stands on the front of the folder and above the laid out cards.
- `.description(impl Into<SharedString>)`: The text beside the count. "Updated recently" by default.
- `.preview(ProjectFolderPreview)`: Adds one card after the ones that are there. Only the first five show.
- `.previews(impl IntoIterator<Item = ProjectFolderPreview>)`: Adds cards after the ones that are there. Only the first five show, and without any a click lays nothing out.
- `.count(usize)`: How many files the folder says it has. The number of previews by default.
- `.item_label(impl Into<SharedString>)`: What one of the files is called, such as "photo". More than one get an "s", so this is for English only; translate `labels` instead.
- `.open(bool)`: Whether the folder is open and its cards are fanned out, for the caller to control.
- `.default_open(bool)`: Whether a folder that controls this itself starts open.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called when the pointer, the focus, a click or closing the overlay opens or closes it.
- `.expanded(bool)`: Whether the cards are laid out over the window, for the caller to control.
- `.default_expanded(bool)`: Whether a folder that controls this itself starts with its cards laid out.
- `.on_expanded_change(impl Fn(bool, &mut Window, &mut App))`: Called when the cards are to be laid out or put back.
- `.on_click(impl Fn(&mut Window, &mut App))`: Called after a click on the folder has begun to lay out its cards.
- `.disabled(bool)`: Dims the folder and leaves it as it is.
- `.aria_label(impl Into<SharedString>)`: Names the folder for assistive technology, which otherwise reads its text.
- `.labels(ProjectFolderLabels)`: The folder's texts in another language. English by default.

**`ProjectFolderPreview`** A card of a `ProjectFolder`, such as the thumbnail of a file.

- `ProjectFolderPreview::new(id: impl Into<SharedString>, content: impl Fn(&mut Window, &mut App) -> E) where E: IntoElement`: `id` names the card among the others of its folder. `content` fills it, which is 94 by 158 pixels in the folder and larger in the overlay. While the card moves it shows in both.

**`ProjectFolderLabels`** What a `ProjectFolder` says, for translation.

- `description: SharedString`: The text beside the count, "Updated recently" by default, unless the folder has a description of its own.
- `count_one: SharedString`: How many files there are when that is one, "{count} file" by default. `{count}` is the number.
- `count_other: SharedString`: "{count} files" by default, for none or more than one. An `item_label` takes the place of both.
- `close_overlay: SharedString`: Name of the area around the overlay, which closes it, for screen readers. "Close file overlay" by default.
- `close: SharedString`: Name of the overlay's close button for screen readers, "Close {title}" by default. `{title}` is the folder's name.

</details>

## Sign Up Form

A whole form for a new account, with checks and password strength.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/signup-form.still.webp" width="640" alt="Sign Up Form, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/signup-form.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/signup-form.webp) · `beui::signup_form` · feature `signup-form` · difference 0.15, at worst 0.18

```rust
use beui::{prelude::*, signup_form::SignUpForm};
SignUpForm::new("sign-up").on_submit(|values, _, cx| {
    let email = values.email.clone();
    cx.background_executor().spawn(async move {
        // Send it to your server.
        if email.contains("taken") {
            Err("taken")
        } else {
            Ok(())
        }
    })
});
```

<details><summary>All options</summary>

**`SignUpForm`** A form for a new account: name, email, password with a strength meter, confirmation and terms.

It says that a field is wrong once the user has left it, never while they first type in it, and
takes that back as soon as the field is right. Its button follows what
`on_submit` returns.

It keeps its values and its status itself. Pass `value` or
`status` to keep them yourself.

Takes GPUI's style methods.

- `SignUpForm::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: what is typed is kept under it. The fields are empty and the terms not accepted.
- `.value(SignUpValues)`: What is in the fields, for controlled use: they then only change when you pass others.
- `.default_value(SignUpValues)`: What is in the fields at first.
- `.on_change(impl Fn(&SignUpValues, &mut Window, &mut App))`: Called with all values when the user changes one.
- `.on_submit(impl Fn(&SignUpValues, &mut Window, &mut App) -> Task<Result<(), E>>) where E: Debug`: Called with the values when the user submits and nothing is wrong with them. Until the task it returns is done, the button shows progress and the fields are blocked. `Err` offers to try again; say why with `error_message`. Without anything to wait for, return `Task::ready(Ok::<_, ()>(()))`.
- `.validate(impl Fn(&SignUpValues) -> SignUpErrors)`: Replaces the rules. Return a message for each field that is wrong, such as `SignUpErrors::default().email("Use your work address")`.
- `.status(SignUpStatus)`: What the button shows, for controlled use.
- `.error_message(Option<impl Into<SharedString>>)`: Why submitting failed, shown above the button.
- `.title(Option<impl Into<SharedString>>)`: The heading, instead of `SignUpLabels::title`. `None` leaves it out.
- `.description(Option<impl Into<SharedString>>)`: The line under the heading, instead of `SignUpLabels::description`. `None` leaves it out.
- `.submit_label(impl Into<SharedString>)`: The text of the button, instead of `SignUpLabels::submit`.
- `.footer(impl IntoElement)`: Goes under the button, such as a way to sign in.
- `.strength_meter(bool)`: Whether to show how strong the password is, which it does by default.
- `.labels(SignUpLabels)`: Replaces the texts.

**`SignUpErrors`** What is wrong with each field of a `SignUpForm`, if anything.

- `name: Option<SharedString>`: Shown under the name once the user has left that field or tried to submit. `None` if it is right.
- `email: Option<SharedString>`: Shown under the email address once the user has left that field or tried to submit. `None` if it is right.
- `password: Option<SharedString>`: Shown under the password once the user has left that field or tried to submit. `None` if it is right.
- `confirm_password: Option<SharedString>`: Shown under the second password once the user has left that field or tried to submit. `None` if it is right.
- `terms: Option<SharedString>`: Shown under the checkbox once the user has pressed it or tried to submit. `None` if it is right.
- `.name(impl Into<SharedString>)`: Says what is wrong with the name, which stops the form from being submitted.
- `.email(impl Into<SharedString>)`: Says what is wrong with the email address, which stops the form from being submitted.
- `.password(impl Into<SharedString>)`: Says what is wrong with the password, which stops the form from being submitted.
- `.confirm_password(impl Into<SharedString>)`: Says what is wrong with the second password, which stops the form from being submitted.
- `.terms(impl Into<SharedString>)`: Says what is wrong with the terms, which stops the form from being submitted.
- `.is_empty() -> bool`: Whether no field is wrong, so that the form can be submitted.

**`SignUpValues`** What is in the fields of a `SignUpForm`.

- `name: SharedString`: The person's name. By default it must not be blank.
- `email: SharedString`: The email address. By default it needs the shape `a@b.c`.
- `password: SharedString`: The password as it was typed. By default it needs 8 characters.
- `confirm_password: SharedString`: The password typed a second time. By default it has to be the same as `password`.
- `terms: bool`: Whether the terms are accepted.
- `password_strength(password: &str) -> usize`: How strong a password is, from 0 for too short to 4.

**`SignUpLabels`** Every text of a `SignUpForm`. `{count}` stands for the shortest
length of a password and `{level}` for one of the `strength_*` texts.

```rust
use beui::signup_form::SignUpLabels;
SignUpLabels {
    submit: "Join".into(),
    ..Default::default()
};
```

- `title: SharedString`: "Create your account" by default.
- `description: SharedString`: "Start building in under a minute." by default.
- `submit: SharedString`: "Create account" by default.
- `submitting: SharedString`: "Creating account" by default.
- `submitted: SharedString`: "Account created" by default.
- `retry: SharedString`: "Try again" by default.
- `name_label: SharedString`: "Name" by default.
- `name_placeholder: SharedString`: "Ada Lovelace" by default.
- `email_label: SharedString`: "Email" by default.
- `email_placeholder: SharedString`: "you@example.com" by default.
- `password_label: SharedString`: "Password" by default.
- `password_placeholder: SharedString`: "At least {count} characters" by default.
- `show_password: SharedString`: "Show password" by default.
- `hide_password: SharedString`: "Hide password" by default.
- `confirm_password_label: SharedString`: "Confirm password" by default.
- `confirm_password_placeholder: SharedString`: "Re-enter your password" by default.
- `terms: SharedString`: "I agree to the Terms and Privacy Policy" by default.
- `strength: SharedString`: "Password strength: {level}" by default.
- `strength_too_short: SharedString`: "Too short" by default.
- `strength_weak: SharedString`: "Weak" by default.
- `strength_fair: SharedString`: "Fair" by default.
- `strength_good: SharedString`: "Good" by default.
- `strength_strong: SharedString`: "Strong" by default.
- `name_required: SharedString`: "Enter your name." by default.
- `email_required: SharedString`: "Enter your email." by default.
- `email_invalid: SharedString`: "That doesn't look like an email address." by default.
- `password_required: SharedString`: "Choose a password." by default.
- `password_too_short: SharedString`: "Use at least {count} characters." by default.
- `confirm_password_required: SharedString`: "Confirm your password." by default.
- `password_mismatch: SharedString`: "Passwords don't match." by default.
- `terms_required: SharedString`: "Accept the terms to continue." by default.

Also `SignUpStatus` (`ButtonState` there): see [Button](motion.md#button).

</details>

## Swipe Deck

A stack of cards to swipe left or right.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/swipe-deck.still.webp" width="640" alt="Swipe Deck, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/swipe-deck.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/swipe-deck.webp) · `beui::swipe_deck` · feature `swipe-deck` · difference 0.89, at worst 3.18

```rust
use beui::{
    prelude::*,
    swipe_deck::{SwipeCard, SwipeDeck},
};
SwipeDeck::new("stays")
    .cards(["Lake Cabin", "Studio Loft"].map(|name| {
        SwipeCard::new(name, name, move |_, _| {
            div().p_4().child(text(name)).into_any_element()
        })
    }))
    .on_swipe(|card, direction, _, _| println!("{card}: {direction:?}"));
```

> Swipe Deck's cards always end fully opaque and in place. In beUI a card grabbed while it fades in stays translucent, and one undone into an empty deck rests 0.23px low.

> Swipe Deck puts the third card in its place at once. In beUI it sits one slot too high for about 300ms after a drag and then jumps, against its own comment.

<details><summary>All options</summary>

**`SwipeDeck`** A stack of cards to swipe left or right, like a dating or discovery app.

The top card follows the pointer and tilts from where it was grabbed. Past the threshold, or on
a fast flick, it flies off with the speed it was let go at. The cards behind lean forward as it
is dragged and settle into place once it goes. Undo brings the last card back in from the side
it left. It keeps the swipes itself unless `value` is given.

Takes GPUI's style methods.

- `SwipeDeck::new(id: impl Into<ElementId>)`: A deck without cards, with its three buttons below. `id` is unique among its siblings, as the swipes are kept under it.
- `.card(SwipeCard)`: One of the `cards`.
- `.cards(impl IntoIterator<Item = SwipeCard>)`: Every card, top of the deck first. Swiped cards stay in the list and are skipped.
- `.value(impl IntoIterator<Item = SwipeDecision>)`: The swipes made so far, oldest first, when the caller keeps them.
- `.default_value(impl IntoIterator<Item = SwipeDecision>)`: Swipes already made, when the deck keeps them.
- `.on_change(impl Fn(&[SwipeDecision], &mut Window, &mut App))`: Called with every swipe made so far after a swipe or an undo.
- `.on_swipe(impl Fn(&SharedString, SwipeDirection, &mut Window, &mut App))`: Called with the card's id and the direction when a card is swiped away.
- `.on_undo(impl Fn(&SharedString, SwipeDirection, &mut Window, &mut App))`: Called with the card's id and the direction it had left in when an undo brings it back.
- `.threshold(impl Into<Pixels>)`: How far a card has to be dragged to be swiped away on release, 110px by default. A fast flick needs less.
- `.max_visible(usize)`: How many cards are drawn in the stack, the top one included. 3 by default.
- `.show_controls(bool)`: Whether the pass, undo and like buttons are under the deck. They are by default.
- `.left_icon(impl IntoElement)`: Icon of the pass button instead of an X.
- `.right_icon(impl IntoElement)`: Icon of the like button instead of a heart.
- `.empty(impl IntoElement)`: Shown once every card is swiped, instead of the "No more cards" label.
- `.sound(bool)`: Plays a whoosh on each swipe and a lift on undo.
- `.labels(SwipeDeckLabels)`: Replaces the words of the deck, which are English by default.

**`SwipeDecision`** A swipe that was made.

- `id: SharedString`: The `SwipeCard`'s id.
- `direction: SwipeDirection`: Which way the card went.
- `SwipeDecision::new(id: impl Into<SharedString>, direction: SwipeDirection)`: A swipe of the card with this id, for `SwipeDeck::value` and `SwipeDeck::default_value`.

**`SwipeCard`** A card of a `SwipeDeck`.

- `SwipeCard::new(id: impl Into<SharedString>, label: impl Into<SharedString>, content: impl Fn(&mut Window, &mut App) -> AnyElement)`: `id` has to be unique in the deck. `label` names the card for assistive technology, in announcements such as "Liked Lake Cabin". `content` fills the card.

**`SwipeDirection`** Which way a card was swiped.

- `Left`: Passed: swiped to the left or with the X button.
- `Right`: Liked: swiped to the right or with the heart button.

**`SwipeDeckLabels`** The words of a `SwipeDeck`.

- `label: SharedString`: Name of the deck for screen readers, "Card deck" by default.
- `card: SharedString`: Name of the top card for screen readers, "Card {index} of {count}" by default.
- `left: SharedString`: On the button and the stamp for a swipe to the left, "Pass" by default. The stamp is in capitals.
- `right: SharedString`: On the button and the stamp for a swipe to the right, "Like" by default. The stamp is in capitals.
- `undo: SharedString`: Tooltip and name of the button that brings the last card back, "Undo" by default.
- `swiped_left: SharedString`: Read out after a swipe to the left, "Passed on {label}" by default. `{label}` is the card's.
- `swiped_right: SharedString`: Read out after a swipe to the right, "Liked {label}" by default. `{label}` is the card's.
- `restored: SharedString`: Read out when an undo brings a card back, "Brought back {label}" by default.
- `empty: SharedString`: Shown once every card is swiped, "No more cards" by default. `SwipeDeck::empty` replaces it.

</details>

## Swipeable List

Rows that are swiped to show actions.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/swipeable-list.still.webp" width="640" alt="Swipeable List, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/swipeable-list.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/swipeable-list.webp) · `beui::swipeable_list` · feature `swipeable-list` · difference 0.20, at worst 0.54

```rust
use beui::{prelude::*, swipeable_list::*};
SwipeableList::new("inbox")
    .item(
        SwipeItem::new("brief")
            .title("Launch brief")
            .right_actions([
                SwipeAction::new("trash", "Trash", lucide::TRASH_2).tone(SwipeTone::Danger)
            ]),
    )
    .on_action(|event, _, _| println!("{} {}", event.action, event.item));
```

<details><summary>All options</summary>

**`SwipeableList`** Rows that swipe left or right to show buttons behind them. One row is open at a time.

With the keyboard, Tab reaches a button on each row: the arrow keys move the row as a swipe
would, Enter shows its actions and Escape hides them.

Takes GPUI's style methods.

- `SwipeableList::new(id: impl Into<ElementId>)`: An empty list. `id` is unique among its siblings, as the open row is kept under it.
- `.item(SwipeItem)`: Adds a row below the ones before it.
- `.items(impl IntoIterator<Item = SwipeItem>)`: Adds rows below the ones before them.
- `.value(Option<SwipeOpen>)`: Controls which row is open. `None` is all closed.
- `.default_value(SwipeOpen)`: Which row is open at first.
- `.on_change(impl Fn(Option<&SwipeOpen>, &mut Window, &mut App))`: Called when a row opens or closes.
- `.on_action(impl Fn(&SwipeActionEvent, &mut Window, &mut App))`: Called when an action is pressed.
- `.action_width(impl Into<Pixels>)`: Width of each action in pixels. 56 by default.
- `.reveal_threshold(impl Into<Pixels>)`: The least a row has to be dragged to open when it is let go, 34px by default. It is never less than 46% of the width of its actions, but a flick needs less.
- `.close_on_action(bool)`: Whether a row closes after one of its actions, which it does by default.
- `.labels(SwipeableListLabels)`: Replaces the names of the buttons that show a row's actions, which only screen readers hear.

**`SwipeOpen`** A row that is open, and which of its actions show.

- `item: SharedString`: The id of the `SwipeItem`.
- `side: SwipeSide`: The side whose actions show.
- `SwipeOpen::new(item: impl Into<SharedString>, side: SwipeSide)`: The row with the id `item`, open at `side`. A side without actions shows nothing.

**`SwipeActionEvent`** An action that was pressed.

- `item: SharedString`: The id of the `SwipeItem` it belongs to.
- `action: SharedString`: The id of the `SwipeAction`.
- `side: SwipeSide`: The side of the row that the action is on.

**`SwipeAction`** A round button behind a row of a `SwipeableList`.

- `SwipeAction::new(id: impl Into<SharedString>, label: impl Into<SharedString>, icon: impl IntoElement)`: `id` has to be unique within the row. `label` names the button for assistive technology.
- `.tone(SwipeTone)`: The color of the icon, `SwipeTone::Neutral` by default.
- `.disabled(bool)`: Dims the button and blocks presses.
- `.on_click(impl Fn(&mut Window, &mut App))`: Called before the list's `SwipeableList::on_action`.

**`SwipeItem`** A row of a `SwipeableList`.

- `SwipeItem::new(id: impl Into<SharedString>)`: `id` has to be unique within the list.
- `.title(impl Into<SharedString>)`: Main line of the row, which also names the button that shows its actions.
- `.description(impl Into<SharedString>)`: Muted line under the title.
- `.meta(impl Into<SharedString>)`: Small text at the end of the row, such as a time.
- `.leading(impl IntoElement)`: Goes before the text, such as an avatar or an icon.
- `.content(impl IntoElement)`: Replaces the row's own layout of its texts.
- `.left_action(SwipeAction)`: One of the `left_actions`.
- `.left_actions(impl IntoIterator<Item = SwipeAction>)`: What swiping right shows.
- `.right_action(SwipeAction)`: One of the `right_actions`.
- `.right_actions(impl IntoIterator<Item = SwipeAction>)`: What swiping left shows.
- `.disabled(bool)`: Dims the row and turns off swiping.

**`SwipeSide`** The side of a row its actions are on. Swiping right shows the left ones.

- `Left`: At the left edge, shown by swiping the row to the right.
- `Right`: At the right edge, shown by swiping the row to the left.

**`SwipeTone`** The color of an action's icon.

- `Neutral` (default): Muted until it is hovered.
- `Primary`: The theme's foreground, for the action that matters most.
- `Success`: Green, for something that is settled or kept.
- `Warning`: Amber, for something to think about first.
- `Danger`: The theme's destructive color, for deleting.

**`SwipeableListLabels`** The words of a `SwipeableList`, for translation. `{title}` is filled in.

- `actions_for: SharedString`: Names the button that shows the actions of a row. "Actions for {title}" by default.
- `show_actions: SharedString`: Names that button where the row has no title. "Show actions" by default.

</details>

## Wallet Card

The balance of a wallet, with accounts and actions.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/wallet-card.still.webp" width="640" alt="Wallet Card, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/wallet-card.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/wallet-card.webp) · `beui::wallet_card` · feature `wallet-card` · difference 0.43, at worst 0.80

```rust
use beui::{
    prelude::*,
    wallet_card::{WalletAccount, WalletCard},
};
let balance = 12_480.32;
WalletCard::new("wallet", balance)
    .accounts([
        WalletAccount::new(
            "main",
            "Main Wallet",
            "0x8f3Cb1a29e4D7c6F1B2a3E9d0C4b5A6f7D8e9C0b",
        ),
        WalletAccount::new(
            "cold",
            "Cold Storage",
            "0x9F8e7D6c5B4a3E2d1C0b9A8f7E6d5C4b3A2e1F0d",
        ),
    ])
    .default_change(124.5)
    .on_send(|_, _| println!("send"));
```

> Wallet Card draws account pictures itself. beUI sends every account id to dicebear.com.

> Wallet Card keeps its last change when the balance is hidden, ignores changes below a cent, and long names leave its icons free. beUI goes back to the first change, shows +$0.00 and covers the icons.

> Wallet Card's arrow stays turned while its list is open. beUI's jumps back once the list has opened, although its code asks for half a turn.

<details><summary>All options</summary>

**`WalletCard`** An overview of a wallet: a switcher for its accounts and a search, which both grow out of their
buttons, the balance with its last change, and buttons for what to do with it.

Takes GPUI's style methods.

- `WalletCard::new(id: impl Into<ElementId>, balance: f64)`: `balance` is shown with two decimals. When it changes, the card says by how much.
- `.accounts(impl IntoIterator<Item = WalletAccount>)`: The accounts to switch between. Their ids have to be unique.
- `.account(impl Into<SharedString>)`: The id of the active account, for keeping it yourself. Pair it with `on_account_change`.
- `.default_account(impl Into<SharedString>)`: The id of the account that is active at first: the first one by default.
- `.on_account_change(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the id of an account when it is picked.
- `.balance_prefix(impl Into<SharedString>)`: What goes before the balance and its change. "$" by default.
- `.default_change(f64)`: The change to show until the balance changes. None by default.
- `.default_balance_hidden(bool)`: Starts with the balance hidden behind asterisks.
- `.on_send(impl Fn(&mut Window, &mut App))`: Called when "Send" is pressed. The button is there without it too, but does nothing.
- `.on_deposit(impl Fn(&mut Window, &mut App))`: Called when "Deposit" is pressed. The button is there without it too, but does nothing.
- `.on_swap(impl Fn(&mut Window, &mut App))`: Called when "Swap" is pressed. The button is there without it too, but does nothing.
- `.on_buy(impl Fn(&mut Window, &mut App))`: Called when "Buy" is pressed. The button is there without it too, but does nothing.
- `.search_placeholder(impl Into<SharedString>)`: Shown in the empty search field, in place of the one in the `labels`.
- `.search_recent(impl IntoIterator<Item = S>) where S: Into<SharedString>`: Searches to offer below the search field, filtered by what is typed.
- `.on_search_change(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the text as it is typed, or with a recent search that is picked.
- `.on_search_submit(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the trimmed text on Enter, or with a recent search that is picked.
- `.has_notifications(bool)`: Shows a pulsing dot on the bell.
- `.on_notifications(impl Fn(&mut Window, &mut App))`: Called when the bell is pressed. The bell is there without it too, but does nothing.
- `.labels(WalletCardLabels)`: Replaces the card's texts, which are English by default.

**`WalletAccount`** An account of a `WalletCard`.

- `WalletAccount::new(id: impl Into<SharedString>, name: impl Into<SharedString>, address: impl Into<SharedString>)`: `address` is shown shortened and copied in full.
- `.avatar(impl Fn() -> E) where E: IntoElement`: A picture of your own, 28 pixels wide. It is drawn more than once, so this takes a function: `.avatar(|| gpui::img("me.png").size_7().rounded_full())`.

**`WalletCardLabels`** The card's texts, for translation.

- `notifications: SharedString`: Name of the bell for screen readers, "Notifications" by default.
- `balance: SharedString`: Above the balance, "Balance" by default.
- `show_balance: SharedString`: Name of the eye button while the balance is hidden, for screen readers, "Show balance" by default.
- `hide_balance: SharedString`: Name of the eye button while the balance shows, for screen readers, "Hide balance" by default.
- `search: SharedString`: Name of the search button and its field for screen readers, "Search" by default.
- `search_placeholder: SharedString`: Shown in the empty search field, "Search" by default. `WalletCard::search_placeholder` replaces it.
- `no_matches: SharedString`: Shown when no recent search has what is typed in it, "No matches" by default.
- `no_recent: SharedString`: Shown before anything is typed when there are no recent searches, "No recent searches" by default.
- `select_account: SharedString`: Name of the list of accounts for screen readers, "Select account" by default.
- `send: SharedString`: On the first button below the balance, "Send" by default.
- `deposit: SharedString`: On the second button below the balance, "Deposit" by default.
- `swap: SharedString`: On the third button below the balance, "Swap" by default.
- `buy: SharedString`: On the last button below the balance, "Buy" by default.
- `copied: SharedString`: Read out after an address was copied, and the button's name for that moment, "Copied" by default.
- `copy_address: SharedString`: Name of the button that copies an account's address, for screen readers, "Copy address" by default.

</details>
