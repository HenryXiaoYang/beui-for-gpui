//! Checkbox.

use crate::{
    interaction::focus_visible,
    prelude::*,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{CursorStyle, FocusHandle, Role, Toggled};

type OnChange = Box<dyn Fn(bool, &mut Window, &mut App)>;

const CHECK: &str = "M5 13l4 4L19 7";
const DASH: &str = "M6 12h12";

/// A checkbox whose mark draws itself. Clicking its label toggles it too.
///
/// It keeps its own state, starting from [`default_checked`](Self::default_checked). Pass
/// [`checked`](Self::checked) to keep the state yourself.
///
/// beUI's `labels` are left out: they only title the drawing of the mark.
///
/// ```
/// # use beui::{checkbox::Checkbox, prelude::*};
/// Checkbox::new("updates")
///     .label("Email me product updates")
///     .default_checked(true)
///     .on_change(|checked, _, _| println!("updates: {checked}"));
/// ```
#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    checked: Option<bool>,
    default_checked: bool,
    indeterminate: bool,
    disabled: bool,
    small: bool,
    label: Option<SharedString>,
    description: Option<SharedString>,
    aria_label: Option<SharedString>,
    aria_description: Option<SharedString>,
    focus: Option<FocusHandle>,
    on_change: Option<OnChange>,
    style: StyleRefinement,
}

impl Checkbox {
    /// An unchecked box without a label. Its state is kept under `id`, so it must be unique among
    /// its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: None,
            default_checked: false,
            indeterminate: false,
            disabled: false,
            small: false,
            label: None,
            description: None,
            aria_label: None,
            aria_description: None,
            focus: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Whether it is checked, for controlled use: it then only changes when you pass another value.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Whether it starts checked when it keeps its own state.
    pub fn default_checked(mut self, checked: bool) -> Self {
        self.default_checked = checked;
        self
    }

    /// Called with the new state when it is toggled, controlled or not.
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }

    /// Shows a dash, for a partly selected group. Announced as mixed.
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// Blocks toggling and dims the control.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// A smaller box with a thin border, for the rows of a menu.
    // Only some components use it.
    #[cfg_attr(not(feature = "all"), allow(dead_code))]
    pub(crate) fn small(mut self) -> Self {
        self.small = true;
        self
    }

    /// Text beside the box, which also names it for assistive technology.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Supporting text under the label, announced after the name.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Names a checkbox that has no visible label.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Announces a message shown elsewhere, such as a form error, with the control.
    pub fn aria_description(mut self, description: impl Into<SharedString>) -> Self {
        self.aria_description = Some(description.into());
        self
    }

    /// Uses your focus handle, to focus the checkbox from code.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }
}

impl Styled for Checkbox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let own = window.use_keyed_state("checked", cx, |_, _| self.default_checked);
            let checked = self.checked.unwrap_or(*own.read(cx));
            let marked = checked || self.indeterminate;

            let focus = self.focus.unwrap_or_else(|| {
                let own = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
                own.read(cx).clone()
            });
            let focus_visible =
                focus_visible("focus-visible", &focus, window, cx) && !self.disabled;

            // The label passes its hover on to the box, but not the press.
            let row = pointer("row", window, cx);
            let press = pointer("press", window, cx);
            let hovered = row.hovered || row.pressed && !row.pressed_by_key();
            let fade = Transition::css(0.2, Ease::TAILWIND);
            let (background, border, color) = if marked {
                (theme.primary, theme.primary, theme.primary_foreground)
            } else if self.small {
                (theme.background, theme.border_strong, theme.foreground)
            } else if hovered {
                (theme.background, theme.muted_foreground, theme.foreground)
            } else {
                let border = alpha(theme.muted_foreground, 0.5);
                (theme.background, border, theme.foreground)
            };
            let background = animated("background", background, fade, window, cx);
            let border = animated("border", border, fade, window, cx);
            let color = animated("color", color, fade, window, cx);
            let pressed = press.pressed || row.pressed_by_key();
            let pressed = pressed && !self.disabled && !motion::reduced_motion(cx);
            let scale = if pressed { 0.92 } else { 1. };
            let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);
            let check = mark(
                CHECK,
                checked && !self.indeterminate,
                0.3,
                color,
                window,
                cx,
            );
            let dash = mark(DASH, self.indeterminate, 0.2, color, window, cx);

            let (radius, line) = if self.small { (5., 1.) } else { (6., 2.) };
            let square = div()
                .id("box")
                .relative()
                .flex_none()
                .size(px(if self.small { 16. } else { 20. }))
                .rounded(px(radius))
                .border(px(line))
                .border_color(border)
                .bg(background)
                .when(focus_visible, |this| {
                    let rings = [ring(2., theme.background), ring(4., theme.ring)];
                    this.child(box_shadow(px(radius), rings).border(line))
                })
                .children(check)
                .children(dash);
            let square = effect(press.track(square))
                .transform(crate::Transform::new().scale(scale))
                .opacity(if self.disabled { 0.6 } else { 1. });

            let described = self.description.is_some();
            let name = self.aria_label.or_else(|| self.label.clone());
            let details = [self.aria_description, self.description.clone()];
            let details: Vec<_> = details.into_iter().flatten().collect();
            let words = (self.label.is_some() || described).then(|| {
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .gap_0p5()
                    .when(self.disabled, |this| this.opacity(0.6))
                    .children(self.label.map(|label| {
                        div()
                            .type_px(14., if described { 16. } else { 20. })
                            .text_color(theme.foreground)
                            .child(text(label))
                    }))
                    .children(self.description.map(|description| {
                        div()
                            .type_xs()
                            .text_color(theme.muted_foreground)
                            .child(text(description))
                    }))
            });

            let mut root = row
                .track(div().id(id))
                .flex()
                .gap_3()
                .map(|this| {
                    if described {
                        this.items_start()
                    } else {
                        this.items_center()
                    }
                })
                // Also while disabled, so that Tab goes on from here if it had focus.
                .track_focus(&focus.tab_index(0).tab_stop(!self.disabled))
                .role(Role::CheckBox)
                .aria_disabled(self.disabled)
                .aria_toggled(match (self.indeterminate, checked) {
                    (true, _) => Toggled::Mixed,
                    (_, true) => Toggled::True,
                    _ => Toggled::False,
                })
                .when_some(name, |this, name| this.aria_label(name))
                .when(!details.is_empty(), |this| {
                    this.aria_description(details.join(" "))
                })
                .child(square)
                .children(words);
            root.style().refine(&self.style);
            if self.disabled {
                return root.cursor(CursorStyle::OperationNotAllowed);
            }
            root.cursor(CursorStyle::PointingHand)
                .on_click(move |_, window, cx| {
                    // A press can come before the last one has been drawn.
                    let next = !self.checked.unwrap_or(*own.read(cx));
                    if self.checked.is_none() {
                        own.write(cx, next);
                    }
                    if let Some(on_change) = &self.on_change {
                        on_change(next, window, cx);
                    }
                })
        })
    }
}

#[cfg(test)]
mod tests;

/// A mark that draws itself as it comes and blurs as it goes. `None` once it has gone.
fn mark(
    path: &'static str,
    shown: bool,
    draw: f32,
    color: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> Option<crate::Effect> {
    window.with_id(path, |window| {
        let (fade, draw) = if motion::reduced_motion(cx) {
            (Transition::NONE, Transition::NONE)
        } else {
            (
                Transition::tween(0.16, Ease::OUT),
                Transition::tween(draw, Ease::OUT).delay(0.04),
            )
        };
        let progress = animated("shown", f32::from(u8::from(shown)), fade, window, cx);
        let mounted = shown || progress > 0.;
        // Once it has gone, the drawing and the blur are ready for the next time.
        let (drawn, blur, draw, fade) = if mounted {
            (1., if shown { 0. } else { 4. }, draw, fade)
        } else {
            (0., 0., Transition::NONE, Transition::NONE)
        };
        let drawn = animated("drawn", drawn, draw, window, cx);
        let blur = animated("blur", blur, fade, window, cx);
        mounted.then(|| {
            let mark = drawing(move |bounds, window, _| {
                SvgPath::parse(path).stroke(
                    Stroke::round(3.).trim(0., drawn),
                    Placement::fit(bounds, 24., 24.),
                    color,
                    window,
                );
            });
            effect(mark.absolute().left_0p5().top_0p5().size_3())
                .opacity(progress)
                .transform(crate::Transform::new().scale(0.5 + 0.5 * progress))
                .blur(blur)
        })
    })
}
