use beui::{
    back_to_top::{BackToTop, BackToTopHandle},
    prelude::*,
};
use gpui::ScrollHandle;

#[derive(Default)]
struct Demo {
    scroll: ScrollHandle,
    button: BackToTopHandle,
    /// Whether the next step is back up.
    up: bool,
    /// Where a scroll to the bottom started, and when.
    down: Option<(f32, f64)>,
}

/// Scrolls to the bottom, then presses the button.
fn step(tick: bool, demo: &gpui::Entity<Demo>, window: &mut Window, cx: &mut App) {
    let now = motion::now(cx);
    let press = demo.update(cx, |demo, _| {
        let offset = demo.scroll.offset();
        let mut press = None;
        if tick && demo.up {
            press = Some(demo.button.clone());
        } else if tick {
            demo.down = Some((f32::from(-offset.y), now));
        }
        demo.up ^= tick;
        if let Some((from, since)) = demo.down {
            let way = f32::from(demo.scroll.max_offset().y) - from;
            // As long as Chromium's own smooth scrolling takes.
            let t = (now - since) as f32 / (way.max(1.).sqrt() / 60.);
            let y = from + way * Ease(0.4, 0., 0., 1.).at(t);
            demo.scroll.set_offset(point(offset.x, px(-y)));
            if t >= 1. {
                demo.down = None;
            }
            window.request_animation_frame();
        }
        press
    });
    if let Some(press) = press {
        press.press(window, cx);
    }
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let demo = window.use_keyed_state("demo", cx, |_, _| Demo::default());
    let (tick, stage) = crate::autoplay::autoplay(1.8, window, cx);
    step(tick, &demo, window, cx);
    let Demo { scroll, button, .. } = demo.read(cx);

    let rows = (0..16).map(|row| {
        let width = (55 + (row * 37) % 40) as f32 / 100.;
        let line = div().h_2().rounded_full();
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap_2p5()
            .child(
                div()
                    .flex_none()
                    .size_7()
                    .rounded_full()
                    .border_1()
                    .border_color(theme.border),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .flex_col()
                    .gap_1p5()
                    .child(line.w(gpui::relative(width)).bg(theme.muted))
                    .child(
                        div()
                            .h_2()
                            .rounded_full()
                            .w(gpui::relative(1. / 3.))
                            .bg(alpha(theme.muted, 0.6)),
                    ),
            )
    });
    let page = div()
        .id("page")
        .size_full()
        .overflow_y_scroll()
        .track_scroll(scroll)
        .child(div().flex().flex_col().gap_2p5().p_3().children(rows));
    let page = div()
        .h(px(260.))
        .rounded(px(16.))
        .border_1()
        .border_color(theme.border)
        .child(effect(page).rounded(px(15.)).clip());
    let button = BackToTop::new("top", scroll)
        .sound()
        .handle(button)
        .threshold(px(120.))
        .absolute()
        .right_3()
        .bottom_3();
    stage
        .w_full()
        .max_w(px(260.))
        .child(div().relative().child(page).child(button))
        .into_any_element()
}
