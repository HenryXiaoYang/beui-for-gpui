use super::{
    ColorPickerContext,
    convert::{BLACK, Rgba},
    format_hex, parse_hex,
    surface::{Fill, Surface},
    thumb::outline,
};
use crate::{Transform, interaction::focus_visible, prelude::*};
use gpui::{CursorStyle, Role, Toggled};

const SIZE: f32 = 24.;
/// What a preset shows whose hex can't be read: the bare checkerboard.
const NOTHING: Rgba = Rgba { a: 0., ..BLACK };

/// The ring's way from one preset to another over a low arc: `motion`'s `arc({ strength: -0.3 })`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Hop {
    count: usize,
    from: [f32; 2],
    to: [f32; 2],
    /// Its size as it leaves. `motion` measures the preset while it is still pressed, and starts
    /// the ring larger by as much as the preset is smaller.
    size: f32,
    /// Where it was last drawn, which is where the next hop leaves from.
    shown: [f32; 2],
    /// A preset had the ring in the last frame.
    alive: bool,
}

impl Hop {
    fn at_rest(at: [f32; 2]) -> Self {
        Self {
            count: 0,
            from: at,
            to: at,
            size: 1.,
            shown: at,
            alive: true,
        }
    }

    fn at(&self, t: f32) -> [f32; 2] {
        let [dx, dy] = [self.to[0] - self.from[0], self.to[1] - self.from[1]];
        let middle = [0, 1].map(|i| (self.from[i] + self.to[i]) / 2.);
        // It bends up, or left where the way is steeper than wide. Short ways are straight.
        let control = if dx.hypot(dy) < 20. {
            middle
        } else if dx.abs() < dy.abs() {
            let bend = 0.3 * dy.signum();
            [middle[0] - dy * bend, middle[1] + dx * bend]
        } else {
            let bend = 0.3 * dx.signum();
            [middle[0] + dy * bend, middle[1] - dx * bend]
        };
        let u = 1. - t;
        [0, 1].map(|i| u * u * self.from[i] + 2. * u * t * control[i] + t * t * self.to[i])
    }
}

/// Holds [`ColorPickerPreset`]s in a row that wraps.
#[derive(IntoElement)]
pub struct ColorPickerPresets {
    context: ColorPickerContext,
    aria_label: Option<SharedString>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl ColorPickerPresets {
    /// An empty row; add a [`ColorPickerPreset`] for each color. `picker` is what the closure of
    /// [`ColorPicker::child`](super::ColorPicker::child) is given.
    pub fn new(picker: &ColorPickerContext) -> Self {
        Self {
            context: picker.clone(),
            aria_label: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Names the group of presets for assistive technology. It has no name by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}

impl ParentElement for ColorPickerPresets {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ColorPickerPresets {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ColorPickerPresets {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        // A color that no preset has takes the ring away, and the next one starts afresh.
        self.context.0.state.update(cx, |state, _| {
            state.hop = state.hop.filter(|hop| hop.alive);
            if let Some(hop) = &mut state.hop {
                hop.alive = false;
            }
        });
        let mut root = div()
            .id("presets")
            .relative()
            .flex()
            .flex_wrap()
            .gap_2()
            .role(Role::Group)
            .when_some(self.aria_label, |this, label| this.aria_label(label));
        root.style().refine(&self.style);
        root.child(self.context.0.presets.probe())
            .children(self.children)
    }
}

/// A color that is applied when it is pressed. The current one wears a ring.
#[derive(IntoElement)]
pub struct ColorPickerPreset {
    context: ColorPickerContext,
    value: SharedString,
    label: Option<SharedString>,
    style: StyleRefinement,
}

impl ColorPickerPreset {
    /// `hex` is the color in any hex form, and must be unique among the presets.
    pub fn new(picker: &ColorPickerContext, hex: impl Into<SharedString>) -> Self {
        Self {
            context: picker.clone(),
            value: hex.into(),
            label: None,
            style: StyleRefinement::default(),
        }
    }

    /// The color's name for assistive technology. The hex by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl Styled for ColorPickerPreset {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ColorPickerPreset {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = ElementId::from(self.value.clone());
        window.with_id(id.clone(), |window| {
            let theme = *cx.theme();
            let context = self.context;
            let reduce = motion::reduced_motion(cx);
            let color = parse_hex(&self.value);
            let hex = color.map_or(self.value.clone(), format_hex);
            let selected = hex == context.hex();
            let live = context.takes_input();

            let pointer = pointer("pointer", window, cx);
            let scale = if pointer.pressed && live && !reduce {
                0.88
            } else {
                1.
            };
            let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);
            let focus = window
                .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
                .read(cx)
                .clone();

            let ringed = live && focus_visible("ring", &focus, window, cx);

            let bounds = bounds_tracker("bounds", window, cx);
            let home = bounds
                .get(cx)
                .and_then(|bounds| context.0.presets.local(bounds.origin, cx));
            let ring = home
                .filter(|_| selected)
                .map(|home| hop(&context, home, scale, window, cx));
            let mut circle = div()
                .relative()
                .size(px(SIZE))
                .rounded_full()
                .children(ring.map(|([x, y], size)| {
                    let ring = div()
                        .absolute()
                        .inset(px(-3.))
                        .rounded_full()
                        .border_2()
                        .border_color(alpha(theme.foreground, 0.7));
                    effect(ring).transform(Transform::new().translate(x, y).scale(size))
                }))
                .child(Surface::new(Fill::Flat, color.unwrap_or(NOTHING), SIZE / 2.).cover())
                .when(ringed, |this| this.child(outline(3., cx)));
            circle.style().refine(&self.style);

            let button = pointer
                .track(div().id(id))
                .relative()
                .flex_none()
                .role(Role::Button)
                .aria_label(self.label.unwrap_or(hex))
                .aria_toggled(Toggled::from(selected))
                .when(context.disabled(), |this| {
                    this.aria(|node| node.set_disabled())
                })
                .child(bounds.probe())
                .child(effect(circle).transform(Transform::new().scale(scale)))
                .track_focus(&focus.tab_index(0).tab_stop(live));
            if !live {
                return button.when(context.disabled(), |this| {
                    this.cursor(CursorStyle::OperationNotAllowed)
                });
            }
            let value = self.value;
            button
                .cursor(CursorStyle::PointingHand)
                .on_click(move |_, window, cx| context.set_color(&value, window, cx))
        })
    }
}

/// How far the ring still is from the preset at `home`, and its size.
fn hop(
    context: &ColorPickerContext,
    home: gpui::Point<Pixels>,
    pressed: f32,
    window: &mut Window,
    cx: &mut App,
) -> ([f32; 2], f32) {
    let home = [home.x, home.y].map(f32::from);
    let glide = if motion::reduced_motion(cx) {
        Transition::NONE
    } else {
        motion::SPRING_LAYOUT_FROM_REST
    };
    let mut hop = context.0.state.read(cx).hop.unwrap_or(Hop::at_rest(home));
    if hop.to != home {
        hop = Hop {
            count: hop.count + 1,
            from: hop.shown,
            to: home,
            size: 1. / pressed,
            ..hop
        };
    }
    // Each hop ends on another preset, so the count is new to it.
    let t = animated_from(("hop", hop.count), 0., 1., glide, window, cx);
    hop.shown = hop.at(t);
    hop.alive = true;
    context.0.state.update(cx, |state, _| state.hop = Some(hop));
    (
        [hop.shown[0] - home[0], hop.shown[1] - home[1]],
        hop.size + (1. - hop.size) * t,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hops_go_over_the_top_both_ways() {
        let hop = |from, to| Hop {
            from,
            ..Hop::at_rest(to)
        };
        let middle = |hop: Hop| hop.at(0.5).map(f32::round);
        let right = hop([0., 0.], [100., 0.]);
        assert_eq!((right.at(0.), right.at(1.)), ([0., 0.], [100., 0.]));
        assert_eq!(middle(right), [50., -15.]);
        assert_eq!(middle(hop([100., 0.], [0., 0.])), [50., -15.]);
        assert_eq!(middle(hop([0., 0.], [0., 100.])), [-15., 50.]);
        assert_eq!(middle(hop([0., 0.], [10., 0.])), [5., 0.]);
    }
}
