<!-- Written by parity/pages.mjs -->
# Blocks

[Motion](motion.md) · [Micro interactions](micro-interactions.md) · **Blocks** · [Agents and chat](agents.md) · [Charts](charts.md) · [Casino](casino.md) · [Sounds](sounds.md)

This library is on the left, beUI in Chrome on the right. Click a picture to play it. The numbers are
[explained here](../../README.md#how-close-it-is).

## 404 / Not Found

Animated 404 pages in five styles: glitch scramble, magnetic digits, cursor spotlight, a fanning card stack and a typed terminal.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/not-found.still.webp" width="640" alt="404 / Not Found, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/not-found.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/blocks/not-found.webp) · `beui::not_found` · feature `not-found` · difference 0.48, at worst 0.49

```rust
use beui::not_found::NotFoundGlitch;
NotFoundGlitch::new("missing").on_home(|_, _, _| { /* go home */ });
```

## Availability Scheduler

Weekly availability editor where each day springs between available and unavailable, time ranges add and remove with blur-slide motion, times pick from a scrollable dropdown, and a copy menu clones hours to other days.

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

## Bloom Menu

A button that morphs open into a menu and blooms iris-out from the center, the grid revealing in every direction with radially staggered items.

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

## Card Dealer

A card table with a face-down deck, a fanned hand and a discard pile. Cards arc across the table between them and flip in flight, hop over each other when the hand is sorted, and lift on hover. Data-driven by each card's zone, with custom faces and backs, keyboard-playable hand cards and reduced-motion support.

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

## Card Folder

A landscape card tucked into a stitched purse pocket that lifts forward as the purse compresses into its bottom seam, with controlled open and card-detail visibility plus a separate overflow action.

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

## Command Palette

⌘K palette with fuzzy filter, a gliding active row, key hints and a height that holds while you type.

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

## Dynamic Island

iOS-style island pill that morphs between live activity views with bouncy shell resize and blur crossfades.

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

## Expandable Action Bar

Compact icon actions that expand into labeled controls on hover or focus with shared layout motion.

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

## Expandable Tabs

Icon tab bar where the active tab expands to a labelled pill, with a panel above that morphs height and slides content direction-aware on switch.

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

## Feedback Widget

Corner trigger that morphs open into a feedback popup with message entry and animated sending, success and retry states.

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

## File Upload

Two file upload patterns: an attachment workspace for mixed files, links, audio and media, plus a progress queue with retry and removal.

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

## Fixtures

Animated tournament fixtures in two styles: a knockout bracket that pages through rounds, and a wheel that wraps the same tree around the champion. Both read the same array of rounds, so one dataset draws either.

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

## Flight Seat Map

3D aircraft cabin for picking seats on a booking: the floor tips away like a view down the aisle, every seat stands with a seatback, headrest, screen and tray, and taken seats show heads over the seatbacks. Rows, aisles, exit rows and skipped rows come from a layout prop, and a passenger's head pops up over the seat they pick while it reclines. Arrow keys move across the grid, and a summary totals the seat prices.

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

## Infinite Masonry

Responsive virtualized masonry that measures variable-height cards and loads more data as the user nears the end.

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

## Liquid Action Menu

A round action button whose actions bud off it as drops of liquid through an SVG goo filter, stretch on the way out and spread into labeled pills, then melt back in on close. Controlled or uncontrolled, Escape and outside press close it, and reduced motion swaps the goo for a fade.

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

## Morphing Search

Search field or compact icon that morphs into a glass results surface, whether opened by click or keyboard shortcut.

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

## Morphing Tabs

Reorderable tabs whose selected item grows into a white content surface, with the active shape gliding as tabs move and a shared morph between rooms.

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

## Multi-chain Swap

Cross-chain swap widget with chain + token selectors, morphing views, animated flip and quote.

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

## Notification Stack

Compact notification cards that spring from a stacked summary into a readable list on hover, focus or tap.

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

## OTP Input

One-time-code input with a gliding focus ring, digits that roll in per slot, error shake and a success check draw.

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

## Overflow Actions

Connected pill rail for primary actions that springs open to reveal extra controls.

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

## Prediction Market

Animated market listing cards with outcome CTAs, probabilities and bookmarks, plus a trade ticket with buy/sell modes and rolling amount entry.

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

## Project Folder

An interactive project folder that opens its file fan on hover or focus, expands into a focus-managed overlay, then retraces the complete path when closed.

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

## Sign Up Form

Composed sign-up form that flags a field only once it is left, then clears the moment it is fixed, with a length-weighted strength meter, password reveal and an animated submit lifecycle.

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

## Swipe Deck

A stack of cards to swipe left or right, like a dating or discovery app. The top card follows the pointer and tilts from where it was grabbed, with Like and Pass stamps fading in; past the threshold or on a fast flick it flies off with the release speed, while the cards behind lean forward and settle into place. Undo brings the last card back in from the side it left, and pass, undo and like buttons do the same from the keyboard.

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

## Swipeable List

Mobile-style list rows that swipe left or right to reveal contextual action buttons.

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

## Wallet Card

Wallet overview card with an account switcher and search that morph open from their triggers, a cascading balance with a live change pill and privacy toggle, copy-address, and Send / Deposit / Swap / Buy actions.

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
