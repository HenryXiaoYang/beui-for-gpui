use beui::{
    interaction::focus_visible,
    palette,
    prelude::*,
    tabs::{Tab, Tabs},
    text::tracking,
    wave_reveal::{WaveReveal, WaveRevealType},
};

const TYPES: [(&str, &str, WaveRevealType); 3] = [
    ("vertical", "Vertical", WaveRevealType::Vertical),
    ("center", "Center", WaveRevealType::Center),
    ("horizontal", "Horizontal", WaveRevealType::Horizontal),
];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let kind = window.use_keyed_state("kind", cx, |_, _| SharedString::from("vertical"));
    let upgraded = window.use_keyed_state("upgraded", cx, |_, _| false);
    let (selected, revealed) = (kind.read(cx).clone(), *upgraded.read(cx));
    let mut tabs = Tabs::new("types")
        .value(selected.clone())
        .aria_label("Wave type")
        .on_change(move |value, _, cx| kind.write(cx, value.clone()));
    for (value, label, _) in TYPES {
        tabs = tabs.tab(Tab::new(value, label).type_xs());
    }
    let kind = TYPES
        .iter()
        .find(|(value, ..)| *value == selected.as_ref())
        .map_or(WaveRevealType::Vertical, |(.., kind)| *kind);
    let (upgrade, done) = (upgraded.clone(), upgraded);
    let offer = Screen {
        done: false,
        icon: lucide::CROWN.size_5(),
        eyebrow: "Upgrade to",
        rows: [
            ("Projects", "Unlimited"),
            ("Billing", "Monthly"),
            ("Card", "Visa ·· 4242"),
        ],
        action: "Upgrade",
    };
    let receipt = Screen {
        done: true,
        icon: lucide::CHECK.size_5().stroke_width(2.5),
        eyebrow: "You're now on",
        rows: [
            ("Projects", "Unlimited"),
            ("Started", "Today"),
            ("Next bill", "Dec 25"),
        ],
        action: "Done",
    };
    let offer = offer.render(window, cx, move |cx| upgrade.write(cx, true));
    let receipt = receipt.render(window, cx, move |cx| done.write(cx, false));
    div()
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .gap_5()
        .child(
            WaveReveal::new("wave")
                .kind(kind)
                .revealed(revealed)
                .w_full()
                .max_w(px(304.))
                .rounded_2xl()
                .border_1()
                .border_color(cx.theme().border)
                .child(offer)
                .revealed_content(receipt),
        )
        .child(tabs)
        .into_any_element()
}

struct Screen {
    done: bool,
    icon: beui::icon::IconElement,
    eyebrow: &'static str,
    rows: [(&'static str, &'static str); 3],
    action: &'static str,
}

impl Screen {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
        on_action: impl Fn(&mut App) + 'static,
    ) -> AnyElement {
        let theme = *cx.theme();
        let muted = theme.muted_foreground;
        let (badge, ink) = if self.done {
            (palette::EMERALD_500.into(), gpui::white())
        } else {
            (alpha(theme.foreground, 0.1), theme.foreground)
        };
        let rows = self.rows.into_iter().enumerate().map(|(index, row)| {
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .px_3()
                .py_2p5()
                .when(index > 0, |this| {
                    this.border_t_1().border_color(theme.border)
                })
                .child(div().text_color(muted).child(text(row.0)))
                .child(div().medium().child(text(row.1).tabular()))
        });
        div()
            .flex()
            .flex_col()
            .gap_5()
            .p_5()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .pt_2()
                    .text_center()
                    .child(
                        div()
                            .size_12()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(badge)
                            .child(self.icon.text_color(ink)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().type_xs().text_color(muted).child(text(self.eyebrow)))
                            .child(div().type_base().medium().child(text("Pro plan"))),
                    )
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap_1()
                            .child(
                                div()
                                    .type_3xl()
                                    .semibold()
                                    .child(text("$12").tracking(tracking::TIGHT).tabular()),
                            )
                            .child(
                                div()
                                    .type_sm()
                                    // GPUI knows no baseline of our text and lines up its box.
                                    .relative()
                                    .top(px(-2.))
                                    .text_color(muted)
                                    .child(text("/ month")),
                            ),
                    ),
            )
            .child(
                div()
                    .rounded_xl()
                    .border_1()
                    .border_color(theme.border)
                    .type_sm()
                    .children(rows),
            )
            .child(button(self.done, self.action, window, cx, on_action))
            .into_any_element()
    }
}

fn button(
    done: bool,
    label: &'static str,
    window: &mut Window,
    cx: &mut App,
    on_click: impl Fn(&mut App) + 'static,
) -> AnyElement {
    let theme = *cx.theme();
    window.with_id(label, |window| {
        let pointer = pointer("pointer", window, cx);
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx).clone().tab_stop(true);
        let ringed = focus_visible("ring", &focus, window, cx);
        let background = match (done, pointer.hovered) {
            (true, true) => alpha(theme.foreground, 0.05),
            (true, false) => gpui::transparent_black(),
            (false, true) => alpha(theme.primary, 0.9),
            (false, false) => theme.primary,
        };
        let background = animated("background", background, Transition::CSS, window, cx);
        let pressed = pointer.pressed && !motion::reduced_motion(cx);
        let scale = if pressed { 0.97 } else { 1. };
        let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);
        let button = div()
            .id(label)
            .relative()
            .track_focus(&focus)
            .role(gpui::Role::Button)
            .aria_label(label)
            .h_10()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .type_sm()
            .medium()
            .bg(background)
            .map(|this| {
                if done {
                    this.border_1().border_color(theme.border)
                } else {
                    this.text_color(theme.primary_foreground)
                }
            })
            .when(ringed, |this| {
                let rings = [ring(2., theme.card), ring(4., theme.ring)];
                let border = if done { 1. } else { 0. };
                this.child(box_shadow(px(20.), rings).border(border))
            })
            .child(text(label))
            .on_click(move |_, _, cx| on_click(cx));
        effect(pointer.track(button))
            .transform(beui::Transform::new().scale(scale))
            .into_any_element()
    })
}
