//! Choosing one of several options.

mod list;
mod morph;

pub use list::SelectItem;
pub use morph::MorphSelect;

use crate::{
    Transform,
    interaction::{BoundsTracker, focus_visible},
    modal::inert,
    overlay::{Align, Dismiss, Overlay, Side, overlay},
    prelude::*,
    shared::menu::{Placed, Placement, VIEWPORT_PADDING, floating, place, rounded},
    vector::{self, SvgPath, drawing},
};
use gpui::{Corners, Div, FontWeight, Role, Stateful, TextAlign, accesskit::HasPopup};
use list::{Common, Control, OnOpenChange, forward};
use morph::Surface;
use std::rc::Rc;

/// The trigger is a pill, half its height round.
const TRIGGER_RADIUS: f32 = 20.;
const PANEL_RADIUS: f32 = 16.;
/// The height of the label's line.
const LINE: f32 = 20.;
/// How far the open panel is from the trigger once it has pulled away.
const GAP: f32 = 8.;
/// The panel starts as a thin lip at the trigger's edge.
const LIP: f32 = 8.;
const CLOSE: Transition = Transition::tween(0.15, Ease::OUT);
const ROWS_IN: Transition = Transition::tween(0.12, Ease::OUT);
const ROWS_OUT: Transition = Transition::tween(0.08, Ease::OUT);
/// How far above their place the options come from.
const RISE: f32 = 4.;
/// The old label leaves faster than the new one comes, and a blur hides that they overlap.
const LABEL_IN: Transition = Transition::tween(0.18, Ease::OUT);
const LABEL_OUT: Transition = Transition::tween(0.12, Ease::OUT);
/// A plain fade.
const FADE: Transition = Transition::tween(0.12, Ease::CSS_OUT);

type TriggerContent = Box<dyn FnOnce(AnyElement, &mut Window, &mut App) -> AnyElement>;

/// A button that shows the chosen option and unfolds a list of all of them. The list grows out of
/// the button's edge and then pulls away from it. Opened or closed by a key it does so at once.
///
/// The arrow keys, Home, End and typing move between options. The list opens above the button
/// when there is more room, and scrolls when there is too little.
///
/// `Styled` applies to the box around the button. The button fills it, and it fills its parent
/// unless you give it a width.
///
/// ```
/// # use beui::{prelude::*, select::{Select, SelectItem}};
/// Select::new("framework")
///     .placeholder("Pick a framework")
///     .item(SelectItem::new("next").label("Next.js"))
///     .item(SelectItem::new("astro").label("Astro"))
///     .default_value("next")
///     .on_change(|value, _, _| println!("{value}"));
/// ```
#[derive(IntoElement)]
pub struct Select {
    common: Common,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OnOpenChange>,
    list_height: Option<Pixels>,
    trigger: StyleRefinement,
    trigger_content: Option<TriggerContent>,
    panel: StyleRefinement,
}

impl Select {
    /// `id` is unique among its siblings: the chosen value is kept under it. Nothing is chosen at
    /// first.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            common: Common::new(id.into()),
            open: None,
            default_open: false,
            on_open_change: None,
            list_height: None,
            trigger: StyleRefinement::default(),
            trigger_content: None,
            panel: StyleRefinement::default(),
        }
    }

    /// Whether the list is open, for controlled use, such as to keep only one of several open.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether the list starts open when it isn't controlled.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Called with the new state when the list opens or closes, or asks to when controlled.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Scrolls the options within this height, even if there is room for more of them.
    pub fn list_height(mut self, height: impl Into<Pixels>) -> Self {
        self.list_height = Some(height.into());
        self
    }

    /// Styles the button: `.trigger_style(|trigger| trigger.h_9())`. Its corners are its own.
    pub fn trigger_style(
        mut self,
        change: impl FnOnce(StyleRefinement) -> StyleRefinement,
    ) -> Self {
        self.trigger = change(self.trigger);
        self
    }

    /// Puts more than the value into the button. The function gets the value to place, which fills
    /// the room it is given in a row.
    pub fn trigger_content<E: IntoElement>(
        mut self,
        content: impl FnOnce(AnyElement, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.trigger_content = Some(Box::new(move |value, window, cx| {
            content(value, window, cx).into_any_element()
        }));
        self
    }

    /// Styles the list's panel: `.panel_style(|panel| panel.max_h(px(240.)))`. It is as wide as the
    /// button unless you say otherwise.
    pub fn panel_style(mut self, change: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.panel = change(self.panel);
        self
    }
}

forward!(Select);

/// Where `at` is between 0 and 1 as it goes from `from` to `to`.
fn part(at: f32, from: f32, to: f32) -> f32 {
    ((at - from) / (to - from)).clamp(0., 1.)
}

/// How round the edges of trigger and panel that face each other are. The trigger's goes flat, and
/// both round off as they pull apart.
fn near_radii(progress: f32) -> (f32, f32) {
    let trigger = if progress < 0.4 {
        1. - part(progress, 0., 0.2)
    } else {
        part(progress, 0.4, 1.)
    };
    (
        TRIGGER_RADIUS * trigger,
        PANEL_RADIUS * part(progress, 0.4, 1.),
    )
}

/// `near` for the corners at the trigger, which is above the panel unless `above`.
fn corners(far: f32, near: f32, above: bool) -> Corners<Pixels> {
    let (top, bottom) = if above { (far, near) } else { (near, far) };
    Corners {
        top_left: px(top),
        top_right: px(top),
        bottom_right: px(bottom),
        bottom_left: px(bottom),
    }
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let common = self.common;
        window.with_id(common.id.clone(), |window| {
            let on_open_change = self.on_open_change;
            let anchor = bounds_tracker("trigger", window, cx);
            let grows = self.list_height.is_none().then(|| anchor.clone());
            let (open, default_open) = (self.open, self.default_open);
            let control = common.control(open, default_open, on_open_change, grows, window, cx);
            let open = control.open;
            let bounds = bounds_tracker("panel", window, cx);
            let reduce = motion::reduced_motion(cx);
            let instant = control.instant(cx);
            let (unfold, reveal) = match (instant, reduce, open) {
                (true, ..) => (Transition::NONE, Transition::NONE),
                (_, true, _) => (FADE, Transition::NONE),
                (_, _, true) => (Transition::spring_visual(0.2, 0.12), ROWS_IN),
                (_, _, false) => (CLOSE, ROWS_OUT),
            };
            let target = if open { 1. } else { 0. };
            let progress = animated("progress", target, unfold, window, cx);
            let rows = animated("rows", target, reveal, window, cx);
            let highlight = control.highlight(window, cx);
            let held = window.use_keyed_state("placement", cx, |_, _| None::<Placement>);
            let above = held.read(cx).is_some_and(|at| at.side == Side::Top);

            let label = common.chosen(&control);
            let chosen = label.is_some();
            let label = label.unwrap_or(common.placeholder);
            let name = Name::new(common.label, &label);
            let value = value(label, chosen, common.tabular, instant, window, cx);
            let value = match self.trigger_content {
                Some(content) => content(value, window, cx),
                None => value,
            };
            let (near, turn) = match (reduce, open) {
                (true, true) => (TRIGGER_RADIUS, 180.),
                (true, false) => (TRIGGER_RADIUS, 0.),
                _ => (near_radii(progress).0, 180. * progress.clamp(0., 1.)),
            };
            let trigger = Trigger {
                radii: corners(TRIGGER_RADIUS, near, !above),
                turn,
                disabled: common.disabled,
                name: name.clone(),
                style: self.trigger,
                surface: None,
            };
            let trigger = trigger
                .render(value, &control, window, cx)
                .child(border_box(&anchor));

            let layer = (open || progress != 0.).then(|| {
                let theme = *cx.theme();
                let far = PANEL_RADIUS;
                let near = if reduce { far } else { near_radii(progress).1 };
                let radii = corners(far, near, above);
                let shade = shadow(0., 8., 24., -8., gpui::black().opacity(0.16));
                let width = anchor.get(cx).map_or(px(0.), |anchor| anchor.size.width);
                let scroll = control.scroll(cx);
                let mut list = div()
                    .id("rows")
                    .flex()
                    .flex_col()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .children(control.rows(
                        common.items,
                        (&highlight, alpha(theme.foreground, 0.07)),
                        common.tabular,
                        window,
                        cx,
                    ));
                let list = match self.list_height {
                    Some(height) => {
                        list = list.max_h(height);
                        div().flex().flex_col().min_h_0().p_2().child(list)
                    }
                    None => div().flex().flex_col().min_h_0().child(list.p_2()),
                };
                let rows = if reduce { 1. } else { rows };
                let mut list = effect(list)
                    .opacity(rows)
                    .transform(Transform::new().translate(0., -RISE * (1. - rows)));
                // Options only reach the rounded corners when there are too many of them.
                if scroll.max_offset().y > px(0.) {
                    list = list
                        .rounded(corners(far - 1., (near - 1.).max(0.), above))
                        .clip();
                }
                let keys = control.clone();
                let mut panel = div()
                    .id("panel")
                    .relative()
                    .flex()
                    .flex_col()
                    .min_h_0()
                    .w(width)
                    .max_w(window.viewport_size().width - VIEWPORT_PADDING * 2.)
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.background)
                    // It hangs in the tree by its button, whose text style it must not take.
                    .font_family(crate::font::SANS)
                    .font_weight(FontWeight::NORMAL)
                    .text_align(TextAlign::Left)
                    .role(Role::ListBox)
                    .aria_label(name.name)
                    .track_focus(&control.list(cx))
                    .occlude()
                    .on_scroll(|_, _, cx| cx.stop_propagation())
                    .on_key_down(move |event, window, cx| {
                        if keys.key(event, window, cx) {
                            cx.stop_propagation();
                        }
                    })
                    .child(box_shadow(radii, [shade]).border(1.))
                    .child(border_box(&bounds))
                    .child(list);
                panel.style().refine(&self.panel);
                panel.style().corner_radii = corner_style(radii);
                let panel = effect(inert(
                    div().flex().flex_col().max_h_full().child(panel),
                    !open,
                ));

                let shown = progress.clamp(0., 1.);
                let (opacity, away) = if reduce {
                    (progress, 0.)
                } else {
                    (progress / 0.12, GAP * (1. - part(progress, 0.4, 1.)))
                };
                // The cover takes the shadow with it, so it goes as soon as it hides nothing. The spring
                // swings on a little below its end for some frames more.
                let panel = if reduce || shown > 0.9999 {
                    panel
                } else {
                    panel.mask(uncovered(shown, radii, above))
                };
                // What isn't painted at all can't take the focus.
                let panel = panel.opacity(opacity.max(0.001));
                let trigger = anchor.clone();
                let layer = floating(panel, move |size, window, cx| {
                    // A list on its way out folds back the way it came.
                    let placed = match (open, *held.read(cx), trigger.get(cx)) {
                        (false, Some(held), _) => held,
                        (_, _, Some(trigger)) => {
                            let (align, view) = (Align::Start, window.viewport_size());
                            place(
                                trigger,
                                size,
                                Side::Bottom,
                                align,
                                px(GAP),
                                VIEWPORT_PADDING,
                                view,
                            )
                        }
                        _ => return None,
                    };
                    if *held.read(cx) != Some(placed) {
                        held.write(cx, Some(placed));
                    }
                    let away = if placed.side == Side::Top {
                        away
                    } else {
                        -away
                    };
                    Some(Placed {
                        at: placed.at,
                        transform: Transform::new().translate(0., away),
                        origin: placed.origin,
                        max_height: placed.max_height,
                    })
                });
                let layer = overlay("layer", layer);
                dismissible(layer, &control, &anchor, &bounds)
            });
            let mut root = div()
                .id(common.id)
                .relative()
                .child(trigger)
                .children(layer);
            root.style().refine(&common.style);
            root
        })
    }
}

/// Reports the box of its parent with the border, inside of which positioned children sit.
fn border_box(bounds: &BoundsTracker) -> impl IntoElement + use<> {
    div().absolute().inset(px(-1.)).child(bounds.probe())
}

/// Lets Escape and a press outside close `layer`.
fn dismissible(
    layer: Overlay,
    control: &Control,
    trigger: &BoundsTracker,
    panel: &BoundsTracker,
) -> Overlay {
    if !control.open {
        return layer;
    }
    let control = control.clone();
    layer
        .panel(panel)
        .ignore(trigger)
        // Escape is a key, so the list goes at once. A press outside lets it fold away.
        .on_dismiss(move |reason, window, cx| {
            control.set_open(false, reason == Dismiss::Escape, window, cx)
        })
}

fn corner_style(radii: Corners<Pixels>) -> gpui::CornersRefinement<gpui::AbsoluteLength> {
    gpui::CornersRefinement {
        top_left: Some(radii.top_left.into()),
        top_right: Some(radii.top_right.into()),
        bottom_right: Some(radii.bottom_right.into()),
        bottom_left: Some(radii.bottom_left.into()),
    }
}

/// The part of the panel that shows when `progress` of the way is done: from the edge at the
/// trigger on.
fn uncovered(progress: f32, radii: Corners<Pixels>, above: bool) -> impl IntoElement {
    drawing(move |bounds, window, _| {
        let [w, h] = [bounds.size.width, bounds.size.height].map(f32::from);
        let covered = ((h - LIP) * (1. - progress)).max(0.);
        let y = if above { covered } else { 0. };
        let radii = [
            radii.top_left,
            radii.top_right,
            radii.bottom_right,
            radii.bottom_left,
        ];
        let shape = [0., y, w, h - covered];
        rounded(SvgPath::builder(), shape, radii.map(f32::from))
            .build()
            .fill(
                vector::Placement::at(bounds.origin, 1.),
                gpui::black(),
                window,
            );
    })
    .size_full()
}

/// What assistive technology calls the button of a select, and what it says is chosen.
#[derive(Clone)]
struct Name {
    name: SharedString,
    value: Option<SharedString>,
}

impl Name {
    /// Without a name of its own the button goes by what it shows.
    fn new(name: Option<SharedString>, shown: &SharedString) -> Self {
        Self {
            value: name.is_some().then(|| shown.clone()),
            name: name.unwrap_or_else(|| shown.clone()),
        }
    }

    fn give(self, button: Stateful<Div>) -> Stateful<Div> {
        button
            .role(Role::Button)
            .aria_label(self.name)
            .when_some(self.value, |this, value| this.aria_value(value))
    }
}

/// The button both selects have, without what it does.
struct Trigger {
    radii: Corners<Pixels>,
    /// Of the chevron, in degrees.
    turn: f32,
    disabled: bool,
    name: Name,
    style: StyleRefinement,
    /// What its background and border are drawn as while it is on its way to the panel.
    surface: Option<Surface>,
}

impl Trigger {
    fn render(
        self,
        value: AnyElement,
        control: &Control,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let theme = *cx.theme();
        let focus = control.trigger(cx);
        let pointer = pointer("pointer", window, cx);
        let border = if pointer.hovered && !self.disabled {
            theme.border_strong
        } else {
            theme.border
        };
        let border = animated("border", border, Transition::CSS, window, cx);
        let ringed = focus_visible("ring", &focus, window, cx);
        let disabled = self.disabled;
        let mut trigger = self
            .name
            .give(div().id("trigger"))
            .relative()
            .flex()
            .w_full()
            .h_10()
            .items_center()
            .justify_between()
            .gap_2()
            .border_1()
            .border_color(border)
            .bg(theme.background)
            .px_4()
            .type_sm()
            .text_color(theme.foreground)
            .aria_expanded(control.open)
            .aria(move |node| {
                node.set_has_popup(HasPopup::Listbox);
                if disabled {
                    node.set_disabled();
                }
            });
        trigger.style().refine(&self.style);
        trigger.style().corner_radii = corner_style(self.radii);
        let trigger = trigger
            .when_some(self.surface, |this, surface| {
                let surface = surface.stretched(40., border, theme.background);
                this.border_color(gpui::transparent_black())
                    .bg(gpui::transparent_black())
                    .child(div().absolute().inset(px(-1.)).child(surface))
            })
            .when(ringed, |this| {
                let ring = ring(2., alpha(theme.foreground, 0.2));
                this.child(box_shadow(self.radii, [ring]).border(1.))
            })
            .map(|this| {
                let chevron = lucide::CHEVRON_DOWN
                    .size_4()
                    .text_color(theme.muted_foreground)
                    .rotate(self.turn);
                match self.surface {
                    None => this.child(value).child(chevron),
                    // What is in it stays where it is in a button that isn't stretched.
                    Some(surface) => this.h(px(surface.height)).items_start().child(
                        div()
                            .flex()
                            .size_full()
                            .h(px(38.))
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(value)
                            .child(chevron),
                    ),
                }
            });
        if self.disabled {
            return trigger.opacity(0.5);
        }
        let trigger = trigger.track_focus(&focus).cursor_pointer();
        pointer.track(control.opens(trigger))
    }
}

/// The text of the chosen option, or what is there instead of it.
fn line(label: SharedString, chosen: bool, tabular: bool, cx: &App) -> Div {
    let theme = cx.theme();
    let label = text(label).truncate();
    let label = if tabular { label.tabular() } else { label };
    div()
        .text_color(if chosen {
            theme.foreground
        } else {
            theme.muted_foreground
        })
        .child(label)
}

/// The label in the button. When it changes the old one rises out and the new one rises in.
fn value(
    label: SharedString,
    chosen: bool,
    tabular: bool,
    instant: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let reduce = motion::reduced_motion(cx);
    let (enter, exit) = match (instant, reduce) {
        (true, _) => (Transition::NONE, Transition::NONE),
        (_, true) => (FADE, FADE),
        _ => (LABEL_IN, LABEL_OUT),
    };
    let still = instant || reduce;
    let labels = motion::presence_list("labels", &[(label, chosen)], enter, exit, window, cx);
    let moving = labels.iter().any(|label| label.presence.progress != 1.);
    let labels = labels.into_iter().map(|item| {
        let (label, chosen) = item.key;
        let open = item.presence.open;
        // Opacity, shift in heights and blur.
        let [opacity, shift, blur] = window.with_id(label.clone(), |window| {
            let before = if still { [0., 0., 0.] } else { [0., 0.7, 2.] };
            let after = if still { [0., 0., 0.] } else { [0., -0.7, 2.] };
            let (target, transition) = if open {
                ([1., 0., 0.], enter)
            } else {
                (after, exit)
            };
            let from = if item.initial { target } else { before };
            animated_from("label", from, target, transition, window, cx)
        });
        let line = line(label, chosen, tabular, cx)
            .w_full()
            .when(!open, |this| this.absolute().top_0().left_0());
        effect(line)
            .opacity(opacity)
            .blur(blur)
            .transform(Transform::new().translate(0., shift * LINE))
    });
    let labels = div()
        .relative()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .children(labels.collect::<Vec<_>>());
    if moving {
        effect(labels).clip().into_any_element()
    } else {
        labels.into_any_element()
    }
}

#[cfg(test)]
mod tests;
