//! The chips of the selected options, which make room for each other.

use crate::{
    Effect, Transform,
    interaction::{BoundsTracker, focus_visible},
    prelude::*,
    shared::listbox::{Glide, State},
};
use gpui::{
    Bounds, Element, Entity, GlobalElementId, InspectorElementId, LayoutId, MouseButton, relative,
};
use std::rc::Rc;

pub(super) type DrawChip = Rc<dyn Fn(&SharedString, &SharedString) -> AnyElement>;

const FADE: Transition = Transition::tween(0.18, Ease::OUT);
const WIPE: Transition = Transition::tween(0.16, Ease::OUT);
/// What `motion` does without being told.
const UNWIPE: Transition = Transition::tween(0.3, Ease(0.25, 0.1, 0.35, 1.));

pub(super) struct Chips<'a> {
    pub state: &'a Entity<State>,
    /// The element the chips are in.
    pub around: &'a BoundsTracker,
    pub trigger: &'a BoundsTracker,
    pub values: Vec<SharedString>,
    pub labels: Vec<SharedString>,
    pub draw: Option<DrawChip>,
    pub remove_label: SharedString,
    pub disabled: bool,
}

#[derive(Default)]
struct Place {
    glide: Glide<()>,
    /// Where the chip is laid out in its container.
    bounds: Bounds<Pixels>,
    /// Shown as long as the chip is, also once it has lost its option.
    label: SharedString,
}

impl Chips<'_> {
    pub(super) fn render(&self, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
        // A chip leaves for as long as it takes to wipe it away.
        let present = motion::presence_list("present", &self.values, WIPE, WIPE, window, cx);
        present
            .into_iter()
            .map(|chip| {
                let nth = self.values.iter().position(|value| *value == chip.key);
                let id = ElementId::from(chip.key.clone());
                window.with_id(id, |window| {
                    self.chip(chip.key, nth, chip.initial, window, cx)
                })
            })
            .collect()
    }

    fn chip(
        &self,
        value: SharedString,
        nth: Option<usize>,
        initial: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let unless_reduced = |transition| if reduce { Transition::NONE } else { transition };
        let start = if initial { 1. } else { 0. };
        let opacity = animated_from("opacity", start, 1., FADE, window, cx);
        let swap = unless_reduced(motion::SPRING_SWAP);
        let arrived = animated_from("arrived", start, 1., swap, window, cx);
        let (wiped, wipe) = if nth.is_some() {
            (0., UNWIPE)
        } else {
            (1., WIPE)
        };
        let wiped = animated("wiped", wiped, unless_reduced(wipe), window, cx);

        let place = window.use_keyed_state("place", cx, |_, _| Place::default());
        let label = place.update(cx, |place, _| {
            if let Some(nth) = nth {
                place.label = self.labels[nth].clone();
            }
            place.label.clone()
        });
        let content = match &self.draw {
            Some(draw) => draw(&value, &label),
            None => text(label.clone()).truncate().into_any_element(),
        };
        let button = self.remove_button(value, &label, nth.is_some(), window, cx);
        let chip = div()
            .flex()
            .h_7()
            .max_w_full()
            .items_center()
            .gap_1()
            .rounded_full()
            .bg(theme.muted)
            .px_2p5()
            .type_xs()
            .medium()
            .text_color(theme.foreground)
            .child(div().min_w_0().overflow_hidden().child(content))
            .child(button);
        let chip = if nth.is_none() {
            let at = place.read(cx).bounds;
            chip.absolute()
                .left(at.left())
                .top(at.top())
                .w(at.size.width)
        } else {
            chip
        };
        let transform = Transform::new()
            .translate(0., 6. * (1. - arrived))
            .scale(0.92 + 0.08 * arrived);
        let mut chip = effect(chip).opacity(opacity);
        if wiped > 0. {
            let rest = div()
                .absolute()
                .top_0()
                .bottom_0()
                .right_0()
                .left(relative(wiped.min(1.)))
                .rounded(px(8.))
                .bg(gpui::white());
            chip = chip.mask(div().size_full().relative().child(rest));
        }
        Moving {
            chip: Some(chip),
            transform,
            around: self.around.clone(),
            trigger: self.trigger.clone(),
            // One that leaves stays where it was.
            place: nth.is_some().then_some(place),
        }
        .into_any_element()
    }

    fn remove_button(
        &self,
        value: SharedString,
        label: &SharedString,
        present: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let pointer = pointer("remove-pointer", window, cx);
        let focus = window
            .use_keyed_state("remove-focus", cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let ringed = focus_visible("remove-ring", &focus, window, cx);
        let (color, background) = if pointer.hovered && !self.disabled {
            (theme.foreground, alpha(theme.foreground, 0.1))
        } else {
            (theme.muted_foreground, alpha(theme.foreground, 0.))
        };
        let color = animated("remove-color", color, Transition::CSS, window, cx);
        let background = animated("remove-background", background, Transition::CSS, window, cx);
        let button = div()
            .id(SharedString::from(format!("remove {value}")))
            .relative()
            .flex()
            .flex_none()
            .size_5()
            .mr(px(-4.))
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(background)
            .text_color(color)
            .role(gpui::Role::Button)
            .aria_label(self.remove_label.replace("{label}", label))
            .when(ringed, |this| {
                this.child(box_shadow(px(10.), [ring(2., theme.ring)]))
            })
            .child(lucide::X.size_3());
        if self.disabled || !present {
            return button.into_any_element();
        }
        let state = self.state.downgrade();
        pointer
            .track(button)
            .track_focus(&focus.tab_stop(true))
            .cursor_default()
            // It is not a press on the field, which would open the list.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, window, cx| {
                state
                    .update(cx, |state, cx| {
                        state.remove(&value, window, cx);
                        state.focus(window, cx);
                    })
                    .ok();
            })
            .into_any_element()
    }
}

/// Lays its chip out, and draws it on its way there.
struct Moving {
    chip: Option<Effect>,
    transform: Transform,
    around: BoundsTracker,
    trigger: BoundsTracker,
    place: Option<Entity<Place>>,
}

impl Element for Moving {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        // Of the animation that starts in `prepaint`.
        self.place
            .as_ref()
            .map(|place| ("moving", place.entity_id()).into())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        match &mut self.chip {
            Some(chip) => chip.request_layout(None, None, window, cx),
            None => (window.request_layout(Default::default(), [], cx), ()),
        }
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let mut transform = self.transform;
        // Both were measured just before, as they come first.
        if let (Some(place), Some(around), Some(trigger)) =
            (&self.place, self.around.get(cx), self.trigger.get(cx))
        {
            let at = bounds.origin - trigger.origin;
            let at = [at.x, at.y, px(0.), px(0.)].map(f32::from);
            let shown = place.update(cx, |place, cx| {
                place.bounds = Bounds::new(bounds.origin - around.origin, bounds.size);
                place.glide.follow((), at, at, window, cx)
            });
            let moved = Transform::new().translate(shown[0] - at[0], shown[1] - at[1]);
            transform = moved.then(transform);
        }
        if let Some(chip) = self.chip.take() {
            let mut chip = chip.transform(transform);
            chip.prepaint(None, None, bounds, &mut (), window, cx);
            self.chip = Some(chip);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(chip) = &mut self.chip {
            chip.paint(None, None, bounds, &mut (), &mut (), window, cx);
        }
    }
}
