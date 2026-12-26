//! Call-to-action buttons that expand, are held or are slid.

mod hold;
mod slide;

pub use hold::{HoldActionButton, HoldFill};
pub use slide::SlideActionButton;

use crate::{
    motion::{SPRING_LAYOUT_FROM_REST, SPRING_PRESS},
    prelude::*,
    shadow::Shadow,
};
use gpui::{ClickEvent, Corners, CursorStyle, FocusHandle, Role};

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A wide button whose arrow grows over the whole of it on hover or focus.
///
/// ```
/// # use beui::{expanding_arrow_button::ExpandingArrowButton, prelude::*};
/// ExpandingArrowButton::new("demo")
///     .label("Book a demo")
///     .on_click(|_, _, cx| cx.open_url("https://beui.dev"));
/// ```
#[derive(IntoElement)]
pub struct ExpandingArrowButton {
    id: ElementId,
    aria_label: Option<SharedString>,
    disabled: bool,
    focus: Option<FocusHandle>,
    children: Vec<AnyElement>,
    on_click: Option<OnClick>,
    style: StyleRefinement,
}

impl ExpandingArrowButton {
    /// `id` is unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            aria_label: None,
            disabled: false,
            focus: None,
            children: Vec::new(),
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    /// Adds a text child, and names the button for assistive technology.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.aria_label.get_or_insert_with(|| label.clone());
        self.child(text(label).tracking(-0.02).nowrap())
    }

    /// Names a button that has no [`label`](Self::label).
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Fades it, and takes no presses and no focus from Tab.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Uses this handle instead of one of its own, to focus the button from code.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Called for a click, and for Enter or Space while it has focus.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl ParentElement for ExpandingArrowButton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ExpandingArrowButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The arrow's pill at rest, and how far it stays from the button's edges.
const PILL: f32 = 52.;
const INSET: f32 = 6.;
const ARROWS: [f32; 5] = [1., 0.78, 0.54, 0.32, 0.16];
const CHEVRON: [f32; 2] = [20., 28.];

/// What keyboard focus shows around all three buttons.
fn focus_ring(cx: &App) -> [Shadow; 2] {
    let theme = cx.theme();
    [ring(2., theme.background), ring(4., theme.primary)]
}

/// The corners of a button whose caller may have changed them.
fn corner_radii(style: &StyleRefinement, usual: Pixels, window: &Window) -> Corners<Pixels> {
    let corners = &style.corner_radii;
    let radius = |corner: Option<gpui::AbsoluteLength>| {
        corner.map_or(usual, |corner| corner.to_pixels(window.rem_size()))
    };
    Corners {
        top_left: radius(corners.top_left),
        top_right: radius(corners.top_right),
        bottom_right: radius(corners.bottom_right),
        bottom_left: radius(corners.bottom_left),
    }
}

/// The caller's focus handle, or one that lives as long as the element.
fn focus_handle(focus: Option<FocusHandle>, window: &mut Window, cx: &mut App) -> FocusHandle {
    focus.unwrap_or_else(|| {
        window
            .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone()
    })
}

fn chevron(color: impl Into<Hsla>) -> gpui::Div {
    let color = color.into();
    let dots = [[4., 4.], [10., 9.], [16., 14.], [10., 19.], [4., 24.]];
    div()
        .relative()
        .w(px(CHEVRON[0]))
        .h(px(CHEVRON[1]))
        .children(dots.map(|[x, y]: [f32; 2]| {
            div()
                .absolute()
                .left(px(x - 2.))
                .top(px(y - 2.))
                .size_1()
                .rounded_full()
                .bg(color)
        }))
}

/// Where the arrows go in a pill `width` wide: `justify-around`, or from the start if they don't
/// fit.
fn arrow_offset(nth: usize, width: f32) -> f32 {
    const PADDING: f32 = 12.;
    let count = ARROWS.len() as f32;
    let room = (width - 2. * PADDING - count * CHEVRON[0]).max(0.) / count;
    PADDING + room / 2. + nth as f32 * (CHEVRON[0] + room)
}

impl RenderOnce for ExpandingArrowButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let Self {
            id,
            aria_label,
            disabled,
            focus,
            children,
            on_click,
            style,
        } = self;
        window.with_id(id.clone(), |window| {
            let reduced = motion::reduced_motion(cx);
            let pointer = pointer("pointer", window, cx);
            let bounds = bounds_tracker("bounds", window, cx);
            let focus = focus_handle(focus, window, cx);
            let ringed =
                crate::interaction::focus_visible("focus-visible", &focus, window, cx) && !disabled;
            let active = !disabled && (pointer.hovered || focus.is_focused(window));

            let whole = bounds.get(cx).map_or(288., |b| b.size.width.into());
            let target = if active { whole - 2. * INSET } else { PILL };
            let spring = if reduced {
                Transition::NONE
            } else {
                SPRING_LAYOUT_FROM_REST
            };
            let width = animated("width", target, spring, window, cx);

            let fade = |seconds: f32| {
                let seconds = if reduced { 0. } else { seconds };
                Transition::tween(seconds, Ease::OUT)
            };
            let on = |yes: bool| if yes { 1. } else { 0. };
            let resting = animated("resting", on(!active), fade(0.1), window, cx);
            let mut arrows = Vec::new();
            for (nth, ink) in ARROWS.into_iter().enumerate() {
                let delay = if active && !reduced {
                    0.04 + nth as f32 * 0.025
                } else {
                    0.
                };
                // beUI gives these no starting state, so they show for a moment as it mounts.
                let shown = animated_from(
                    ("arrow", nth),
                    [1., 0.],
                    [on(active), if active && !reduced { 0. } else { -6. }],
                    fade(0.18).delay(delay),
                    window,
                    cx,
                );
                let [opacity, x] = shown;
                if opacity > 0. {
                    arrows.push(
                        div()
                            .absolute()
                            .left(px(arrow_offset(nth, target) + x))
                            .child(chevron(alpha(rgb(0x0a0a0a), ink * opacity))),
                    );
                }
            }
            let crowded = !arrows.is_empty() && width < whole - 2. * INSET - 0.5;
            // `motion` stretches the pill to its size on the way, and what is in it along with it.
            let contents = effect(
                div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .h_full()
                    .w(px(target))
                    .flex()
                    .items_center()
                    .children(arrows)
                    .child(
                        div()
                            .absolute()
                            .left(px((target - CHEVRON[0]) / 2.))
                            .child(chevron(alpha(theme.primary, resting))),
                    ),
            )
            .transform(crate::Transform::new().scale_xy(width / target, 1.))
            .origin(0., 0.5);
            let mut pill = effect(
                div()
                    .relative()
                    .size_full()
                    .rounded(px(PILL / 2.))
                    .bg(theme.primary_foreground)
                    .child(contents),
            );
            if crowded {
                pill = pill.rounded(px(PILL / 2.)).clip();
            }

            let [opacity, x] = animated(
                "label",
                [on(!active), if active && !reduced { 6. } else { 0. }],
                fade(0.12),
                window,
                cx,
            );
            let pressed = pointer.pressed && !disabled && !reduced;
            let scale = if pressed { 0.97 } else { 1. };
            let scale = animated("scale", scale, SPRING_PRESS, window, cx);

            let mut button = div()
                .id(id)
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .h_16()
                .min_w_72()
                .rounded_full()
                .bg(theme.primary)
                .p_1p5()
                .text_color(theme.primary_foreground)
                .track_focus(&focus.tab_stop(!disabled))
                .role(Role::Button)
                .aria_disabled(disabled)
                .when_some(aria_label, |this, label| this.aria_label(label));
            button.style().refine(&style);
            button = pointer.track(button);
            if !disabled {
                button = button
                    .cursor(CursorStyle::PointingHand)
                    .when_some(on_click, |this, on_click| this.on_click(on_click));
            }
            let rings = ringed.then(|| focus_ring(cx)).into_iter().flatten();
            effect(
                button
                    .child(box_shadow(corner_radii(&style, px(9999.), window), rings))
                    .child(bounds.probe())
                    .child(
                        effect(
                            div()
                                .ml(px(76.))
                                .mr_5()
                                .type_lg()
                                .medium()
                                .whitespace_nowrap()
                                .children(children),
                        )
                        .opacity(opacity)
                        .transform(crate::Transform::new().translate(x, 0.)),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(INSET))
                            .top(px(INSET))
                            .bottom(px(INSET))
                            .w(px(width))
                            .child(pill),
                    ),
            )
            .transform(crate::Transform::new().scale(scale))
            .opacity(if disabled { 0.5 } else { 1. })
        })
    }
}

#[cfg(test)]
mod tests;
