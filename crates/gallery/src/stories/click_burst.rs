use beui::{
    Transform,
    click_burst::{BurstOrigin, ClickBurst},
    interaction::focus_visible,
    palette::EMERALD_500,
    prelude::*,
    vector::{Placement, Stroke, SvgPath, drawing},
};

/// The fill swells out from the centre, and the check draws in as it lands.
const FILL: Transition = Transition::tween(0.24, Ease::OUT);
const CHECK_IN: Transition = Transition::tween(0.26, Ease::OUT).delay(0.08);
const OUT: Transition = Transition::tween(0.14, Ease::OUT);

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let done = *window.use_keyed_state("done", cx, |_, _| false).read(cx);
    let focus = window.use_keyed_state("plain-focus", cx, |_, cx| cx.focus_handle());
    let focus = focus.read(cx).clone();
    // Bursts when it is ticked, not when it is unticked.
    let burst = ClickBurst::new("burst")
        .disabled(done)
        .origin(BurstOrigin::Center)
        .count(14)
        .spread(44.)
        .child(tick(window, cx));
    let preview = div()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .child(burst)
        .child(
            div()
                .type_xs()
                .text_color(theme.muted_foreground)
                .child(text(if done {
                    "Click to undo"
                } else {
                    "Click to tick"
                })),
        );
    // What the preview doesn't show.
    let plain = div()
        .id("plain")
        .h_10()
        .w_16()
        .rounded(px(10.))
        .bg(theme.muted)
        .track_focus(&focus.tab_stop(true))
        .on_click(|_, _, _| {});
    let variant = div()
        .absolute()
        .left_2()
        .top(px(160.))
        .child(ClickBurst::new("pointer").child(plain));
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(preview)
        .child(variant)
        .into_any_element()
}

fn tick(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let reduce = motion::reduced_motion(cx);
    let state = window.use_keyed_state("done", cx, |_, _| false);
    let done = *state.read(cx);
    let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
    let focus = focus.read(cx).clone().tab_stop(true);
    let ringed = focus_visible("ringed", &focus, window, cx);
    let pointer = pointer("pointer", window, cx);
    let pressed = pointer.pressed && !reduce;
    let scale = if pressed { 0.92 } else { 1. };
    let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);
    let border: Hsla = match (done, pointer.hovered) {
        (true, _) => EMERALD_500.into(),
        (_, true) => theme.border_strong,
        _ => theme.border,
    };
    let border = animated(
        "border",
        border,
        Transition::css(0.2, Ease::TAILWIND),
        window,
        cx,
    );
    let (on, fill) = if done { (1., FILL) } else { (0., OUT) };
    let shown = animated("shown", on, fill, window, cx);
    let size = if reduce { 1. } else { 0.5 + 0.5 * on };
    let size = animated("size", size, fill, window, cx);
    let (start, draw) = if done && !reduce {
        (0., CHECK_IN)
    } else {
        (1., Transition::NONE)
    };
    let drawn = animated_from(("check", usize::from(done)), start, 1., draw, window, cx);
    let color = if done {
        gpui::white()
    } else {
        theme.muted_foreground
    };
    let check = drawing(move |bounds, window, _| {
        SvgPath::parse("M5 12.5l4.5 4.5L19 7.5").stroke(
            // Round ends show as a dot before the line starts.
            Stroke::round(2.4).trim(0., drawn.max(0.001)),
            Placement::fit(bounds, 24., 24.),
            color,
            window,
        );
    });
    let button = div()
        .id("tick")
        .relative()
        .size(px(56.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(border)
        .role(gpui::Role::Button)
        .aria_label("Done")
        .aria_toggled(done.into())
        .when(ringed, |this| {
            let rings = [ring(2., theme.background), ring(4., theme.ring)];
            this.child(box_shadow(px(28.), rings).border(1.))
        })
        .child(
            div().cover().child(
                effect(div().size_full().rounded_full().bg(EMERALD_500))
                    .opacity(shown)
                    .transform(Transform::new().scale(size)),
            ),
        )
        .child(check.size_6());
    let button = pointer
        .track(button)
        .track_focus(&focus)
        .cursor_pointer()
        .on_click(move |_, _, cx| state.write(cx, !done));
    effect(button)
        .transform(Transform::new().scale(scale))
        .into_any_element()
}
