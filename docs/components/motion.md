<!-- Written by parity/pages.mjs -->
# Motion

**Motion** · [Micro interactions](micro-interactions.md) · [Blocks](blocks.md) · [Agents and chat](agents.md) · [Charts](charts.md) · [Casino](casino.md) · [Sounds](sounds.md)

This library is on the left, beUI in Chrome on the right. Click a picture to play it. The numbers are
[explained here](../../README.md#how-close-it-is).

## Action Swap

CTA button and slot primitives for swapping text and icons with blur motion.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/action-swap.still.webp" width="640" alt="Action Swap, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/action-swap.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/action-swap.webp) · `beui::action_swap` · feature `action-swap` · difference 0.21, at worst 0.40

```rust
use beui::{action_swap::ActionSwapText, prelude::*};
let copied = true;
let label = if copied { "Copied" } else { "Copy" };
ActionSwapText::new("label", label, label).roll();
```

## Adaptive Stepper

Composable numeric stepper whose fixed footprint adapts at its minimum and maximum while the value rolls between steps.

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

## Animated Alert

Composable feedback with smooth transitions.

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

## Animated Avatar Group

Overlapping avatars that fan apart on hover, lift with a name tooltip, and expand from a +N count to show everyone.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/avatar-group.still.webp" width="640" alt="Animated Avatar Group, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/avatar-group.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/avatar-group.webp) · `beui::avatar_group` · feature `avatar-group` · difference 0.20, at worst 5.04

```rust
use beui::{
    avatar_group::{Avatar, AvatarSize},
    prelude::*,
};
Avatar::new("maya", "Maya Chen").size(AvatarSize::Lg);
```

## Animated Badge

Status badge with animated state icons, pulse feedback and compact size variants.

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

## Animated Breadcrumb

Composable breadcrumb navigation with soft path transitions, a hoverable overflow dropdown for long trails, custom separators, and router-link support.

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

## Animated Collapsible

Expandable content with a smooth reveal.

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

## Animated Color Selector

Composable color swatches with a spring-gliding selection ring, press feedback, native radio keyboard navigation, and controlled or uncontrolled state.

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

## Animated Context Menu

Composable context-menu primitives with a pointer-origin clip morph, a gliding active row, checkbox and radio choices, keyboard navigation, typeahead, and long-press support.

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

## Animated CTA Buttons

Expressive call-to-action buttons with expanding, hold, and slide interactions.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/expanding-arrow-button.still.webp" width="640" alt="Animated CTA Buttons, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/expanding-arrow-button.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/expanding-arrow-button.webp) · `beui::expanding_arrow_button` · feature `expanding-arrow-button` · difference 0.02, at worst 3.98

```rust
use beui::{expanding_arrow_button::ExpandingArrowButton, prelude::*};
ExpandingArrowButton::new("demo")
    .label("Book a demo")
    .on_click(|_, _, cx| cx.open_url("https://beui.dev"));
```

## Animated Pagination

Page navigation with a gliding current-page pill, page numbers that slide as the window moves, and ellipses that jump several pages.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/pagination.still.webp" width="640" alt="Animated Pagination, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/pagination.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/pagination.webp) · `beui::pagination` · feature `pagination` · difference 0.11, at worst 0.18

```rust
use beui::{pagination::Pagination, prelude::*};
Pagination::new("pages", 20)
    .default_value(6)
    .on_change(|page, _, _| println!("page {page}"));
```

## Animated Sidebar

A composable application sidebar with morphing nested navigation that folds into an animated icon rail on desktop and becomes a focus-managed sheet on mobile.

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

## Animated Toast Stack

Small pill toasts with a Sonner-style toast() API and a Toaster: status icons, promise toasts, action and cancel buttons. Older ones tuck behind the newest, fan out into a list on hover, and swipe away.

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

## Arc Picker

Radial text picker with top, bottom, left or right curves, smooth wheel movement and live selection on each scroll step. One persistent bracket frame grows and squeezes around each label. Supports drag momentum, keyboard input, disabled choices, controlled or uncontrolled values, forms and reduced motion.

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

## Aspect Ratio

Responsive media with smooth aspect ratio transitions.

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

## Before After Slider

Compare two images with a draggable divider. Drag or click anywhere on the frame, use the arrow keys, and keep vertical page scroll on touch.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/before-after-slider.still.webp" width="640" alt="Before After Slider, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/before-after-slider.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/before-after-slider.webp) · `beui::before_after_slider` · feature `before-after-slider` · difference 1.38, at worst 1.44

```rust
use beui::{before_after_slider::BeforeAfterSlider, prelude::*};
BeforeAfterSlider::new("edit")
    .before(gpui::img("raw.jpg").size_full())
    .after(gpui::img("graded.jpg").size_full())
    .on_change(|percent, _, _| println!("{percent}% before"));
```

## Bookshelf

A shelf of book spines. Click one and it slides out and turns in 3D to show its cover while the others make room. Arrow keys browse, Escape puts it back, and reduced motion swaps the turn for a fade.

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

## Bottom Sheet

Vaul-inspired draggable bottom sheet with snap points, inertia and glass surface.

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

## Bounce Sidebar

A vertical sidebar whose active dot jumps between destinations on a curved, spring-loaded path.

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

## Bouncy Accordion

Single-open accordion with weighted spring layout, icon rows and reduced-motion-safe content reveals.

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

## Button

Spring-pressed Button plus StatefulButton, MagneticButton, and MetallicButton variants.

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

## Card

Composable card with header, title, description, action, content and footer parts. Outlined or muted surfaces, standard or compact spacing, and an opt-in selectable state with press feedback that composes with Checkbox, Radio and Button.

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

## Center Morph Modal

A composable modal whose full-size surface unfolds from its exact center toward every edge, then folds back the same way with an inset close control.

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

## Checkbox

Form choice control with a draw-on checkmark, spring press feedback and indeterminate state support.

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

## Color Picker

Composable color picker whose trigger chip morphs into the saturation and brightness area. A loupe lifts off each thumb while you drag. Includes hue and opacity sliders, hex, RGB and HSL fields, an eye dropper, presets, full keyboard control, and a controlled or uncontrolled value.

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

## Combobox

Searchable combobox with a morphing portal, grouped filtering, keyboard navigation, and controlled or uncontrolled state.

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

## Cylinder Carousel

A carousel whose items line the inside of a cylinder, receding into the center and growing toward the edges. Drag, scroll or arrow-key to roll it, with a springy glide and snap. Reduced-motion drops the glide.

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

## Date Range Picker

Composable date range picker with opt-in single-date selection, root, trigger, popover content, calendar, header, grid, summary, footer, clear and preset parts, plus a shared state hook. Compact inline and dropdown compositions, direct month and year selection, and full keyboard navigation.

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

## Dock

macOS-style dock with grouped actions and a gliding active pill.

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

## Drawer

Side panel that slides in from the left or right with a spring, backdrop blur, body scroll lock and esc-to-close.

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

## Dropdown Menu

Composable dropdown menu that opens from its trigger, with a gliding highlight, submenus that stay open on a diagonal path, checkbox and radio items, shortcuts and full keyboard support.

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

## Expandable Control

Click-to-expand button and chip controls that reveal a label or trailing action through spring layout continuity.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/expandable-control.still.webp" width="640" alt="Expandable Control, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/expandable-control.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/expandable-control.webp) · `beui::expandable_control` · feature `expandable-control` · difference 0.06, at worst 0.20

```rust
use beui::{expandable_control::ExpandableButton, prelude::*};
ExpandableButton::new("bell")
    .icon(lucide::BELL)
    .label("Notifications");
```

## File Tree

Composable file and folder primitives with springing branches, a gliding selection, and complete keyboard navigation.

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

## Image Viewer

A composable React image viewer for galleries and attachment previews, with animated lightbox variants, custom thumbnails and controls, swipe and keyboard navigation, zoom and pan, accessible focus management, and controlled or uncontrolled selection.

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

## Input

Text input with label, left/right icons, optional stable error row, error shake and success check draw.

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

## Loader

Loading indicator with seventeen variants: spinner, dots, bars, dot-matrix, dither, morph, comet, scramble, metaballs, newton, helix, percent, and five terminal-style ascii spinners. Scales from one size prop, uses currentColor, and reduced-motion swaps every transform for a calm opacity pulse.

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

## Marquee

Infinite horizontal or vertical scroll with pause-on-hover.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/marquee.still.webp" width="640" alt="Marquee, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/marquee.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/marquee.webp) · `beui::marquee` · feature `marquee` · difference 0.25, at worst 0.35

```rust
use beui::{marquee::Marquee, prelude::*};
const CITIES: [&str; 3] = ["Oslo", "Kyoto", "Lima"];
Marquee::new("cities").items(CITIES.len(), |index, _, _| text(CITIES[index]).nowrap());
```

## Morphing Modal

Family-app-style modal. A single panel that morphs its height as you navigate between inner views, with blur cross-fade on content.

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

## Multi Select

Composable multi-select primitives with searchable options, removable animated tokens, and a morphing collision-aware panel.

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

## Number Animation

Animated number primitives for count-up values, rolling tickers, and fixed-slot digit swaps.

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

## Particle Morph

A word or icon made of dots on canvas. Change the shape and every dot flies along a curved path into the new one, and the pointer pushes the dots apart until they spring back.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/particle-morph.still.webp" width="640" alt="Particle Morph, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/particle-morph.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/particle-morph.webp) · `beui::particle_morph` · feature `particle-morph` · difference 1.68, at worst 12.99

```rust
use beui::{particle_morph::ParticleIcon, vector::SvgPath};
ParticleIcon::new(SvgPath::parse("M20 6 9 17l-5-5"), "Check").stroke_width(3.);
```

> Particle Morph sends single dots along other paths. The same shapes and times, but not every dot starts from the same place, cause not found.

## Popover

Gooey popover whose panel oozes out of the trigger through an SVG goo filter with a liquid neck that stretches and pinches, then crisp content fades in on top. The Morph variant reveals its full-size panel from the corner nearest the trigger on one synchronized spring clip. Click or hover trigger, controlled or uncontrolled.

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

## Preview Rail

Codex app-inspired navigation rail with compact ticks that form a hover pyramid and reveal a floating destination preview.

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

## Pull to Refresh

Native-feeling pull-to-refresh container with drag resistance, threshold feedback and async refresh handling.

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

## QR Code

A rounded-dot QR code on canvas that builds itself piece by piece. Dots and finder eyes fly in on curved paths, pop in behind a spreading ring, drop in behind a bar sweeping down, or rise as smoke and condense into place. Hiding plays the build backwards, and a press mid-build turns it around in place.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/qr-code.still.webp" width="640" alt="QR Code, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/qr-code.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/qr-code.webp) · `beui::qr_code` · feature `qr-code` · difference 0.25, at worst 0.54

```rust
use beui::{
    prelude::*,
    qr_code::{AnimatedQrCode, QrCodeVariant},
};
AnimatedQrCode::new("site", "https://beui.dev").variant(QrCodeVariant::Scan);
```

## Radio Group

Single-select choice control with a gliding layoutId indicator dot and spring press feedback.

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

## Range Slider

Slider with tick dots and a vertical-bar thumb that bounces as it lands on each step. Drag or keyboard, reduced-motion safe.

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

## Scroll Animation

Scroll-driven motion: a Lenis smooth-scroll provider and a reading-progress indicator that reads from it.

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

## Select

Composable select primitives whose panel unfolds out of the trigger on one spring and pulls away into its own pill, plus a Morph variant where the trigger grows into the panel via shared layout.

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

## Shader Background

Canvas shader backgrounds (mesh gradient, grain, warp, waves, voronoi, dot orbit and more) with a single typed variant prop. Reduced-motion freezes animated variants.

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

## Shared Layout Background

A pill that glides between hovered items via motion's shared layout, with blur enter/exit.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/shared-layout-bg.still.webp" width="640" alt="Shared Layout Background, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/shared-layout-bg.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/shared-layout-bg.webp) · `beui::shared_layout_bg` · feature `shared-layout-bg` · difference 0.02, at worst 0.03

```rust
use beui::{prelude::*, shared_layout_bg::SharedLayoutBg};
SharedLayoutBg::new("mail")
    .child(div().py_3().child(text("Inbox")))
    .child(div().py_3().child(text("Drafts")));
```

> Shared Layout Background's highlight goes back to the focused row when the pointer leaves. beUI leaves it on the last hovered row, though its comment says it keeps the keyboard position visible.

## Sortable List

Composable sortable list with group, item, drag handle, content and undo parts, plus a shared state hook. Spring layout, keyboard reordering, accessible position announcements, and controlled or uncontrolled items.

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

## Split-Flap

A split-flap display like an old departure board. Each tile turns its flaps forward through the alphabet in 3D until it reaches the next letter, one tile after another, with an optional click as flaps land.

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

## Switch

Toggle with a spring-driven thumb and press feedback.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/switch.still.webp" width="640" alt="Switch, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/switch.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/switch.webp) · `beui::switch` · feature `switch` · difference 0.11, at worst 0.12

```rust
use beui::{prelude::*, switch::Switch};
Switch::new("notifications")
    .label("Enable notifications")
    .default_checked(true)
    .on_change(|on, _, _| println!("notifications: {on}"));
```

## Table

Virtualized data table that stays smooth at 10k+ rows, with sortable headers, row selection, column resize and reorder, and a sticky header. Minimal, reduced-motion-safe motion.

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

## Tabs

Pill, segment or underline tabs with a spring layoutId indicator and optional icons.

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

## Text Animation

Animated text primitives for spring reveals, chromatic sweeps, shimmer loading states, letter-cascade swaps and character scrambles.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/text-animation.still.webp" width="640" alt="Text Animation, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/text-animation.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/text-animation.webp) · `beui::text_animation` · feature `text-animation` · difference 0.06, at worst 0.12

```rust
use beui::{prelude::*, text_animation::TextShimmer};
TextShimmer::new("status", "Loading projects…").type_sm();
```

## Theme Toggle

Theme toggle button that repaints the whole page through the View Transition API: a rectangle or circle clip-path reveal, or slats that open across the screen like a shutter.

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

## Tilt Card

3D perspective tilt on hover with cursor-tracked glare.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/tilt-card.still.webp" width="640" alt="Tilt Card, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/tilt-card.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/tilt-card.webp) · `beui::tilt_card` · feature `tilt-card` · difference 0.07, at worst 0.10

```rust
use beui::{prelude::*, tilt_card::TiltCard};
TiltCard::new("premium")
    .w(px(280.))
    .p_8()
    .child(text("Tilt me"));
```

## Timeline

A draggable timeline of dated events around a focused card.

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

## Tooltip

Composable hover, focus and tap tooltip with a subtle scale and fade, collision-aware side and alignment, an optional arrow, a pointer corridor onto hoverable content, one label at a time, keyboard-only focus reveal and optional cursor tracking.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/tooltip.still.webp" width="640" alt="Tooltip, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/tooltip.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/motion/tooltip.webp) · `beui::tooltip` · feature `tooltip` · difference 0.05, at worst 0.36

```rust
use beui::{prelude::*, tooltip::Tooltip};
let copy = div().child(lucide::COPY);
Tooltip::new("copy-tip").label("Copy").child(copy);
```

> A tooltip stays when its button is pressed by keyboard. In beUI, Enter on a button with whileTap counts as a tap and closes it, against its own comment.

## Wave Reveal

Carries one screen into the next with a colourful wave: the card pulls toward the pressed button, a wave leaves from it and bends the screen as it passes, and its colour lingers on the edges. Vertical, horizontal or center.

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

## Wheel Picker

iOS-style picker wheel: a 3D drum on native momentum scroll that snaps to the nearest notch, with wheel, drag and keyboard control. Composes side by side for date and time pickers, reduced-motion safe.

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
