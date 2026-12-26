use beui::{
    prelude::*,
    reaction_picker::{Reaction, ReactionPicker, ReactionPickerHandle},
};
use gpui::{Context, Entity, FocusHandle, Task};
use std::time::Duration;

/// The reactions the loop picks, in turn.
const PICKS: [&str; 4] = ["love", "fire", "party", "like"];

struct Preview {
    picker: ReactionPickerHandle,
    pick: usize,
    focus: FocusHandle,
    focused: bool,
    hovered: bool,
    timer: Option<Task<()>>,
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
                    let timer = cx.background_executor().timer(Duration::from_millis(1300));
                    timer.await;
                    let next = this.update_in(cx, |this, window, cx| {
                        // One tick opens the tray, the next picks a reaction.
                        let picker = this.picker.clone();
                        if picker.pick(PICKS[this.pick % PICKS.len()], window, cx) {
                            this.pick += 1;
                        } else {
                            picker.toggle(window, cx);
                        }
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
    let state: Entity<Preview> = window.use_keyed_state("state", cx, |window, cx| {
        let mut preview = Preview {
            picker: ReactionPickerHandle::default(),
            pick: 0,
            focus: cx.focus_handle(),
            focused: false,
            hovered: false,
            timer: None,
        };
        preview.play(!still, window, cx);
        preview
    });
    let focus = state.read(cx).focus.clone();
    let focused = focus.contains_focused(window, cx);
    state.update(cx, |state, cx| {
        if state.focused != focused {
            state.focused = focused;
            state.play(!focused && !still, window, cx);
        }
    });
    let picker = ReactionPicker::new("react")
        .handle(&state.read(cx).picker)
        .sound(true)
        .count(24);
    // The tray is part of the stage in the DOM, but not under it here.
    let watch = gpui::canvas(
        |_, _, _| {},
        move |stage, _, window, cx| {
            let tray = gpui::Bounds::new(
                stage.origin + point(px(0.), px(-6.)),
                size(px(198.), px(46.)),
            );
            let at = window.mouse_position();
            let open = state.read(cx).picker.is_open(cx);
            let hovered = stage.contains(&at) || open && tray.contains(&at);
            if state.read(cx).hovered != hovered {
                state.update(cx, |state, cx| {
                    state.hovered = hovered;
                    state.play(!hovered && !still, window, cx);
                });
            }
        },
    );
    let preview = div()
        .id("stage")
        .relative()
        .track_focus(&focus)
        .pt_12()
        // Paints again, and so looks again, when the pointer comes or goes.
        .on_hover(|_, window, _| window.refresh())
        .child(watch.cover())
        .child(picker);
    let emoji = |icon: &'static str| move || div().type_px(20., 20.).child(text(icon));
    let own = ReactionPicker::new("own").default_value("up").reactions([
        Reaction::new("up", "Thumbs up", emoji("👍")),
        Reaction::new("rocket", "Rocket", emoji("🚀")),
    ]);
    div()
        .flex()
        .items_end()
        .child(div().w(px(240.)).flex_none().flex().child(preview))
        .child(div().w(px(160.)).flex_none().flex().child(own))
        .into_any_element()
}
