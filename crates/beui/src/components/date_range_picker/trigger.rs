//! The button that opens the calendar, and how it changes its width.

use super::{labels::DateStyle, parts::part, state::DateRangePickerHandle};
use crate::{interaction::focus_visible, prelude::*};
use gpui::{
    BorderStyle, Bounds, CursorStyle, Element, Entity, GlobalElementId, InspectorElementId,
    LayoutId, Refineable as _, Role, accesskit::HasPopup, quad,
};
use std::{cell::Cell, panic::Location, rc::Rc};

/// Shows what is selected and opens the calendar. When that changes its width, it grows or shrinks
/// to it.
///
/// `Styled` applies to the button. With children it shows those instead.
#[derive(IntoElement)]
pub struct DateRangePickerTrigger {
    picker: DateRangePickerHandle,
    placeholder: Option<SharedString>,
    disabled: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl DateRangePickerTrigger {
    /// `picker` is what the closure of
    /// [`DateRangePicker::trigger`](super::DateRangePicker::trigger) is given. The button is 40px
    /// high and as wide as its text.
    pub fn new(picker: &DateRangePickerHandle) -> Self {
        Self {
            picker: picker.clone(),
            placeholder: None,
            disabled: false,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// What it says while nothing is selected.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Dims it and keeps it from opening the calendar. Disable the picker to stop its dates too.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn summary(&self) -> SharedString {
        let picker = &self.picker;
        let labels = &picker.picker.labels;
        let single = picker.picker.rules.single;
        let Some(value) = picker.value() else {
            let placeholder = if single {
                &labels.single_placeholder
            } else {
                &labels.placeholder
            };
            return self.placeholder.as_ref().unwrap_or(placeholder).clone();
        };
        let short = |date| picker.format(date, DateStyle::Short);
        if single {
            return short(value.from);
        }
        let (from, to) = match value.to {
            Some(to) if to.year() == value.from.year() => {
                (picker.format(value.from, DateStyle::ShortNoYear), short(to))
            }
            Some(to) => (short(value.from), short(to)),
            None => (short(value.from), labels.select_end.clone()),
        };
        format!("{from} – {to}").into()
    }
}

part!(parent: DateRangePickerTrigger);
part!(styled: DateRangePickerTrigger);

impl RenderOnce for DateRangePickerTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let summary = self.summary();
        let picker = &self.picker;
        let disabled = self.disabled || picker.is_disabled();
        window.with_id("date-range-trigger", |window| {
            let pointer = pointer("pointer", window, cx);
            let background = if pointer.hovered {
                alpha(theme.muted, 0.4)
            } else {
                theme.background
            };
            let background = animated("background", background, Transition::CSS, window, cx);
            let own = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
            let focus = match picker.popover() {
                Some(popover) => popover.focus_handle.clone(),
                None => own.read(cx).clone(),
            };
            let ringed = focus_visible("ring", &focus, window, cx) && !disabled;
            let glide = picker.picker.glide.clone();

            let name = super::labels::fill(
                &picker.picker.labels.trigger_label,
                &[("label", &picker.label()), ("summary", &summary)],
            );
            let mut button = div()
                .id("button")
                .relative()
                .flex()
                .items_center()
                .gap_2()
                .h_10()
                .max_w_full()
                .px_4()
                .rounded_full()
                .border_1()
                .border_color(theme.border)
                .bg(background)
                .type_sm()
                .medium()
                .text_color(theme.foreground)
                .role(Role::Button)
                .aria_label(name)
                .aria_expanded(picker.is_open())
                .aria(move |node| {
                    node.set_has_popup(HasPopup::Dialog);
                    if disabled {
                        node.set_disabled();
                    }
                })
                .when(self.disabled, |this| {
                    // The popover around it would open.
                    this.on_click(|_, _, cx| cx.stop_propagation())
                        .on_key_down(|event, _, cx| {
                            if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                                cx.stop_propagation();
                            }
                        })
                })
                .track_focus(&focus.tab_index(0).tab_stop(!disabled))
                .when(!disabled, |this| this.cursor(CursorStyle::PointingHand));
            button.style().refine(&self.style);
            // The surface is drawn apart, since it isn't where the button is while it moves there.
            let style = button.style();
            let surface = Surface {
                background: style.background.take(),
                border: style.border_color.replace(gpui::transparent_black()),
                radii: style.corner_radii.clone(),
                ring: ringed.then_some(theme.ring),
            };
            let reduce = motion::reduced_motion(cx);
            let button = button.child(surface.element(glide.clone(), reduce));
            let button = if self.children.is_empty() {
                let icon = || div().flex_none().text_color(theme.muted_foreground);
                let chevron = lucide::CHEVRON_DOWN.px(13.);
                let chevron = if picker.is_open() {
                    chevron.rotate(180.)
                } else {
                    chevron
                };
                button
                    .child(glide.carry(End::Left, icon().child(lucide::CALENDAR_DAYS.px(15.))))
                    .child(glide.carry(
                        End::Left,
                        div().min_w_0().child(text(summary).tabular().truncate()),
                    ))
                    .child(glide.carry(End::Right, icon().child(chevron)))
            } else {
                let content = div().flex().min_w_0().items_center().gap_2();
                button.child(glide.carry(End::Left, content.children(self.children)))
            };
            effect(pointer.track(button)).opacity(if disabled { 0.4 } else { 1. })
        })
    }
}

/// How far the ends of the trigger are from where they belong.
#[derive(Clone)]
pub(super) struct Glide {
    state: Entity<State>,
    off: Rc<Cell<[Pixels; 2]>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct State {
    /// How often it has set off.
    trips: usize,
    /// The box it belongs in, and the one it is drawn in: left, top, width.
    home: Option<[f32; 3]>,
    from: [f32; 3],
    at: [f32; 3],
    /// How far from home the panel takes the ends of the trigger to be.
    held: [f32; 2],
}

impl State {
    /// Whether it sets off to a new home. It only does for another width, which comes from what it
    /// says; when the page moves it goes along.
    fn moved(&mut self, home: [f32; 3]) -> bool {
        let Some(old) = self.home.replace(home) else {
            self.from = home;
            return false;
        };
        if (old[2] - home[2]).abs() > 0.5 {
            self.trips += 1;
            self.from = self.at;
            let [left, _, width] = self.at;
            self.held = [left - home[0], left + width - home[0] - home[2]];
            return true;
        }
        for axis in 0..2 {
            self.from[axis] += home[axis] - old[axis];
        }
        false
    }
}

#[derive(Clone, Copy)]
enum End {
    Left,
    Right,
}

impl Glide {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            state: window.use_keyed_state("glide", cx, |_, _| State::default()),
            off: Rc::default(),
        }
    }

    fn advance(
        &self,
        home: Bounds<Pixels>,
        reduce: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Bounds<Pixels> {
        let to = [home.origin.x, home.origin.y, home.size.width].map(f32::from);
        self.state.update(cx, |state, _| {
            if state.moved(to) && reduce {
                // It is there at once, and so is the panel.
                state.held = [0.; 2];
            }
        });
        let State { trips, from, .. } = *self.state.read(cx);
        let start = if trips == 0 { 1. } else { 0. };
        let transition = if reduce {
            Transition::NONE
        } else {
            motion::SPRING_LAYOUT_FROM_REST
        };
        let t = animated_from(("trip", trips), start, 1., transition, window, cx);
        let at: [f32; 3] = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t);
        self.state.update(cx, |state, _| state.at = at);
        self.off
            .set([px(at[0] - to[0]), px(at[0] + at[2] - to[0] - to[2])]);
        Bounds::new(
            point(px(at[0]), px(at[1])),
            size(px(at[2]), home.size.height),
        )
    }

    fn carry(&self, end: End, child: impl IntoElement) -> Carried {
        Carried {
            glide: self.clone(),
            end,
            child: child.into_any_element(),
        }
    }

    /// Where the panel takes the trigger to be, whose box is `home`. It doesn't follow the trigger
    /// from where that set off, so the dates stay under the pointer.
    pub(super) fn anchor(&self, home: Bounds<Pixels>, cx: &App) -> Bounds<Pixels> {
        let [left, right] = self.state.read(cx).held.map(px);
        let mut anchor = home;
        anchor.origin.x += left;
        anchor.size.width += right - left;
        anchor
    }

    /// Lets the panel line up with the trigger again.
    pub(super) fn release(&self, cx: &mut App) {
        self.state.update(cx, |state, _| state.held = [0.; 2]);
    }
}

struct Surface {
    background: Option<gpui::Fill>,
    border: Option<Hsla>,
    radii: gpui::CornersRefinement<gpui::AbsoluteLength>,
    ring: Option<Hsla>,
}

impl Surface {
    /// Covers its parent's border too. It has to come before what [`Glide::carry`] carries.
    fn element(self, glide: Glide, reduce: bool) -> impl IntoElement {
        gpui::canvas(
            move |bounds, window, cx| glide.advance(bounds, reduce, window, cx),
            move |_, at, window, _| {
                let rem = window.rem_size();
                let radius = |corner: Option<gpui::AbsoluteLength>| {
                    corner.map_or(px(0.), |corner| corner.to_pixels(rem))
                };
                let radii = gpui::Corners {
                    top_left: radius(self.radii.top_left),
                    top_right: radius(self.radii.top_right),
                    bottom_right: radius(self.radii.bottom_right),
                    bottom_left: radius(self.radii.bottom_left),
                }
                .clamp_radii_for_quad_size(at.size);
                let clear = gpui::transparent_black();
                if let Some(color) = self.ring {
                    let outer = at.dilate(px(2.));
                    let radii = radii.map(|radius| *radius + px(2.));
                    window.paint_quad(quad(outer, radii, clear, px(2.), color, BorderStyle::Solid));
                }
                let background = self.background.and_then(|fill| fill.color());
                window.paint_quad(quad(
                    at,
                    radii,
                    background.unwrap_or(clear.into()),
                    px(1.),
                    self.border.unwrap_or(clear),
                    BorderStyle::Solid,
                ));
            },
        )
        .absolute()
        .inset(px(-1.))
    }
}

/// A child that goes along with one end of the trigger.
struct Carried {
    glide: Glide,
    end: End,
    child: AnyElement,
}

impl Element for Carried {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let [left, right] = self.glide.off.get();
        let x = match self.end {
            End::Left => left,
            End::Right => right,
        };
        window.with_element_offset(point(x, px(0.)), |window| self.child.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_only_sets_off_when_its_width_changes() {
        let mut state = State::default();
        assert!(!state.moved([100., 20., 200.]));
        state.at = [100., 20., 200.];
        // The page scrolls.
        assert!(!state.moved([100., 50., 200.]));
        assert_eq!(state.from, [100., 50., 200.]);
        state.at = [100., 50., 200.];
        assert!(state.moved([80., 50., 240.]));
        assert_eq!(state.from, [100., 50., 200.]);
        assert_eq!(state.held, [20., -20.]);
    }
}
