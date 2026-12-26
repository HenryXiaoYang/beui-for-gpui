use beui::{
    clap_button::{ButtonHandle, ClapButton},
    prelude::*,
};
use gpui::{Context, Entity, Task};
use std::time::Duration;

const MAX: u64 = 12;
/// Claps per autoplay step and the time between them, so that the bubble counts up within one.
const BURST: usize = 3;
const GAP: Duration = Duration::from_millis(140);

struct Preview {
    claps: u64,
    count: u64,
    button: ButtonHandle,
    focused: bool,
    timer: Option<Task<()>>,
    /// What a step has started, which goes on when the autoplay stops.
    step: Option<Task<()>>,
}

impl Preview {
    /// The preview's `useAutoplay`: plays unless the pointer or the focus is on it.
    fn play(&mut self, play: bool, window: &mut Window, cx: &mut Context<Self>) {
        if play == self.timer.is_some() {
            return;
        }
        self.timer = play.then(|| {
            cx.spawn_in(window, async move |this, cx| {
                loop {
                    let timer = cx.background_executor().timer(Duration::from_millis(2000));
                    timer.await;
                    if this
                        .update_in(cx, |this, window, cx| this.step(window, cx))
                        .is_err()
                    {
                        break;
                    }
                }
            })
        });
    }

    fn step(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let button = self.button.clone();
        let capped = self.claps >= MAX;
        self.step = Some(cx.spawn_in(window, async move |this, cx| {
            if capped {
                // One press at the cap shows the shake, then the demo starts over.
                let _ = cx.update(|window, cx| button.press(window, cx));
                let timer = cx.background_executor().timer(Duration::from_millis(1200));
                timer.await;
                let _ = this.update(cx, |this, cx| {
                    this.count -= this.claps;
                    this.claps = 0;
                    cx.notify();
                });
                return;
            }
            for press in 0..BURST {
                if press > 0 {
                    cx.background_executor().timer(GAP).await;
                }
                let _ = cx.update(|window, cx| button.press(window, cx));
            }
        }));
    }
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let still = motion::reduced_motion(cx);
    let state: Entity<Preview> = window.use_keyed_state("state", cx, |window, cx| {
        let mut preview = Preview {
            claps: 0,
            count: 128,
            button: ButtonHandle::default(),
            focused: false,
            timer: None,
            step: None,
        };
        preview.play(!still, window, cx);
        preview
    });
    let focus = window
        .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let focused = focus.contains_focused(window, cx);
    state.update(cx, |state, cx| {
        if state.focused != focused {
            state.focused = focused;
            state.play(!focused && !still, window, cx);
        }
    });
    let preview = state.read(cx);
    let button = ClapButton::new("clap")
        .track_focus(&focus)
        .handle(&preview.button)
        .sound(true)
        .max_claps(MAX)
        .count(preview.count)
        .claps(preview.claps);
    let (hovered, counted) = (state.clone(), state.clone());
    let preview = div()
        .id("stage")
        .pt_10()
        .on_hover(move |inside, window, cx| {
            hovered.update(cx, |state, cx| state.play(!inside && !still, window, cx))
        })
        .child(
            button
                .on_count_change(move |count, _, cx| {
                    counted.update(cx, |state, cx| {
                        state.count = count;
                        cx.notify();
                    })
                })
                .on_claps_change(move |claps, _, cx| {
                    state.update(cx, |state, cx| {
                        state.claps = claps;
                        cx.notify();
                    })
                }),
        );
    let cell = |width: f32| div().flex().flex_none().w(px(width)).justify_center();
    div()
        .flex()
        .items_end()
        .child(cell(320.).child(preview))
        .child(cell(160.).child(ClapButton::new("many").default_count(1234)))
        .child(
            cell(120.).child(
                ClapButton::new("disabled")
                    .default_count(7)
                    .default_claps(7)
                    .disabled(true),
            ),
        )
        .into_any_element()
}
