# Using beui in an app

[README](../README.md) shows the smallest app. This is what comes after it. The
[index](components/README.md) lists all components by what they are for.

- [Values and handlers](#values-and-handlers)
- [Fields and errors](#fields-and-errors)
- [Layout and sizes](#layout-and-sizes)
- [Ids](#ids)
- [Theme](#theme)
- [Opening things from your code](#opening-things-from-your-code)
- [A chat that streams](#a-chat-that-streams)
- [Keyboard and focus](#keyboard-and-focus)
- [Accessibility](#accessibility)
- [Your own components](#your-own-components)
- [Several windows](#several-windows)
- [Tests](#tests)
- [When something is wrong](#when-something-is-wrong)

## Values and handlers

A component keeps its state itself, under its id. To keep it in your view, pass the value on every
render and change it in the handler. A component whose value you pass shows nothing else, so without the
handler it seems stuck.

| What it is | Pass it | Start from | Told by |
| --- | --- | --- | --- |
| The main value | `value` | `default_value` | `on_change` |
| Something that is on or off: Checkbox, Switch, Task Check | `checked` | `default_checked` | `on_change` |
| Something that opens | `open` | `default_open` | `on_open_change` |
| Anything else, such as `sort` | its name | `default_` and its name | `on_`, its name and `_change` |

`value` takes an `Option` where nothing can be selected, as in Select: `None` is not "uncontrolled" but
"nothing selected". Leave `value` out to have the component keep it.

What a handler gets decides how it reaches your view:

| The handler gets | For example | Write |
| --- | --- | --- |
| a reference: `&str`, `&SharedString`, `&ClickEvent`, `&[..]` | Input, Tabs, Select, Button | `cx.listener(\|this, value: &str, window, cx\| ..)` |
| a value: `bool`, numbers, small `Copy` types, `Option<..>` | Switch, Range Slider | `cx.processor(\|this, value: bool, window, cx\| ..)` |
| nothing, two values, or a reference in an `Option` | `on_select` in menus and sidebars, Prompt Input's `on_submit` and `on_stop`, Table's `on_sort_change` | a closure with `cx.weak_entity()` |

The type of the argument has to be written in the first two. The options on the
[component pages](components/README.md) name it for each handler.

```rust
use beui::{
    dropdown_menu::{DropdownMenu, MenuItem},
    input::Input,
    prelude::*,
    select::{Select, SelectItem},
    switch::Switch,
};
use gpui::{Context, Render};

#[derive(Default)]
struct Settings {
    name: SharedString,
    wifi: bool,
    size: Option<SharedString>,
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.weak_entity();
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                Input::new("name")
                    .label("Name")
                    .value(self.name.clone())
                    .on_change(cx.listener(|this, name: &str, _, cx| {
                        this.name = name.to_owned().into();
                        cx.notify();
                    })),
            )
            .child(
                Switch::new("wifi")
                    .label("Wi-Fi")
                    .checked(self.wifi)
                    .on_change(cx.processor(|this, on: bool, _, cx| {
                        this.wifi = on;
                        cx.notify();
                    })),
            )
            .child(
                Select::new("size")
                    .aria_label("Size")
                    .items(["Small", "Large"].map(SelectItem::new))
                    .value(self.size.clone())
                    .on_change(cx.listener(|this, size: &SharedString, _, cx| {
                        this.size = Some(size.clone());
                        cx.notify();
                    })),
            )
            .child(
                DropdownMenu::new("more")
                    .trigger(|trigger, _, _| {
                        trigger.attach(div().id("more")).child(text("More"))
                    })
                    .entry(MenuItem::new("reset").label("Reset").on_select(move |_, cx| {
                        view.update(cx, |this, cx| {
                            *this = Self::default();
                            cx.notify();
                        })
                        .ok();
                    })),
            )
    }
}
```

`cx.notify()` has your view drawn again. Without it the new value shows only when something else redraws.

A handler for work that takes time, such as `on_submit` of the sign up form, returns a
`Task<Result<(), E>>`, and the component shows progress until it is done. Return
`Task::ready(Ok::<_, ()>(()))` if there is nothing to wait for.

Some things start in a way you may not expect:

- Tabs without `value` or `default_value` has no tab selected and shows no panel.
- Streaming Response and File Diff are `Streaming` until you set their `status`, so a finished one lacks its buttons
  or keeps its spinner.
- Prediction Market, Multi-chain Swap and Bloom Menu show made-up data until you give them yours.
- Buttons for things that need a handler, such as "Deny" of Tool Approval or "Send" of Wallet Card, are there
  without one and do nothing.
- `labels(..)` replaces all texts. Start from the default ones: `TableLabels { .., ..Default::default() }`.

Charts take `f64`, and `Option<f64>` for a gap. `f32` and integers don't convert by themselves: the
compiler then says that `Option<f64>: From<f32>` isn't satisfied. Write `f64::from(value)`.

## Fields and errors

Input shows a message under the field as long as `error` has one. `reserve_error_line` keeps the line free
before that, so that the form doesn't jump, and `success` draws the green check:

```rust
use beui::{button::Button, input::Input, prelude::*};
use gpui::{Context, Render};

#[derive(Default)]
struct SignIn {
    email: SharedString,
    /// Set by the button, so that nobody is told off while still typing.
    checked: bool,
}

impl Render for SignIn {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let valid = self.email.contains('@');
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                Input::new("email")
                    .label("Email")
                    .value(self.email.clone())
                    .reserve_error_line(true)
                    .error((self.checked && !valid).then_some("Enter an email address"))
                    .success(self.checked && valid)
                    .on_change(cx.listener(|this, email: &str, _, cx| {
                        this.email = email.to_owned().into();
                        this.checked = false;
                        cx.notify();
                    })),
            )
            .child(Button::new("next").label("Next").on_click(cx.listener(|this, _, _, cx| {
                this.checked = true;
                cx.notify();
            })))
    }
}
```

Only fields for text show a message: Input, OTP Input and the sign up form. For a Checkbox, a Select or a
Password Reveal write the message yourself, in `theme.destructive`. A password with a label and an error is
an Input with `.masked(true)` and a button of your own as its `right_icon`.

To focus a field from code, to limit what it takes, or to read it at any time, keep a
[`Field`](components/motion.md#input) in your view and give it to the input with `.field(&self.email)`. Set
its text with `set_text`; `value` and `default_value` are for inputs without one.

## Layout and sizes

- The root view sets what everything in it inherits: `font_family(beui::font::SANS)`, the background and
  the text color. A component doesn't paint the page behind it.
- Most components take GPUI's style methods, such as `.w(px(240.))` or `.mt_4()`. They go to the outer
  box, unless the component's page says something else. Methods that end in `_style`, such as `box_style`,
  reach a part inside.
- **If a component has a size method of its own, use that.** `Table::new(..).h(px(220.))` compiles, but only
  the box around the rows gets smaller, and they run over its edge. `.height(px(220.))` is right. The same
  goes for the `height` of the chart plots, Bookshelf, Sparkline, Timeline and Cylinder Carousel, for the
  `max_height` of Code Block, File Diff, Todo List, Tool Result and Agent Activity, and for `gap` and
  `padding` of Message Scroller.
- On Button, Avatar, Card and a few others `size` picks one of their sizes, such as `ButtonSize::Sm`, and
  hides GPUI's `size(px(..))`. Use `.w(..)` and `.h(..)` for a size in pixels.
- Write text with `text("..")` from the prelude, not as a bare string. A bare string breaks its lines
  elsewhere and has no `tracking`, `truncate` or `tabular`.
- `text(..)` has no size, weight or color of its own. It takes them from the element around it:
  `div().type_lg().font_semibold().text_color(theme.muted_foreground).child(text("Sign up"))`. The sizes are
  Tailwind's, each with its line height: `type_xs`, `type_sm`, `type_base`, `type_lg`, `type_xl`, `type_2xl`,
  `type_3xl`, `type_4xl`.
- In a row, text shrinks as in CSS. Give it `.nowrap()`, or the box around it `.flex_none()`.
- What opens over the page, such as a dialog, a menu or the toasts, is placed in the window. It isn't cut
  by the box that it is written in.
- `overflow_hidden()` cuts square corners. For round ones use `effect(..).rounded(px(16.)).clip()`.

A whole app with a sidebar. The page goes into the inset, and the padding there too:

```rust
use beui::{animated_sidebar::*, interaction::browser_focus, prelude::*};
use gpui::{Context, Render};

struct Mail;

impl Render for Mail {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let inbox = AnimatedSidebarMenuButton::new("inbox", "Inbox")
            .icon(lucide::INBOX)
            .active(true)
            .on_select(|_, _| { /* show the inbox */ });
        let menu = AnimatedSidebarMenu::new("pages")
            .child(AnimatedSidebarMenuItem::new("inbox").child(inbox));
        let page = div()
            .id("page")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .child(text("Nothing new"));
        let app = AnimatedSidebarProvider::new("app")
            .size_full()
            .child(AnimatedSidebar::new().child(AnimatedSidebarContent::new().child(menu)))
            .child(
                AnimatedSidebarInset::new()
                    .h_full()
                    .min_h_0()
                    .p_6()
                    .gap_4()
                    .child(AnimatedSidebarTrigger::new("toggle").child(lucide::PANEL_LEFT))
                    .child(page),
            );
        let root = div()
            .size_full()
            .font_family(beui::font::SANS)
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(app);
        browser_focus(root, window, cx)
    }
}
```

By default the sidebar and the inset are at least as high as the window, and a longer page makes them
grow. `.h_full().min_h_0()` on the inset has the page scroll inside instead. Under a title bar of your
own, give the provider `.min_h_0()` too, and the sidebar `.panel_style(|panel| panel.h_full())`.

## Ids

An id is what state, clicks and hover are kept under. It has to be unique within the nearest element
around it that has an id itself. Two components in two plain `div()`s are not kept apart, so give the
rows of a list ids of their own: `div().id(("row", index))`.

Two components with the same id open, type and hover together. In a debug build GPUI stops the app
with "Duplicate a11y node id" once a screen reader is connected. Don't make an id from words alone if
the words can repeat.

Keep an id while the thing is the same, and use another one to start afresh: a form with a new id is
empty again.

## Theme

```rust
use beui::{Theme, prelude::*, theme_toggle::ThemeToggle};
use gpui::{Context, Subscription};

fn light() -> Theme {
    Theme {
        primary: rgb(0x4f46e5).into(),
        primary_foreground: rgb(0xffffff).into(),
        ..Theme::light()
    }
}

fn dark() -> Theme {
    Theme {
        primary: rgb(0x818cf8).into(),
        primary_foreground: rgb(0x0b0b16).into(),
        ..Theme::dark()
    }
}

/// Switches between your two themes.
fn toggle() -> impl IntoElement {
    ThemeToggle::new("theme").themes(light(), dark())
}

/// Whether the app is dark now.
fn is_dark(cx: &App) -> bool {
    cx.theme().dark
}

/// Goes along when the system changes. Keep what it returns in your view.
fn follow_system<V: 'static>(window: &mut Window, cx: &mut Context<V>) -> Subscription {
    cx.observe_window_appearance(window, |_, window, cx| {
        let system = Theme::for_appearance(window.appearance());
        if system.dark { dark().set(cx) } else { light().set(cx) }
    })
}
```

- The colors are `background` and `foreground`; `card`, `popover`, `primary`, `secondary`, `muted` and
  `accent`, each with its `.._foreground`; `destructive`, `success`, `warning`, `border`, `border_strong` and
  `ring`.
  Button has no variant for deleting: use `.bg(theme.destructive)`.
- Colors go in pairs. `primary_foreground` is the text on `primary`, and the same holds for `card`,
  `popover`, `secondary` and `accent`. `foreground` and `muted_foreground` are for text on `background`,
  `card` and `muted`. Change both of a pair, or text may become unreadable.
- `dark` says which kind of theme it is. Components that draw differently in the dark go by it, so start
  from `Theme::dark()` for a dark one.
- **Theme Toggle without `themes` switches to beUI's own two themes**, and your colors are gone.
- `beui::init` sets the theme once, from the system. It doesn't follow it by itself, as `follow_system`
  above does.
- `cx.theme()` is a reference into `cx`. Copy it first if you need `cx` again: `let theme = *cx.theme();`.
- `neon`, `input` and the `glass_*` colors are beUI's, but no component of this library draws with them.

## Opening things from your code

A menu, dialog, drawer or popover opens from what you pass to `trigger`, and needs no state in your app.
To open it from somewhere else, such as a menu item, keep it open yourself:

```rust
use beui::{center_morph_modal::CenterMorphModal, prelude::*};
use gpui::{Context, Render};

struct Page {
    asking: bool,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        CenterMorphModal::new("confirm")
            .aria_label("Leave without saving?")
            .open(self.asking)
            .on_open_change(cx.processor(|this, open: bool, _, cx| {
                this.asking = open;
                cx.notify();
            }))
            .content(|modal, _, _| {
                let modal = modal.clone();
                div()
                    .id("stay")
                    .on_click(move |_, window, cx| modal.close(window, cx))
                    .child(text("Stay"))
            })
    }
}
```

Leave it in the tree while it is closed. If you take it out, it disappears without its animation. What is in
it is drawn from your state until it is gone. If you empty that state as you close it, "Delete 3 rows?" turns
into "Delete 0 rows?" on its way out, so keep what it shows until the next time it opens.

## A chat that streams

Keep the messages in your view, change the last one from a task, and draw all of it on every change. Only
what is in view and has changed costs anything. Dropping the task stops the answer.

```rust,no_run
use beui::{
    message::{Message, MessageBubble, MessageContent, MessageFrom, MessageScroller},
    prelude::*,
    prompt_input::PromptInput,
    streaming_response::{StreamingResponse, StreamingResponseStatus},
};
use gpui::{Context, Render, Task};
use std::{rc::Rc, time::Duration};

#[derive(Clone)]
struct Said {
    from: MessageFrom,
    words: String,
    status: StreamingResponseStatus,
}

#[derive(Default)]
struct Chat {
    messages: Rc<Vec<Said>>,
    /// The answer that is being written. Dropping it stops it.
    answering: Option<Task<()>>,
}

impl Chat {
    fn ask(&mut self, prompt: &str, cx: &mut Context<Self>) {
        let messages = Rc::make_mut(&mut self.messages);
        messages.push(Said {
            from: MessageFrom::User,
            words: prompt.to_owned(),
            status: StreamingResponseStatus::Complete,
        });
        messages.push(Said {
            from: MessageFrom::Assistant,
            words: String::new(),
            status: StreamingResponseStatus::Streaming,
        });
        self.answering = Some(cx.spawn(async move |this, cx| {
            // Your model goes here: await its next piece of text instead of a timer.
            for piece in ["Start with ", "the smallest thing ", "that works."] {
                cx.background_executor().timer(Duration::from_millis(200)).await;
                this.update(cx, |this, cx| this.change(cx, |said| said.words += piece)).ok();
            }
            this.update(cx, |this, cx| this.finish(StreamingResponseStatus::Complete, cx)).ok();
        }));
        cx.notify();
    }

    fn change(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Said)) {
        if let Some(last) = Rc::make_mut(&mut self.messages).last_mut() {
            change(last);
            cx.notify();
        }
    }

    /// `Complete` at the end, and `Error` if it broke off or was stopped.
    fn finish(&mut self, status: StreamingResponseStatus, cx: &mut Context<Self>) {
        self.answering = None;
        self.change(cx, |said| said.status = status);
    }
}

impl Render for Chat {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (view, stop) = (cx.weak_entity(), cx.weak_entity());
        let messages = self.messages.clone();
        let answering = self.answering.is_some();
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                MessageScroller::new("messages")
                    .flex_1()
                    .min_h_0()
                    .gap(px(16.))
                    .padding(px(16.), px(16.))
                    // Has screen readers wait for the whole answer.
                    .busy(answering)
                    .messages(0..messages.len(), move |index, _, _| {
                        let Said { from, words, status } = messages[index].clone();
                        let content = MessageContent::new();
                        Message::new("message", from).child(match from {
                            MessageFrom::User => content.child(
                                MessageBubble::new("bubble").child(text(words).id("text")),
                            ),
                            MessageFrom::Assistant => content.child(
                                StreamingResponse::new("answer")
                                    .status(status)
                                    .copy_text(words.clone())
                                    .paragraph(words),
                            ),
                        })
                    }),
            )
            .child(
                PromptInput::new("prompt")
                    .loading(answering)
                    .on_submit(move |prompt, _, _, cx| {
                        view.update(cx, |this, cx| this.ask(prompt, cx)).ok();
                    })
                    .on_stop(move |_, cx| {
                        stop.update(cx, |this, cx| {
                            this.finish(StreamingResponseStatus::Error, cx);
                        })
                        .ok();
                    }),
            )
    }
}
```

`paragraph`, `list` and `code_block` take finished pieces: the library doesn't parse Markdown. If messages
can be loaded in front or removed, use ids of their own instead of `0..len`, because what a reader has
unfolded and the scroll position are kept by id.

`message` and `message_bubble` have the same `MessageBubble`: `message` exports it again. Use `message` for
rows with an avatar, a header or a footer, and `message_bubble` if a bubble is all you need.

## Keyboard and focus

- **GPUI doesn't move the focus with Tab.** Wrap your root view in `interaction::browser_focus(root, window,
  cx)`, as in the README. It handles Tab and Shift+Tab, and a press on empty space drops the focus. If your
  app has its own key bindings for Tab, call `interaction::move_focus` from them instead.
- Focus rings show only after a key, as in a browser. In your own element ask
  `interaction::focus_visible`.
- Dialogs, drawers and sheets keep Tab inside, close on Escape and give the focus back to what had it.
  Escape reaches only the topmost thing that is open.
- To focus a component from code, make a handle with `cx.focus_handle()`, keep it in your view, pass it to
  `track_focus` and call `window.focus(&handle, cx)`. For text fields, `Field` has the handle.
- `cx.notify()` in a focus or blur listener is lost, because GPUI is drawing then. Wrap it in
  `cx.defer_in(window, ..)`.

## Accessibility

Components tell assistive technology their role, name, state and changes. What is left to the app:

- Name what has no text to see: `aria_label` for an icon button, a dialog, a chart or a field without
  `label`. A Button isn't named by its children, only by `label` or `aria_label`.
- Text that stands on its own is only read with an id: `text("3 results").id("count")`. Add `.live()` to have
  it announced when it changes. Text in a button or a tab needs none.
- For your own elements, set `role` and `aria_label` from GPUI, and use `beui::AriaExt` for the rest:
  `aria_disabled`, `announce`, and `aria(|node| ..)`, of which only the last call counts. The roles `Status`
  and `Alert` announce nothing by themselves on macOS.
- Texts that only a screen reader hears are in the `*Labels` struct of a component, in English. Pass your
  own to translate them.
- With reduced motion set in the system, components fade or change at once. For your own animations ask
  `motion::reduced_motion(cx)`.

## Your own components

The tools the components are made of are public: `beui::{motion, interaction, overlay, field, vector, shadow,
icon, sound, color, format}`. The most used ones are in the prelude. Their documentation is in the source and
in `cargo doc -p beui --open`.

```rust
use beui::{Transform, motion::SPRING_PRESS, prelude::*, sounds};
use gpui::Role;

#[derive(IntoElement)]
struct Chip {
    id: ElementId,
    label: SharedString,
}

impl RenderOnce for Chip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        // Keeps the state below apart from that of other chips.
        window.with_id(self.id.clone(), |window| {
            let pointer = pointer("pointer", window, cx);
            let ground = if pointer.hovered { theme.muted } else { theme.card };
            let ground = animated("ground", ground, Transition::CSS, window, cx);
            let scale = if pointer.pressed { 0.95 } else { 1. };
            let scale = animated("scale", scale, SPRING_PRESS, window, cx);
            let chip = div()
                .id(self.id)
                .role(Role::Button)
                .aria_label(self.label.clone())
                .tab_index(0)
                .px_3()
                .py_1()
                .rounded_full()
                .type_sm()
                .bg(ground)
                .text_color(theme.foreground)
                .on_click(|_, _, cx| sounds::TAP.play(cx))
                .child(text(self.label));
            effect(pointer.track(chip)).transform(Transform::new().scale(scale))
        })
    }
}
```

- `animated(id, target, transition, ..)` returns the value for this frame and asks for the next one while it
  moves. Call it on every render, also when nothing moves. `animated_from` starts somewhere else the first
  time, `presence` keeps something in the tree while it leaves.
- `Transition::css` is for what a CSS transition would do, `Transition::spring` for the rest. beUI's own springs
  are constants, such as `SPRING_PRESS`.
- `effect(..)` draws its child as one layer. `transform` moves only the picture: clicks still go to the old
  place. Each effect costs a render pass while it does something, so put one around a list, not one around
  each row. Without `beui::application()` it draws the child as it is.
- `window.with_id` keeps state apart, not the ids of elements. Give the component's root its id too, as above.

On Windows and Linux the effects are drawn in front of everything that GPUI's window contains, so a native child window
in it, such as a WebView2, stays hidden behind them.

## Several windows

`beui::init` runs once, for all windows. The theme and the sound settings are the app's: setting them changes
every window. Each window needs its own root with `browser_focus`, and its own `Toaster` and `confetti_layer()`
if it shows toasts and confetti.

A toast goes to the window in front. To send it to a certain one, name its toaster:
`Toaster::new("toasts").name("main")` and `Toast::success("Saved").toaster("main").show(cx)`.

## Tests

GPUI can run views without a screen. Turn on its test support for tests:

```toml
[dev-dependencies]
gpui = { version = "=0.3.0", features = ["test-support"] }
```

```rust,test_harness
use beui::{prelude::*, switch::Switch};
use gpui::{Context, Modifiers, Render, TestAppContext};

#[derive(Default)]
struct Settings {
    wifi: bool,
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let switch = Switch::new("wifi")
            .aria_label("Wi-Fi")
            .checked(self.wifi)
            .on_change(cx.processor(|this, on: bool, _, cx| {
                this.wifi = on;
                cx.notify();
            }));
        // The name under which the test finds it.
        div().child(div().debug_selector(|| "wifi".into()).w_10().child(switch))
    }
}

#[gpui::test]
fn a_press_turns_it_on(cx: &mut TestAppContext) {
    cx.update(|cx| {
        beui::init(cx);
        // Nothing travels, but things still fade. Leave this out to test an animation.
        cx.set_reduce_motion(true);
    });
    let (settings, cx) = cx.add_window_view(|_, _| Settings::default());
    let place = cx.debug_bounds("wifi").unwrap().center();
    cx.simulate_click(place, Modifiers::default());
    assert!(settings.read_with(cx, |settings, _| settings.wifi));
}
```

- Time stands still in a test. Something that just opened, and the message under a field, only shows after
  some frames. To go on by one, call `cx.executor().advance_clock(Duration::from_millis(16))`,
  then `cx.update(|window, cx| window.simulate_next_frame(cx))` and `cx.run_until_parked()`.
- `beui::env::pin` fixes the date and the random numbers that components use.
- `cx.simulate_accessibility_activation()` connects a screen reader. A debug build then stops at ids that
  are used twice, and `window.debug_a11y_tree_json()` has what the reader finds.

A test can also take a picture, effects included, without opening a window. On Linux that needs a Vulkan driver,
such as Ubuntu's `mesa-vulkan-drivers` where there is no graphics card. It takes one more line under
`[dev-dependencies]`:

```toml
beui-enhance = { git = "https://github.com/HenryXiaoYang/beui-for-gpui", features = ["test-support"] }
```

```rust,no_run
use beui::{button::Button, prelude::*};
use gpui::{Context, Render};
use std::sync::Arc;

struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        div().size_full().p_6().bg(theme.background).child(Button::new("save").label("Save"))
    }
}

# fn main() -> Result<(), Box<dyn std::error::Error>> {
let mut cx = beui_enhance::headless_app(Arc::new(()));
cx.update(beui::init);
let window = cx.open_window(size(px(320.), px(200.)), |_, cx| cx.new(|_| Page))?;
let picture = cx.capture_screenshot(window.into())?;
picture.save("page.png")?;
# Ok(())
# }
```

## When something is wrong

| What you see | Why |
| --- | --- |
| Panic "call beui::init(cx) before showing beUI components" | `beui::init(cx)` has to run before a window opens, in tests too. |
| No blur, shadows, focus rings or slider tracks, and nothing scales when pressed | The app was started with GPUI's own `application()`. Use `beui::application()`. On Linux it can also be that the graphics driver can't draw them, which the log tells. |
| Tab does nothing | The root view isn't wrapped in `interaction::browser_focus`. |
| A toast never shows | No `Toaster` in the root view, or one with another `name`. The toast waits for one. |
| "confetti needs a confetti_layer()" in the terminal | Put a `confetti_layer()` in the root view. |
| Two components open, hover or type together, or "Duplicate a11y node id" | They have the same id. See [Ids](#ids). |
| A switch, tab or field doesn't change | You pass `value`, `checked` or `open`, and don't change it in the handler, or `cx.notify()` is missing. |
| "the parts of an animated sidebar go inside an AnimatedSidebarProvider", or another panic about parts | The parts of a sidebar or a chart, such as `LineChartPlot`, only work inside it. |
| "cannot update .. while it is already being updated" | A handler updates a view that is being updated. Use the `this` of `cx.listener`, or put the work in `cx.defer`. |
| Text in the wrong font | The root view has no `.font_family(beui::font::SANS)`. |
| "unresolved import" for a component | With `default-features = false` each one needs its feature. |
| A type error with the same GPUI type on both sides, such as `App` and `App` | Two versions of GPUI in the tree. It has to be `gpui = "=0.3.0"`; `cargo tree -d` shows who brings the other. |
| "expected `Fn(bool, ..)` signature" at `cx.listener` | The handler gets a value: use `cx.processor`. Borrowing the argument, as the compiler suggests, doesn't help. |
| No sound | The feature `audio` is off, `SoundSettings` has it off, or the component needs `.sound(true)`. |
