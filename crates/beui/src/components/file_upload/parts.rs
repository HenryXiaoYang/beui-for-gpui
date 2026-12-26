//! Pieces that both ways of uploading share.

use crate::{
    interaction::focus_visible,
    prelude::*,
    shadow::{Shadow, browser_ring},
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{ClickEvent, CursorStyle, FocusHandle, Role};
use std::collections::HashMap;

/// A handle that stays with the element, and is skipped by Tab when `enabled` is off.
pub(super) fn focus_handle(enabled: bool, window: &mut Window, cx: &mut App) -> FocusHandle {
    let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
    focus.read(cx).clone().tab_index(0).tab_stop(enabled)
}

/// The focus of the dropzone, and of the last button in each row.
pub(super) struct Stops {
    dropzone: FocusHandle,
    /// With the places of the rows.
    rows: HashMap<SharedString, (usize, FocusHandle)>,
}

impl Stops {
    pub fn new(cx: &mut App) -> Self {
        Self {
            dropzone: cx.focus_handle(),
            rows: HashMap::new(),
        }
    }

    pub fn dropzone(&self, enabled: bool) -> FocusHandle {
        self.dropzone.clone().tab_index(0).tab_stop(enabled)
    }

    pub fn row(&self, id: &SharedString) -> Option<FocusHandle> {
        let (_, focus) = self.rows.get(id)?;
        Some(focus.clone().tab_index(0).tab_stop(true))
    }

    /// Keeps up with the rows that show. When the one with the focus is gone, the one that took its
    /// place gets it, or the one before, or the dropzone.
    pub fn follow<'a>(
        &mut self,
        ids: impl IntoIterator<Item = &'a SharedString, IntoIter: Clone>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let ids = ids.into_iter();
        let place = |id| self.rows.get(id).map(|(place, _)| *place);
        let same = ids
            .clone()
            .enumerate()
            .all(|(at, id)| place(id) == Some(at));
        if same && ids.clone().count() == self.rows.len() {
            return;
        }
        let rows = ids.enumerate().map(|(at, id)| {
            let known = self.rows.remove(id);
            let (before, focus) = known.unwrap_or_else(|| (usize::MAX, cx.focus_handle()));
            (id.clone(), before, (at, focus))
        });
        let rows: Vec<_> = rows.collect();
        let mut gone = self.rows.values();
        if let Some((lost, _)) = gone.find(|(_, focus)| focus.is_focused(window)) {
            let stayed = rows.iter().filter(|(_, before, _)| *before != usize::MAX);
            let next = stayed.clone().filter(|(_, before, _)| before > lost);
            let next = next.min_by_key(|(_, before, _)| *before);
            let next = next.or_else(|| stayed.max_by_key(|(_, before, _)| *before));
            let next = next.map_or(&self.dropzone, |(_, _, (_, focus))| focus);
            let next = next.clone();
            window.defer(cx, move |window, cx| next.focus(window, cx));
        }
        self.rows = rows.into_iter().map(|(id, _, row)| (id, row)).collect();
    }
}

/// Tailwind's `ring-2 ring-offset-2`.
pub(super) fn offset_ring(cx: &App) -> [Shadow; 2] {
    let theme = cx.theme();
    [ring(2., theme.background), ring(4., theme.ring)]
}

/// A 1px dashed border for its parent, which must have a transparent one. The dashes are the ones
/// Chrome draws: three long, with gaps near two that make them fit.
pub(super) fn dashes(radius: f32, color: Hsla) -> impl IntoElement {
    drawing(move |bounds, window, _| {
        let (w, h) = (
            f32::from(bounds.size.width) - 1.,
            f32::from(bounds.size.height) - 1.,
        );
        let r = (radius - 0.5).min(w / 2.).min(h / 2.);
        if r < 0. {
            return;
        }
        let (right, bottom) = (0.5 + w, 0.5 + h);
        let outline = SvgPath::builder()
            .move_to(0.5 + r, 0.5)
            .line_to(right - r, 0.5)
            .arc_to(r, r, false, true, [right, 0.5 + r])
            .line_to(right, bottom - r)
            .arc_to(r, r, false, true, [right - r, bottom])
            .line_to(0.5 + r, bottom)
            .arc_to(r, r, false, true, [0.5, bottom - r])
            .line_to(0.5, 0.5 + r)
            .arc_to(r, r, false, true, [0.5 + r, 0.5])
            .build();
        let gap = dash_gap(outline.length());
        let stroke = Stroke::new(1.).dash(DASH, gap, 0.);
        outline.stroke(stroke, Placement::at(bounds.origin, 1.), color, window);
    })
    .absolute()
    .inset(px(-1.))
}

const DASH: f32 = 3.;
const GAP: f32 = 2.;

/// The gap nearest to 2 with which whole dashes go round.
fn dash_gap(length: f32) -> f32 {
    let fewest = (length / (DASH + GAP)).floor().max(1.);
    let gap = |count: f32| (length - count * DASH) / count;
    let (wide, narrow) = (gap(fewest), gap(fewest + 1.));
    if narrow <= 0. || (wide - GAP).abs() < (narrow - GAP).abs() {
        wide
    } else {
        narrow
    }
}

/// How a [`RoundButton`] gives way.
#[derive(Clone, Copy)]
pub(super) enum Press {
    /// Tailwind's `active:scale-95`, which nothing animates.
    Snap,
    /// `motion`'s `whileTap`, on a spring.
    Spring(f32),
}

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A round button with an icon.
#[derive(IntoElement)]
pub(super) struct RoundButton {
    id: ElementId,
    role: Role,
    label: SharedString,
    icon: AnyElement,
    size: f32,
    background: Hsla,
    color: Hsla,
    hover: (Hsla, Hsla),
    press: Press,
    offset: bool,
    raised: bool,
    focus: Option<FocusHandle>,
    on_click: Option<OnClick>,
}

impl RoundButton {
    pub fn new(
        id: impl Into<ElementId>,
        label: SharedString,
        icon: impl IntoElement,
        size: f32,
        cx: &App,
    ) -> Self {
        let theme = cx.theme();
        Self {
            id: id.into(),
            role: Role::Button,
            label,
            icon: icon.into_any_element(),
            size,
            background: gpui::transparent_black(),
            color: theme.muted_foreground,
            hover: (theme.muted, theme.foreground),
            press: Press::Snap,
            offset: false,
            raised: false,
            focus: None,
            on_click: None,
        }
    }

    pub fn link(mut self) -> Self {
        self.role = Role::Link;
        self
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = color;
        self
    }

    /// Floats on what is below it.
    pub fn raised(mut self, cx: &App) -> Self {
        let theme = cx.theme();
        self.background = theme.background;
        self.color = theme.foreground;
        self.hover = (theme.muted, theme.foreground);
        self.raised = true;
        self
    }

    /// The inverted look of a main action.
    pub fn solid(mut self, cx: &App) -> Self {
        let theme = cx.theme();
        self.background = theme.primary;
        self.color = theme.primary_foreground;
        self.hover = (self.background, self.color);
        self.offset = true;
        self
    }

    /// In place of a focus of its own.
    pub fn focus(mut self, focus: Option<FocusHandle>) -> Self {
        self.focus = focus;
        self
    }

    /// The background and the color under the pointer.
    pub fn hover(mut self, background: Hsla, color: Hsla) -> Self {
        self.hover = (background, color);
        self
    }

    pub fn press(mut self, press: Press) -> Self {
        self.press = press;
        self
    }

    pub fn on_click(mut self, on_click: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(move |_, window, cx| on_click(window, cx)));
        self
    }
}

impl RenderOnce for RoundButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let pointer = pointer("pointer", window, cx);
            let (background, color) = if pointer.hovered {
                self.hover
            } else {
                (self.background, self.color)
            };
            let background = animated("background", background, Transition::CSS, window, cx);
            let color = animated("color", color, Transition::CSS, window, cx);
            let scale = match self.press {
                Press::Snap if pointer.pressed => 0.95,
                Press::Snap => 1.,
                Press::Spring(scale) => {
                    let held = pointer.pressed && !motion::reduced_motion(cx);
                    let scale = if held { scale } else { 1. };
                    animated("scale", scale, motion::SPRING_PRESS, window, cx)
                }
            };
            let focus = self.focus.unwrap_or_else(|| focus_handle(true, window, cx));
            let radius = px(self.size / 2.);
            let theme = *cx.theme();
            let ringed = focus_visible("ring", &focus, window, cx);
            let around = match self.press {
                Press::Snap => ringed.then(|| browser_ring(radius, 0.).into_any_element()),
                Press::Spring(_) => {
                    let rings = match (ringed, self.offset, self.raised) {
                        (true, true, _) => offset_ring(cx).to_vec(),
                        (true, false, _) => vec![ring(2., theme.ring)],
                        (false, _, true) => vec![ring(1., alpha(theme.border, 0.7))],
                        (false, _, false) => Vec::new(),
                    };
                    let shade = alpha(gpui::black(), 0.1);
                    let below = [
                        shadow(0., 20., 25., -5., shade),
                        shadow(0., 8., 10., -6., shade),
                    ];
                    let below = below.into_iter().filter(|_| self.raised);
                    let shadows = rings.into_iter().chain(below);
                    Some(box_shadow(radius, shadows).into_any_element())
                }
            };
            let button = div()
                .id(id)
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(self.size))
                .rounded(radius)
                .bg(background)
                .text_color(color)
                .role(self.role)
                .aria_label(self.label)
                .cursor(CursorStyle::PointingHand)
                .track_focus(&focus)
                .children(around)
                .child(self.icon)
                .when_some(self.on_click, |this, on_click| this.on_click(on_click));
            effect(pointer.track(button)).transform(crate::Transform::new().scale(scale))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_dashes_go_round() {
        for length in [62., 99.7, 1204.3] {
            let gap = dash_gap(length);
            let count = length / (DASH + gap);
            assert!((count - count.round()).abs() < 1e-3, "{count} dashes");
            assert!((gap - GAP).abs() < 1., "{gap}");
        }
    }
}
