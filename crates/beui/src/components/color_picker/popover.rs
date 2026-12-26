//! The trigger, whose color chip grows into the area, and the panel around it.

use super::{
    ColorPickerArea, ColorPickerContext,
    surface::{Fill, Surface},
};
use crate::{
    Transform,
    interaction::focus_visible,
    overlay::{Align, Dismiss, overlay},
    prelude::*,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{Bounds, CursorStyle, Role, accesskit::HasPopup};

/// How long the chip takes to become the area, and back.
pub(super) const MORPH_SECONDS: f32 = 0.5;

/// `{ type: "spring", duration: 0.5, bounce: 0.2 }`.
pub(super) fn morph() -> Transition {
    Transition::spring_for(MORPH_SECONDS, 0.2)
}

const CHIP: f32 = 24.;
/// The panel's width and distances to the trigger and the window's edges.
const WIDTH: f32 = 288.;
const GAP: f32 = 8.;
const GUTTER: f32 = 8.;
/// When the panel's contents start to appear, and how much later each row does.
const DELAY: f32 = 0.1;
const STAGGER: f32 = 0.035;

/// The box `grown` of the way from the chip to the area.
pub(super) fn grown_box(chip: Bounds<Pixels>, area: Bounds<Pixels>, grown: f32) -> Bounds<Pixels> {
    let mix = |a: Pixels, b: Pixels| a + (b - a) * grown;
    Bounds::new(
        point(mix(chip.left(), area.left()), mix(chip.top(), area.top())),
        size(
            mix(chip.size.width, area.size.width).max(px(0.)),
            mix(chip.size.height, area.size.height).max(px(0.)),
        ),
    )
}

/// Opens the panel. Shows the color and, unless it is given children, its hex.
#[derive(IntoElement)]
pub struct ColorPickerTrigger {
    context: ColorPickerContext,
    aria_label: Option<SharedString>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl ColorPickerTrigger {
    /// `picker` is what the closure of [`ColorPicker::trigger`](super::ColorPicker::trigger) is
    /// given. Pass the function itself there: `.trigger(ColorPickerTrigger::new)`.
    pub fn new(picker: &ColorPickerContext) -> Self {
        Self {
            context: picker.clone(),
            aria_label: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Names the button for assistive technology. The hex by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}

impl ParentElement for ColorPickerTrigger {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ColorPickerTrigger {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ColorPickerTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        window.with_id("trigger", |window| {
            let theme = *cx.theme();
            let context = self.context;
            let picker = &context.0;
            let pointer = pointer("pointer", window, cx);
            let ringed = focus_visible("focus-visible", &picker.trigger_focus, window, cx);
            let border = if pointer.hovered && !picker.disabled {
                alpha(theme.foreground, 0.2)
            } else {
                theme.border
            };
            let border = animated("border", border, Transition::CSS, window, cx);

            let chip = div()
                .relative()
                .flex_none()
                .size(px(CHIP))
                .child(picker.chip.probe())
                // Its empty socket while it is out being the area.
                .child(socket(alpha(theme.foreground, 0.2)).cover())
                .when(!picker.open, |this| this.child(chip(&context, cx)));
            let contents = if self.children.is_empty() {
                vec![hex_label(&context.hex(), window, cx).into_any_element()]
            } else {
                self.children
            };

            let mut button = pointer
                .track(div().id("trigger"))
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .h_10()
                .gap_2p5()
                .pl_2()
                .pr_4()
                .rounded_full()
                .border_1()
                .border_color(border)
                .bg(theme.background)
                .type_sm()
                .text_color(theme.foreground)
                .role(Role::Button)
                .aria_label(self.aria_label.unwrap_or_else(|| context.hex()))
                .aria_expanded(picker.open)
                .aria({
                    let disabled = picker.disabled;
                    move |node| {
                        node.set_has_popup(HasPopup::Dialog);
                        if disabled {
                            node.set_disabled();
                        }
                    }
                });
            button.style().refine(&self.style);
            let mut button = button
                .when(ringed, |this| {
                    this.child(box_shadow(px(20.), [ring(2., theme.ring)]).border(1.))
                })
                .child(chip)
                .children(contents);
            if picker.disabled {
                button = button.cursor(CursorStyle::OperationNotAllowed);
            } else {
                let open = picker.open;
                let toggled = context.clone();
                button = button
                    .track_focus(&picker.trigger_focus.clone().tab_index(0).tab_stop(true))
                    .cursor(CursorStyle::PointingHand)
                    .on_click(move |_, window, cx| toggled.set_open(!open, window, cx));
            }
            // Measured with its border, which a probe inside of it would leave out.
            div()
                .relative()
                .flex_none()
                .child(picker.trigger.probe())
                .child(button)
        })
    }
}

/// The color chip, on its way back from the area after that closed.
fn chip(context: &ColorPickerContext, cx: &App) -> AnyElement {
    let picker = &context.0;
    let color = context.rgba();
    let area = picker.area.get(cx);
    let (Some(gone), Some(area)) = (picker.closing, area) else {
        return Surface::new(Fill::Flat, color, CHIP / 2.)
            .cover()
            .into_any_element();
    };
    let morph = picker.morph;
    let mut surface = Surface::new(Fill::Chip, color, CHIP / 2.);
    surface.opacity = motion::crossfade(gone).0;
    drawing(move |bounds, window, _| {
        let to = grown_box(bounds, area, morph);
        surface.scale = [to.size.width, to.size.height].map(|side| f32::from(side) / CHIP);
        surface.paint(to, window);
    })
    .cover()
    .into_any_element()
}

/// A dashed circle, with the 14 dashes Chrome fits into it.
fn socket(color: Hsla) -> gpui::Canvas<()> {
    drawing(move |bounds, window, _| {
        SvgPath::parse("M12 .5a11.5 11.5 0 0 1 0 23a11.5 11.5 0 0 1 0 -23").stroke(
            Stroke::new(1.).dash(3., (std::f32::consts::TAU * 11.5 - 42.) / 14., 0.),
            Placement::fit(bounds, CHIP, CHIP),
            color,
            window,
        );
    })
}

/// The hex beside the chip, whose width springs to the text instead of jumping as the hex gains
/// or drops its alpha.
fn hex_label(hex: &str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    let reduce = motion::reduced_motion(cx);
    let (color, alpha) = hex.split_at(hex.len().min(7));
    let translucent = !alpha.is_empty();
    // Shown while it leaves, when the hex has none any more.
    let last = window.use_keyed_state("alpha-text", cx, |_, _| SharedString::default());
    if translucent {
        let alpha = SharedString::from(alpha.to_uppercase());
        last.update(cx, |last, _| *last = alpha);
    }

    let row = bounds_tracker("hex", window, cx);
    let width = row.get(cx).map(|row| f32::from(row.size.width).round());
    let glide = if reduce {
        Transition::NONE
    } else {
        motion::SPRING_LAYOUT
    };
    let width = width.map(|width| animated("width", width, glide, window, cx));

    let shown = if translucent { 1. } else { 0. };
    let fade = if translucent {
        motion::SPRING_LAYOUT
    } else {
        Transition::tween(0.12, Ease::CSS_OUT)
    };
    let shown = animated("alpha", shown, fade, window, cx);
    let suffix = (translucent || shown > 0.).then(|| {
        let suffix = div()
            .text_color(muted)
            .child(text(last.read(cx).clone()).nowrap().tabular())
            // It leaves the row at once and fades where it was.
            .when(!translucent, |this| this.absolute().top_0().left_full());
        let away = if reduce { 0. } else { 1. - shown };
        effect(suffix)
            .opacity(shown)
            .blur(3. * away)
            .transform(Transform::new().translate(if translucent { -4. * away } else { 0. }, 0.))
    });
    div()
        .flex()
        .flex_none()
        .overflow_hidden()
        .when_some(width, |this, width| this.w(px(width)))
        .child(
            div()
                .relative()
                .flex()
                .flex_none()
                .mono()
                .child(row.probe())
                .child(text(color.to_uppercase()).nowrap().tabular())
                .children(suffix),
        )
}

/// The panel that a [`ColorPickerTrigger`] opens under itself. It closes on Escape and on a press
/// outside of it.
///
/// Its [`area`](Self::area) grows out of the trigger's chip, and its children follow one after
/// another. `Styled` applies to the panel.
#[derive(IntoElement)]
pub struct ColorPickerContent {
    context: ColorPickerContext,
    align: Align,
    aria_label: Option<SharedString>,
    area: Option<ColorPickerArea>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl ColorPickerContent {
    /// `picker` is what the closure of [`ColorPicker::child`](super::ColorPicker::child) is given.
    /// The panel is 288px wide and only shows while the picker has a [`ColorPickerTrigger`], which
    /// it is placed by.
    pub fn new(picker: &ColorPickerContext) -> Self {
        Self {
            context: picker.clone(),
            align: Align::Start,
            aria_label: None,
            area: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// The edge of the trigger that the panel lines up with: its start by default, or its end.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Names the panel for assistive technology,
    /// [`ColorPickerLabels::dialog`](super::ColorPickerLabels::dialog) by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Puts a [`ColorPickerArea`] at the top of the panel, which grows out of the trigger's chip.
    /// Added as a child it fades in like the rest.
    pub fn area(mut self, mut area: ColorPickerArea) -> Self {
        area.morphs = true;
        self.area = Some(area);
        self
    }
}

impl ParentElement for ColorPickerContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ColorPickerContent {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Where the panel starts so that it stays on screen.
fn left(trigger: Bounds<Pixels>, width: Pixels, view: Pixels, align: Align) -> Pixels {
    let left = match align {
        Align::Start => trigger.left(),
        Align::Center => trigger.center().x - width / 2.,
        Align::End => trigger.right() - width,
    };
    left.min(view - px(GUTTER) - width).max(px(GUTTER))
}

impl RenderOnce for ColorPickerContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        window.with_id("content", |window| {
            let context = self.context;
            let picker = &context.0;
            let reduce = motion::reduced_motion(cx);
            let open = picker.open;
            self::focus(&context, window, cx);
            // As long as what takes longest to leave.
            let leave = if reduce || self.area.is_none() {
                DELAY + 0.16
            } else {
                MORPH_SECONDS
            };
            let leave = Transition::tween(leave, Ease::LINEAR);
            let present = presence("panel", open, Transition::NONE, leave, window, cx);
            let trigger = picker.trigger.get(cx);
            let (Some(_), Some(trigger)) = (present, trigger) else {
                picker.state.update(cx, |state, _| state.hop = None);
                return gpui::Empty.into_any_element();
            };
            let theme = *cx.theme();
            let target = if open { 1. } else { 0. };

            let fade = Transition::tween(0.16, Ease::OUT).delay(DELAY);
            let shown = animated_from("surface", 0., target, fade, window, cx);
            let drop = shadow(0., 12., 32., -8., alpha(gpui::black(), 0.25));
            // On a layer of its own, so that the growing area doesn't fade with it.
            let surface = effect(
                div()
                    .cover()
                    .rounded_2xl()
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.background)
                    .child(box_shadow(px(16.), [drop]).border(1.)),
            )
            .opacity(shown);

            let rows: Vec<_> = self
                .children
                .into_iter()
                .enumerate()
                .map(|(i, child)| {
                    let delay = DELAY + (i + 1) as f32 * STAGGER;
                    let enter = motion::SPRING_LAYOUT.delay(delay);
                    let exit = Transition::tween(0.1, Ease::CSS_OUT);
                    let fade = if open { enter } else { exit };
                    let shown = animated_from(("shown", i), 0., target, fade, window, cx);
                    // Leaving, a row fades where it is.
                    let entered = animated_from(("entered", i), 0., 1., enter, window, cx);
                    let away = if reduce { 0. } else { 1. - entered };
                    effect(div().child(child))
                        .opacity(shown)
                        .blur(4. * away)
                        .transform(Transform::new().translate(0., -6. * away))
                })
                .collect();

            let bounds = bounds_tracker("bounds", window, cx);
            let width = bounds.get(cx).map_or(px(WIDTH), |bounds| bounds.size.width);
            let view = window.viewport_size().width;
            let handle = window
                .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
                .read(cx)
                .clone();
            let mut panel = div()
                .id("panel")
                .absolute()
                .left(left(trigger, width, view, self.align))
                .top(trigger.bottom() + px(GAP))
                .w(px(WIDTH))
                .flex()
                .flex_col()
                .gap_3()
                .p_3()
                .track_focus(&handle)
                .role(Role::Dialog)
                .aria_label(self.aria_label.unwrap_or(picker.labels.dialog.clone()));
            panel.style().refine(&self.style);
            let panel = panel
                .when(open, |this| this.occlude())
                .child(bounds.probe())
                .child(surface)
                .children(self.area)
                .children(rows)
                // Nothing in it can be pressed any more.
                .when(!open, |this| this.child(div().cover().occlude()));
            let mut layer = overlay("overlay", panel);
            if open {
                let dismissed = context.clone();
                layer = layer.panel(&bounds).ignore(&picker.trigger).on_dismiss(
                    move |reason, window, cx| {
                        if reason != Dismiss::Escape || !dismissed.drop_draft(cx) {
                            dismissed.set_open(false, window, cx);
                        }
                    },
                );
            }
            layer.into_any_element()
        })
    }
}

/// Hands the focus to the first control as the panel opens, and back to the trigger when it
/// closes with the focus inside. A panel that starts open leaves the focus alone.
fn focus(context: &ColorPickerContext, window: &mut Window, cx: &mut App) {
    let open = context.0.open;
    let was_open = window.use_keyed_state("was-open", cx, |_, _| open);
    if was_open.update(cx, |was_open, _| std::mem::replace(was_open, open)) == open {
        return;
    }
    let panel = window
        .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let trigger = context.0.trigger_focus.clone();
    // Asked now, because once it is closing its controls can't have the focus.
    let returns = panel.contains_focused(window, cx) || window.focused(cx).is_none();
    // Opening, it can take the focus once it has been painted.
    window.on_next_frame(move |window, cx| {
        if open {
            panel.focus(window, cx);
            window.focus_next(cx);
        } else if returns {
            trigger.focus(window, cx);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_stays_on_screen() {
        let trigger = |x: f32| Bounds::new(point(px(x), px(0.)), size(px(120.), px(40.)));
        let at = |x, align| f32::from(left(trigger(x), px(288.), px(400.), align));
        assert_eq!(at(20., Align::Start), 20.);
        assert_eq!(at(140., Align::Start), 104.);
        assert_eq!(at(20., Align::End), 8.);
        assert_eq!(at(272., Align::End), 104.);
        assert_eq!(at(200., Align::End), 32.);
    }
}
