use beui::{add_to_cart::AddToCart, prelude::*};
use gpui::{Context, Entity, Task};
use std::time::Duration;

/// Into the cart, up to three, and back out again.
const SEQUENCE: [u32; 6] = [1, 2, 3, 2, 1, 0];

/// The preview's `useAutoplay`: plays unless the pointer or the focus is on it.
struct Autoplay {
    step: Option<usize>,
    focused: bool,
    timer: Option<Task<()>>,
}

impl Autoplay {
    fn play(&mut self, play: bool, cx: &mut Context<Self>) {
        if play == self.timer.is_some() {
            return;
        }
        self.timer = play.then(|| {
            cx.spawn(async move |this, cx| {
                loop {
                    let timer = cx.background_executor().timer(Duration::from_millis(1400));
                    timer.await;
                    let next = this.update(cx, |this, cx| {
                        let next = this.step.map_or(0, |step| (step + 1) % SEQUENCE.len());
                        this.step = Some(next);
                        cx.notify();
                    });
                    if next.is_err() {
                        break;
                    }
                }
            })
        });
    }
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let still = motion::reduced_motion(cx);
    let state: Entity<Autoplay> = window.use_keyed_state("state", cx, |_, cx| {
        let mut autoplay = Autoplay {
            step: None,
            focused: false,
            timer: None,
        };
        autoplay.play(!still, cx);
        autoplay
    });
    let focus = window
        .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let focused = focus.contains_focused(window, cx);
    state.update(cx, |state, cx| {
        if state.focused != focused {
            state.focused = focused;
            state.play(!focused && !still, cx);
        }
    });
    let quantity = state.read(cx).step.map_or(0, |step| SEQUENCE[step]);
    let hovered = state.clone();
    let preview = div()
        .id("stage")
        .track_focus(&focus)
        .on_hover(move |inside, _, cx| {
            hovered.update(cx, |state, cx| state.play(!inside && !still, cx))
        })
        .child(
            AddToCart::new("cart")
                .sound(true)
                .quantity(quantity)
                .on_quantity_change(move |next, _, cx| {
                    state.update(cx, |state, cx| {
                        // A press hands control back to the closest step in the loop.
                        let step = SEQUENCE.iter().position(|quantity| *quantity == next);
                        state.step = step.or(state.step);
                        cx.notify();
                    })
                }),
        );
    let cell = || {
        div()
            .flex()
            .flex_none()
            .w(px(180.))
            .h(px(60.))
            .items_center()
            .justify_center()
    };
    let row = || div().flex();
    div()
        .child(
            row()
                .child(cell().child(preview))
                .child(cell().child(AddToCart::new("capped").default_quantity(2).max(3))),
        )
        .child(
            row()
                .child(
                    cell().child(
                        AddToCart::new("disabled")
                            .default_quantity(1200)
                            .max(2000)
                            .disabled(true),
                    ),
                )
                .child(cell().child(AddToCart::new("fixed").morph_width(false).w(px(176.)))),
        )
        .into_any_element()
}
