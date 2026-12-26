use beui::{
    Transform,
    interaction::focus_visible,
    morphing_modal::{ModalPlacement, MorphingModal},
    prelude::*,
};
use gpui::{Div, Entity, Hsla, Stateful, relative};

type View = Entity<Option<SharedString>>;
type Go = Box<dyn Fn(&gpui::ClickEvent, &mut Window, &mut App)>;

/// Shows another view when clicked.
fn go(view: &View, to: Option<&'static str>) -> Go {
    let view = view.clone();
    Box::new(move |_, _, cx| {
        view.update(cx, |view, cx| {
            *view = to.map(Into::into);
            cx.notify();
        })
    })
}

/// A button with beUI's `press` class and Chrome's own focus ring.
fn press(
    id: &'static str,
    label: impl Into<SharedString>,
    go: Go,
    window: &mut Window,
    cx: &mut App,
    style: impl FnOnce(Stateful<Div>, bool) -> Stateful<Div>,
) -> beui::Effect {
    button(id, label, true, go, window, cx, style)
}

fn button(
    id: &'static str,
    label: impl Into<SharedString>,
    shrinks: bool,
    go: Go,
    window: &mut Window,
    cx: &mut App,
    style: impl FnOnce(Stateful<Div>, bool) -> Stateful<Div>,
) -> beui::Effect {
    let (scale, button) = window.with_id(id, |window| {
        let pointer = pointer("pointer", window, cx);
        let target = if shrinks && pointer.pressed { 0.97 } else { 1. };
        let scale = animated(
            "press",
            target,
            Transition::css(0.12, Ease::OUT),
            window,
            cx,
        );
        let focus = window
            .use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
            .read(cx)
            .clone();
        let ringed = focus_visible("focus-visible", &focus, window, cx);
        let button = pointer
            .track(div().id(id).track_focus(&focus))
            .relative()
            .flex()
            .items_center()
            .rounded_full()
            .cursor_pointer()
            .role(gpui::Role::Button)
            .aria_label(label)
            .on_click(go);
        let button = style(button, pointer.hovered);
        let ring = |outset: f32| div().absolute().inset(px(-outset - 1.)).rounded_full();
        let button = button.when(ringed, |this| {
            this.child(ring(1.).border_1().border_color(gpui::white()))
                .child(ring(0.).border_2().border_color(rgb(0x005fcc)))
        });
        (scale, button)
    });
    effect(button).transform(Transform::new().scale(scale))
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let view: View = window.use_keyed_state("view", cx, |_, _| None);
    let current = view.read(cx).clone();
    let label = match current.as_deref() {
        Some("private-key") => "Private Key",
        Some("recovery") => "Recovery Phrase",
        _ => "Options",
    };
    let trigger = "Open wallet options";
    let open = go(&view, Some("options"));
    let trigger = press(trigger, trigger, open, window, cx, |this, hovered| {
        this.h_10()
            .border_1()
            .border_color(if hovered {
                theme.border_strong
            } else {
                theme.border
            })
            .bg(theme.card)
            .px_5()
            .type_sm()
            .medium()
            .child(text(trigger).nowrap())
    });
    let content = view.clone();
    let modal = MorphingModal::new("modal", move |shown, window, cx| match shown.as_ref() {
        "private-key" => private_key(&content, window, cx),
        "recovery" => recovery(&content, window, cx),
        _ => options(&content, window, cx),
    })
    .view_id(current)
    .aria_label(label)
    .on_close(move |_, cx| {
        view.update(cx, |view, cx| {
            *view = None;
            cx.notify();
        })
    });
    let preview = div()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .child(trigger)
        .child(
            div()
                .type_xs()
                .text_color(theme.muted_foreground)
                .child(text(
                    "Click a row. The modal morphs height to match new content.",
                )),
        )
        .child(modal);
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(preview)
        .child(centered(window, cx))
        .into_any_element()
}

/// The placement that the preview doesn't show.
fn centered(window: &mut Window, cx: &mut App) -> Div {
    let muted = cx.theme().muted_foreground;
    let view: View = window.use_keyed_state("center-view", cx, |_, _| None);
    let (open, fill) = (go(&view, Some("note")), cx.theme().muted);
    let trigger = button("center", "Center", false, open, window, cx, |this, _| {
        this.h_10().bg(fill).px_5().type_sm().child(text("Center"))
    });
    let modal = MorphingModal::new("center-modal", move |_, _, _| {
        let body = text("Nothing in here takes the focus.");
        div()
            .child(heading("In the middle", 0.).type_base())
            .child(div().mt_2().type_sm().text_color(muted).child(body))
            .into_any_element()
    })
    .view_id(view.read(cx).clone())
    .aria_label("In the middle")
    .placement(ModalPlacement::Center)
    .on_close(move |_, cx| {
        view.update(cx, |view, cx| {
            *view = None;
            cx.notify();
        })
    });
    div()
        .absolute()
        .top_4()
        .left_4()
        .child(trigger)
        .child(modal)
}

fn heading(words: &'static str, tracking: f32) -> Div {
    div()
        .font_family(beui::font::DISPLAY)
        .medium()
        .child(text(words).tracking(tracking).nowrap())
}

fn close(label: &'static str, go: Go, window: &mut Window, cx: &mut App) -> beui::Effect {
    let theme = *cx.theme();
    button("close", label, false, go, window, cx, |this, hovered| {
        this.size_7()
            .justify_center()
            .text_color(theme.muted_foreground)
            .when(hovered, |this| this.bg(alpha(theme.foreground, 0.06)))
            .child(text("✕"))
    })
}

fn row(
    icon: Icon,
    label: &'static str,
    destructive: bool,
    go: Go,
    window: &mut Window,
    cx: &mut App,
) -> beui::Effect {
    let theme = *cx.theme();
    let (color, rest, hover): (Hsla, _, _) = if destructive {
        (theme.destructive, 0.1, 0.15)
    } else {
        (theme.foreground, 0.04, 0.08)
    };
    press(label, label, go, window, cx, |this, hovered| {
        this.w_full()
            .gap_3()
            .px_4()
            .py_3()
            .type_sm()
            .medium()
            .text_color(color)
            .bg(alpha(color, if hovered { hover } else { rest }))
            .child(icon.size_4())
            .child(text(label).nowrap())
    })
}

fn options(view: &View, window: &mut Window, cx: &mut App) -> AnyElement {
    let title = heading("Options", 0.).type_base();
    let close = close("Close", go(view, None), window, cx);
    let to = |id| go(view, Some(id));
    let rows = [
        row(
            lucide::LOCK,
            "View Private Key",
            false,
            to("private-key"),
            window,
            cx,
        ),
        row(
            lucide::SCROLL_TEXT,
            "View Recovery Phrase",
            false,
            to("recovery"),
            window,
            cx,
        ),
        row(
            lucide::TRASH_2,
            "Remove Wallet",
            true,
            go(view, None),
            window,
            cx,
        ),
    ];
    div()
        .child(
            div()
                .mb_4()
                .flex()
                .items_center()
                .justify_between()
                .child(title)
                .child(close),
        )
        .child(div().flex().flex_col().gap_2().children(rows))
        .into_any_element()
}

/// What the two other views start with.
fn intro(
    icon: Icon,
    title: &'static str,
    body: &'static str,
    view: &View,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let theme = *cx.theme();
    let title = heading(title, -0.025).type_xl();
    let close = close("Back", go(view, Some("options")), window, cx);
    div()
        .child(
            div()
                .mb_3()
                .flex()
                .items_start()
                .justify_between()
                .child(icon.size_5())
                .child(close),
        )
        .child(title)
        .child(
            div()
                .mt_2()
                .type_sm()
                .text_color(theme.muted_foreground)
                .child(text(body)),
        )
}

fn private_key(view: &View, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let body = "Your Private Key is the key used to back up your wallet. Keep it secret and secure at all times.";
    let point = |icon: Icon, label: &'static str| {
        div()
            .flex()
            .items_center()
            .gap_2p5()
            .child(icon.size_4())
            .child(text(label))
    };
    let back = || go(view, Some("options"));
    let cancel = press("cancel", "Cancel", back(), window, cx, |this, _| {
        this.h_10()
            .flex_1()
            .justify_center()
            .bg(alpha(theme.foreground, 0.06))
            .type_sm()
            .medium()
            .child(text("Cancel"))
    });
    let reveal = press("reveal", "Reveal", back(), window, cx, |this, _| {
        this.h_10()
            .flex_1()
            .justify_center()
            .gap_2()
            .bg(theme.primary)
            .text_color(theme.primary_foreground)
            .type_sm()
            .medium()
            .child(lucide::SCAN_FACE.size_4())
            .child(text("Reveal"))
    });
    intro(lucide::LOCK, "Private Key", body, view, window, cx)
        .child(div().my_4().h(px(1.)).bg(theme.border))
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2p5()
                .type_sm()
                .text_color(theme.muted_foreground)
                .child(point(lucide::SHIELD_CHECK, "Keep your private key safe"))
                .child(point(
                    lucide::SCROLL_TEXT,
                    "Don't share it with anyone else",
                ))
                .child(point(lucide::BAN, "If you lose it, we can't recover it")),
        )
        .child(div().mt_5().flex().gap_2().child(cancel).child(reveal))
        .into_any_element()
}

fn recovery(view: &View, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let body = "12 words you can use to restore your wallet on any device. Write them down somewhere safe.";
    let words = [
        "mountain", "river", "candle", "harbor", "amber", "violet", "spring", "ocean", "marble",
        "thunder", "willow", "crystal",
    ];
    let back = go(view, Some("options"));
    let done = press("done", "Done", back, window, cx, |this, _| {
        this.mt_5()
            .h_10()
            .w(relative(1.))
            .justify_center()
            .bg(theme.primary)
            .text_color(theme.primary_foreground)
            .type_sm()
            .medium()
            .child(text("Done"))
    });
    intro(
        lucide::SCROLL_TEXT,
        "Recovery Phrase",
        body,
        view,
        window,
        cx,
    )
    .child(
        div()
            .mt_4()
            .grid()
            .grid_cols(3)
            .gap_2()
            .children(words.into_iter().enumerate().map(|(nth, word)| {
                div()
                    .flex()
                    .rounded_full()
                    .border_1()
                    .border_color(theme.border)
                    .bg(alpha(theme.background, 0.4))
                    .px_2()
                    .py_1p5()
                    .type_xs()
                    .child(
                        div()
                            .mr_1()
                            .text_color(theme.muted_foreground)
                            .child(text(format!("{}.", nth + 1)).nowrap()),
                    )
                    .child(text(word).nowrap())
            })),
    )
    .child(done)
    .into_any_element()
}
