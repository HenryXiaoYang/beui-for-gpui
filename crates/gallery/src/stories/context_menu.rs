use beui::{Transform, context_menu::*, interaction::focus_visible, prelude::*};
use gpui::Entity;

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let message = window.use_keyed_state("message", cx, |_, _| None::<SharedString>);
    let offline = window.use_keyed_state("offline", cx, |_, _| false);
    let say = |words: &'static str| {
        let message = message.clone();
        move |_: &mut Window, cx: &mut App| message.write(cx, Some(words.into()))
    };

    let menu = ContextMenu::new("folder")
        .aria_label("Folder actions")
        .w(px(240.))
        .trigger({
            let message = message.clone();
            move |trigger, window, cx| folder(trigger, &message, window, cx)
        })
        .entry(MenuLabel::new("Project files"))
        .entry(
            MenuItem::new("open")
                .icon(lucide::EYE)
                .label("Open")
                .shortcut("↵")
                .on_select(say("Folder opened")),
        )
        .entry(
            MenuItem::new("rename")
                .icon(lucide::PENCIL)
                .label("Rename")
                .shortcut("R")
                .on_select(say("Ready to rename")),
        )
        .entry(
            MenuItem::new("duplicate")
                .icon(lucide::COPY)
                .label("Duplicate")
                .shortcut("⌘D")
                .on_select(say("Folder duplicated")),
        )
        .entry(
            MenuItem::new("download")
                .icon(lucide::DOWNLOAD)
                .label("Download")
                .on_select(say("Download started")),
        )
        .entry(MenuSeparator::new())
        .entry(
            MenuCheckboxItem::new("offline", *offline.read(cx))
                .icon(lucide::CLOUD_OFF)
                .label("Keep offline")
                .close_on_select(false)
                .on_change({
                    let message = message.clone();
                    move |checked, _, cx| {
                        offline.write(cx, checked);
                        let words = if checked {
                            "Available offline"
                        } else {
                            "Online only"
                        };
                        message.write(cx, Some(words.into()));
                    }
                }),
        )
        .entry(MenuSeparator::new())
        .entry(
            MenuItem::new("trash")
                .tone(MenuTone::Destructive)
                .icon(lucide::TRASH_2)
                .label("Move to trash")
                .shortcut("⌘⌫")
                .on_select(say("Moved to trash")),
        );
    div()
        .flex()
        .min_h(px(360.))
        .w_full()
        .items_center()
        .justify_center()
        .child(menu)
        .into_any_element()
}

fn folder(
    trigger: &MenuTrigger,
    message: &Entity<Option<SharedString>>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let paint = |light: u32, dark: u32| rgb(if theme.dark { dark } else { light });
    let pointer = pointer("pointer", window, cx);
    let scale = if pointer.pressed { 0.98 } else { 1. };
    let scale = animated("scale", scale, Transition::CSS, window, cx);
    let ringed = focus_visible("ring", &trigger.focus_handle, window, cx);
    let line = if theme.dark {
        gpui::white()
    } else {
        gpui::black()
    };
    let shade = shadow(0., 14., 24., -16., alpha(rgb(0x5a3a08), 0.75));
    let art = div()
        .relative()
        .h_24()
        .w_32()
        .when(ringed, |this| {
            let rings = [
                ring(4., theme.background),
                ring(6., alpha(theme.foreground, 0.2)),
            ];
            this.child(box_shadow(px(16.), rings))
        })
        .child(
            div()
                .absolute()
                .left_1()
                .top_1()
                .h_7()
                .w(px(56.))
                .rounded_t(px(10.))
                .bg(paint(0xd4a84f, 0xa77d2f)),
        )
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .top_5()
                .rounded(px(14.))
                .bg(paint(0xe7bb61, 0xbd8d36))
                .child(box_shadow(px(14.), [shade])),
        )
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .top_9()
                .rounded(px(14.))
                .bg(paint(0xefc86f, 0xcb9a41)),
        )
        .child(
            div()
                .absolute()
                .left_5()
                .right_5()
                .bottom_4()
                .h(px(1.))
                .bg(alpha(line, 0.1)),
        );
    let button = div()
        .id("button")
        .aria_label("Right click on me")
        .flex()
        .flex_col()
        .items_center()
        .cursor_pointer()
        .child(effect(art).transform(Transform::new().scale(scale)))
        .child(
            div()
                .mt_4()
                .type_sm()
                .medium()
                .child(text("Right click on me")),
        )
        .child(
            div()
                .mt_1()
                .h_4()
                .child(status(message.read(cx).clone(), window, cx)),
        );
    pointer.track(trigger.attach(button))
}

/// The line under the folder. One message leaves before the next comes in.
fn status(message: Option<SharedString>, window: &mut Window, cx: &mut App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let state = window.use_keyed_state("shown", cx, |_, _| (message.clone(), 0usize));
    let (shown, turn) = state.read(cx).clone();
    let leaving = shown != message;
    let mut line = None;
    if let Some(shown) = shown {
        let reduce = motion::reduced_motion(cx);
        // Opacity, shift and blur.
        let (from, away) = ([0., 3., 2.], [0., -2., 2.]);
        let target = if leaving { away } else { [1., 0., 0.] };
        let transition = if reduce {
            Transition::tween(0.1, Ease::CSS_OUT)
        } else {
            motion::SPRING_SWAP
        };
        let now = animated_from(("line", turn), from, target, transition, window, cx);
        if now != away {
            let [opacity, y, blur] = now;
            let content = div()
                .flex()
                .items_center()
                .gap_1()
                .type_ratio(11.)
                .text_color(muted)
                .child(lucide::CHECK.size_3().text_color(cx.theme().success))
                .child(text(shown).nowrap());
            let content = effect(content).opacity(opacity);
            line = Some(if reduce {
                content
            } else {
                content
                    .transform(Transform::new().translate(0., y))
                    .blur(blur.max(0.))
            });
        }
    }
    if let Some(line) = line {
        return line.into_any_element();
    }
    if leaving {
        state.update(cx, |state, _| *state = (message.clone(), turn + 1));
        return status(message, window, cx);
    }
    // Set in a line of 16px text, on whose baseline it stands.
    div()
        .type_px(11., 28.)
        .text_color(muted)
        .child(text("or long-press · Shift + F10").nowrap())
        .into_any_element()
}
