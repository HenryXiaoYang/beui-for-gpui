//! The bar: an icon, the chips and the field, whose width springs.

use super::{
    MorphingSearchChipsLabels, cross, glass, handle,
    logic::{Bar, CHIP_GAP, FADE},
    state::{Actions, Chips},
};
use crate::{
    Transform, components::morphing_search::motion_parts::glide, field::field,
    interaction::focus_visible, prelude::*,
};
use gpui::{Div, Entity, Stateful, linear_color_stop, linear_gradient};
use std::rc::Rc;

pub(super) const HEIGHT: f32 = 56.;
const CHIP: f32 = 36.;
/// A chip's paddings, gap and button, beside its label.
const CHIP_FRAME: f32 = 48.;
const LABEL_MAX: f32 = 160.;

const CHIP_OUT: Transition = Transition::tween(0.16, Ease::OUT);
const CHIP_FADE: Transition = Transition::tween(0.16, Ease::CSS_OUT);
const CHIP_BLUR: Transition = Transition::tween(0.2, Ease::CSS_OUT);
const SCROLL: Transition = Transition::tween(0.3, Ease::CSS_IN_OUT);

/// How wide `content` is on one line, at `size` pixels.
pub(super) fn text_width(content: &str, size: f32, window: &mut Window) -> f32 {
    let mut style = window.text_style();
    style.font_size = px(size).into();
    let shaped = text(content.to_string()).shape(&style, window);
    shaped
        .wrap(None, None)
        .first()
        .map_or(0., |line| line.width)
}

pub(super) fn chip_width(label: &str, window: &mut Window) -> f32 {
    CHIP_FRAME + text_width(label, 14., window).min(LABEL_MAX)
}

/// How wide the field is at rest: its placeholder's length and two more, in CSS `ch`.
pub(super) fn field_width(placeholder: &str, window: &mut Window) -> f32 {
    let letters = placeholder.encode_utf16().count().max(6) + 2;
    letters as f32 * text_width("0", 16., window)
}

pub(super) struct BarView<'a> {
    pub layout: Bar,
    /// Of the footprint, which the bar is centred in.
    pub room: f32,
    pub chips: &'a [SharedString],
    pub widths: &'a [f32],
    pub disabled: bool,
    pub labels: &'a MorphingSearchChipsLabels,
    pub label: SharedString,
    pub panel: bool,
    pub actions_slot: Option<AnyElement>,
    pub actions: &'a Rc<Actions>,
    pub state: &'a Entity<Chips>,
}

impl BarView<'_> {
    pub(super) fn draw(mut self, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let theme = *cx.theme();
        let transition = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            motion::SPRING_LAYOUT
        };
        let layout = self.layout.clone();
        let target = [(self.room - layout.width) / 2., layout.width];
        // Per footprint, as the bar follows a resize at once.
        let id = ("bar", self.room.to_bits() as usize);
        let ([left, width], _) = glide(id, target, transition, window, cx);
        // `motion` stretches the bar to where it is, and with it everything in it that has no
        // `layout` of its own: all but the chips and the field.
        let stretch = width / layout.width.max(1.);
        let stretched = |child: AnyElement| {
            effect(child)
                .origin(0., 0.5)
                .transform(Transform::new().scale_xy(stretch, 1.))
        };
        let ([field_left], _) = glide("field", [layout.field_left], transition, window, cx);

        let icon = div()
            .absolute()
            .left(px(17. * stretch))
            .top(px(18.))
            .child(stretched(
                lucide::SEARCH
                    .size_5()
                    .text_color(theme.muted_foreground)
                    .into_any_element(),
            ));
        let slot = self.actions_slot.take().map(|slot| {
            div()
                .absolute()
                .left(px(layout.actions_left * stretch))
                .top_0()
                .h_full()
                .flex()
                .items_center()
                .child(stretched(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap_1()
                        .child(slot)
                        .into_any_element(),
                ))
        });
        let chips = self.chips_row(left, stretch, window, cx);
        let field = self.field(field_left, cx);
        let actions = self.actions.clone();
        div()
            .id("bar")
            .absolute()
            .left(px(left))
            .top_0()
            .w(px(width))
            .h(px(HEIGHT))
            .child(div().cover().child(glass([width, HEIGHT], cx)))
            .child(icon)
            .children(chips)
            .child(field)
            .children(slot)
            .map(|this| {
                if self.disabled {
                    return this.cursor_not_allowed();
                }
                // A press anywhere on the bar that nothing else took lands in the field.
                this.cursor_text()
                    .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                        if window.default_prevented() {
                            return;
                        }
                        window.prevent_default();
                        actions.focus_field(window, cx);
                        actions.set_open(true, window, cx);
                    })
            })
    }

    fn field(&self, left: f32, cx: &App) -> Stateful<Div> {
        let theme = cx.theme();
        let state = self.state.read(cx).field.clone();
        let (actions, open) = (self.actions.clone(), self.actions.clone());
        div()
            .id("combobox")
            .role(gpui::Role::EditableComboBox)
            .aria_label(self.label.clone())
            .aria_description(self.labels.hint.clone())
            .aria_expanded(self.panel)
            .absolute()
            .left(px(left))
            .top(px((HEIGHT - CHIP) / 2.))
            .w(px(self.layout.field_width))
            .h(px(CHIP))
            .flex()
            .items_center()
            .type_base()
            .text_color(theme.foreground)
            .when(!self.disabled, |this| {
                // Before the field, which has its own use for some of the keys.
                this.capture_key_down(move |event, window, cx| {
                    if actions.key_down(event, window, cx) {
                        cx.stop_propagation();
                    }
                })
                // Escape closes the panel but leaves focus here; a click brings it back.
                .on_click(move |_, window, cx| open.set_open(true, window, cx))
            })
            .child(
                field(&state)
                    .placeholder_color(theme.muted_foreground)
                    .aria_label(self.label.clone())
                    .aria_description(self.labels.hint.clone()),
            )
    }

    /// The chips, clipped to their part of the bar and faded out at its ends. `bar` is where the bar
    /// is now, which has a spring of its own.
    fn chips_row(
        &self,
        bar: f32,
        stretch: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<impl IntoElement + use<>> {
        let reduce = motion::reduced_motion(cx);
        let present = motion::presence_list(
            "chips",
            self.chips,
            CHIP_BLUR,
            if reduce {
                Transition::tween(0.1, Ease::CSS_OUT)
            } else {
                CHIP_OUT
            },
            window,
            cx,
        );
        let layout = &self.layout;
        let scroll = self.scroll(reduce, window, cx);
        // As the bar grows `motion` moves the chips across the page by their own spring, and as it
        // shrinks they stay in place in it.
        let follow = match (reduce, self.actions.open) {
            (true, _) => Transition::NONE,
            (_, true) => motion::SPRING_SWAP,
            (_, false) => motion::SPRING_LAYOUT,
        };
        let anchor = (self.room - layout.width) / 2.;
        let id = ("anchor", self.room.to_bits() as usize);
        let ([anchor], _) = glide(id, [anchor], follow, window, cx);
        let mut chips = Vec::new();
        for chip in present {
            let nth = self.chips.iter().position(|other| *other == chip.key);
            let id = ElementId::from(chip.key.clone());
            let drawn = window.with_id(id.clone(), |window| {
                let place = nth.map(|nth| {
                    let before: f32 = self.widths[..nth]
                        .iter()
                        .map(|width| width + CHIP_GAP)
                        .sum();
                    [layout.chips_left + FADE + before, self.widths[nth]]
                });
                self.chip(chip, id, place, reduce, window, cx)
            });
            chips.push(drawn);
        }
        if self.chips.is_empty() {
            return None;
        }
        let (left, width) = (layout.chips_left * stretch, layout.chips_width * stretch);
        let row = div()
            .id("chips")
            .size_full()
            .relative()
            .overflow_hidden()
            .children(chips.into_iter().map(|(at, chip)| {
                div()
                    .absolute()
                    .left(px(anchor + at - bar - left - scroll))
                    .top(px((HEIGHT - CHIP) / 2.))
                    .child(chip)
            }))
            .when(layout.hidden > 0., |this| {
                let (state, hidden) = (self.state.downgrade(), layout.hidden);
                this.on_scroll(move |event, _, cx| {
                    let delta = event.delta.pixel_delta(px(20.));
                    let delta = if delta.x == px(0.) { delta.y } else { delta.x };
                    state
                        .update(cx, |state, cx| {
                            let to = state.scrolled - f32::from(delta);
                            state.scrolled = to.clamp(0., hidden);
                            cx.notify();
                        })
                        .ok();
                })
            });
        Some(
            div()
                .absolute()
                .left(px(left))
                .top_0()
                .w(px(width))
                .h(px(HEIGHT))
                .child(effect(row.h_full()).mask(fades(FADE * stretch))),
        )
    }

    /// How far the chips are scrolled. A chip added past the end comes into view smoothly.
    fn scroll(&self, reduce: bool, window: &mut Window, cx: &mut App) -> f32 {
        let (count, hidden) = (self.chips.len(), self.layout.hidden);
        let (target, added) = self.state.update(cx, |state, _| {
            let added = count > state.chip_count;
            state.chip_count = count;
            state.scrolled = if added {
                hidden
            } else {
                state.scrolled.min(hidden)
            };
            (state.scrolled, added)
        });
        let last = window.use_keyed_state("scrolls", cx, |_, _| (0., false));
        let smooth = last.update(cx, |last, _| {
            if last.0 != target {
                *last = (target, added);
            }
            last.1 && !reduce
        });
        let transition = if smooth { SCROLL } else { Transition::NONE };
        animated("scroll", target, transition, window, cx)
    }

    /// A chip and where its left edge goes in the bar. `place` is where it is laid out, or `None`
    /// once it is removed and stays where it was.
    fn chip(
        &self,
        chip: motion::Present<SharedString>,
        id: ElementId,
        place: Option<[f32; 2]>,
        reduce: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> (f32, AnyElement) {
        let theme = *cx.theme();
        let open = chip.presence.open;
        let last = window.use_keyed_state("place", cx, |_, _| [0.; 2]);
        if let Some(place) = place {
            last.update(cx, |last, _| *last = place);
        }
        let [left, width] = *last.read(cx);
        let transition = if reduce {
            Transition::NONE
        } else {
            motion::SPRING_SWAP
        };
        let ([left], _) = glide("left", [left], transition, window, cx);

        let first = if chip.initial { 1. } else { 0. };
        let target = if open { 1. } else { 0. };
        let mut part = |id: &'static str, enter: Transition| {
            let transition = match (reduce, open) {
                (true, true) => Transition::tween(0.12, Ease::CSS_OUT),
                (true, false) => Transition::tween(0.1, Ease::CSS_OUT),
                (_, true) => enter,
                (_, false) => CHIP_OUT,
            };
            animated_from(id, first, target, transition, window, cx)
        };
        let opacity = part("opacity", CHIP_FADE);
        let (scale, blur) = if reduce {
            (1., 1.)
        } else {
            (part("scale", motion::SPRING_SWAP), part("blur", CHIP_BLUR))
        };

        let marked = self.state.read(cx).marked.as_ref() == Some(&chip.key);
        let (background, outline) = if marked { (0.12, 0.4) } else { (0.07, 0.) };
        let background = alpha(theme.foreground, background);
        let background = animated("background", background, Transition::CSS, window, cx);
        let outline = animated("outline", outline, Transition::CSS, window, cx);
        let ring = 2. * outline / 0.4;
        let name = self.labels.remove_filter.replace("{term}", &chip.key);
        let focus = handle("focus", window, cx).tab_stop(open && !self.disabled);
        let ringed = focus_visible("ringed", &focus, window, cx);
        let (actions, term) = (self.actions.clone(), chip.key.clone());
        let remove = cross("remove", theme.muted_foreground, window, cx)
            .track_focus(&focus)
            .role(gpui::Role::Button)
            .aria_label(name)
            .when(ringed, |this| {
                this.child(box_shadow(px(14.), [crate::shadow::ring(2., theme.ring)]))
            })
            .when(open && !self.disabled, |this| {
                this.on_click(move |_, window, cx| actions.remove_chip(&term, window, cx))
            });
        let body = div()
            .id(id)
            .relative()
            .flex()
            .w(px(width))
            .h(px(CHIP))
            .items_center()
            .gap_1()
            .rounded_full()
            .bg(background)
            .pl_3()
            .pr_1()
            .type_sm()
            .text_color(theme.foreground)
            .when(ring > 0., |this| {
                let ring = shadow(0., 0., 0., ring, alpha(theme.foreground, 0.4)).inset();
                this.child(box_shadow(px(CHIP / 2.), [ring]))
            })
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    // The width is exact, and rounding must not cut a label that fits.
                    .child(if width < CHIP_FRAME + LABEL_MAX {
                        text(chip.key.clone()).nowrap()
                    } else {
                        text(chip.key.clone()).truncate()
                    }),
            )
            .child(remove);
        let body = effect(body)
            .opacity(opacity)
            .blur(4. * (1. - blur).max(0.))
            .origin(0., 0.5)
            .transform(Transform::new().scale(0.6 + 0.4 * scale));
        (left, body.into_any_element())
    }
}

fn fades(width: f32) -> impl IntoElement {
    let ink = gpui::black();
    let end = |angle: f32| {
        div().flex_none().w(px(width)).h_full().bg(linear_gradient(
            angle,
            linear_color_stop(ink.opacity(0.), 0.),
            linear_color_stop(ink, 1.),
        ))
    };
    div()
        .flex()
        .size_full()
        .child(end(90.))
        .child(div().flex_1().h_full().bg(ink))
        .child(end(270.))
}
