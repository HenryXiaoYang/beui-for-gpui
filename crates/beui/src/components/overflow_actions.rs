//! A rail of actions with more behind a toggle.

use crate::{
    interaction::{PointerTracker, focus_visible},
    prelude::*,
    vector::{Placement, SvgPath, SvgPathBuilder, drawing},
};
use gpui::{
    Bounds, CursorStyle, Element, Entity, FocusHandle, GlobalElementId, InspectorElementId,
    LayoutId, Refineable as _, Role, TextStyle, TextStyleRefinement,
};
use std::{panic::Location, rc::Rc};

/// How large the buttons of [`OverflowActions`] are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OverflowActionsSize {
    /// Buttons of 32px with 12px text, in a rail 42px high.
    Sm,
    /// Buttons of 36px with 14px text, in a rail 50px high.
    #[default]
    Md,
}

type OnClick = Rc<dyn Fn(&mut Window, &mut App)>;
type OnAction = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type OnExpandedChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// One button of [`OverflowActions`].
pub struct OverflowActionItem {
    id: SharedString,
    label: SharedString,
    icon: Option<AnyElement>,
    disabled: bool,
    aria_label: Option<SharedString>,
    on_click: Option<OnClick>,
}

impl OverflowActionItem {
    /// `id` is what [`OverflowActions::on_action`] is given, and must be unique among all actions
    /// of the rail. `label` stands on the button.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            disabled: false,
            aria_label: None,
            on_click: None,
        }
    }

    /// Goes before the label, in a box of 14px or 16px that depends on the rail's size.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Fades the button, and takes no presses and no focus.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Names the button for assistive technology in place of its label.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Called when the button is pressed, before [`OverflowActions::on_action`].
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// A pill of actions whose toggle springs it open to show some more.
///
/// beUI's tooltips of the browser are left out, as they only repeat the names.
///
/// ```
/// # use beui::{overflow_actions::{OverflowActionItem, OverflowActions}, prelude::*};
/// OverflowActions::new("actions")
///     .primary_action(OverflowActionItem::new("pin", "Pin").icon(lucide::PIN))
///     .overflow_action(OverflowActionItem::new("branch", "Branch").icon(lucide::GIT_BRANCH))
///     .on_action(|id, _, _| println!("{id}"));
/// ```
#[derive(IntoElement)]
pub struct OverflowActions {
    id: ElementId,
    primary: Vec<OverflowActionItem>,
    overflow: Vec<OverflowActionItem>,
    expanded: Option<bool>,
    default_expanded: bool,
    on_expanded_change: Option<OnExpandedChange>,
    on_action: Option<OnAction>,
    collapse_on_action: bool,
    size: OverflowActionsSize,
    open_label: SharedString,
    close_label: SharedString,
    style: StyleRefinement,
}

impl OverflowActions {
    /// A collapsed rail with only its toggle, which is there even without extra actions. `id` is
    /// unique among its siblings, and whether the rail is expanded is kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            primary: Vec::new(),
            overflow: Vec::new(),
            expanded: None,
            default_expanded: false,
            on_expanded_change: None,
            on_action: None,
            collapse_on_action: false,
            size: OverflowActionsSize::default(),
            open_label: "Show extra actions".into(),
            close_label: "Hide extra actions".into(),
            style: StyleRefinement::default(),
        }
    }

    /// Adds an action that always shows.
    pub fn primary_action(mut self, item: OverflowActionItem) -> Self {
        self.primary.push(item);
        self
    }

    /// Adds many actions that always show, each as [`primary_action`](Self::primary_action) does.
    pub fn primary_actions(mut self, items: impl IntoIterator<Item = OverflowActionItem>) -> Self {
        self.primary.extend(items);
        self
    }

    /// Adds an action that shows only while the rail is expanded. Add it while collapsed too, so
    /// that it can move in and out.
    pub fn overflow_action(mut self, item: OverflowActionItem) -> Self {
        self.overflow.push(item);
        self
    }

    /// Adds many actions that show while the rail is expanded, each as
    /// [`overflow_action`](Self::overflow_action) does.
    pub fn overflow_actions(mut self, items: impl IntoIterator<Item = OverflowActionItem>) -> Self {
        self.overflow.extend(items);
        self
    }

    /// Controls whether the extra actions show. Without it the rail keeps track itself.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Whether the extra actions show at first, when uncontrolled.
    pub fn default_expanded(mut self, expanded: bool) -> Self {
        self.default_expanded = expanded;
        self
    }

    /// Called when the rail expands or collapses, or asks to when controlled.
    pub fn on_expanded_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_expanded_change = Some(Rc::new(handler));
        self
    }

    /// Called with the id of the action that is pressed.
    pub fn on_action(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_action = Some(Rc::new(handler));
        self
    }

    /// Hides the extra actions after any action.
    pub fn collapse_on_action(mut self, collapse_on_action: bool) -> Self {
        self.collapse_on_action = collapse_on_action;
        self
    }

    /// The size of all buttons, [`OverflowActionsSize::Md`] by default.
    pub fn size(mut self, size: OverflowActionsSize) -> Self {
        self.size = size;
        self
    }

    /// Names the toggle while the rail is collapsed. "Show extra actions" by default.
    pub fn open_label(mut self, label: impl Into<SharedString>) -> Self {
        self.open_label = label.into();
        self
    }

    /// Names the toggle while the rail is expanded. "Hide extra actions" by default.
    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.close_label = label.into();
        self
    }
}

/// Styles the box around the pill.
impl Styled for OverflowActions {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Softer than beUI's other layout springs, so that the extra actions seem to hang on the toggle.
const SHELL: Transition = Transition::spring(220., 17., 0.85);
const BORDER: f32 = 1.;

/// Lengths that differ between the sizes, in pixels.
struct Metrics {
    button: f32,
    padding: f32,
    icon: f32,
    icon_gap: f32,
    /// Between buttons, and around them.
    gap: f32,
    /// Size and line height.
    font: (f32, f32),
}

impl OverflowActionsSize {
    fn metrics(self) -> Metrics {
        match self {
            Self::Sm => Metrics {
                button: 32.,
                padding: 12.,
                icon: 14.,
                icon_gap: 6.,
                gap: 4.,
                font: (12., 16.),
            },
            Self::Md => Metrics {
                button: 36.,
                padding: 14.,
                icon: 16.,
                icon_gap: 8.,
                gap: 6.,
                font: (14., 20.),
            },
        }
    }
}

/// Where the layout puts things, from the left edge of the rail.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Places {
    toggle: f32,
    width: f32,
}

/// Puts buttons of these widths side by side from `start`, and returns where each is and where
/// the next group starts.
fn line_up(widths: &[f32], start: f32, gap: f32) -> (Vec<f32>, f32) {
    let mut at = start;
    let lefts = widths
        .iter()
        .map(|width| {
            let left = at;
            at += width + gap;
            left
        })
        .collect();
    (lefts, at)
}

/// `motion`'s `layout` animation of the rail: from what was drawn when the layout changed.
#[derive(Default)]
struct Glide {
    leg: usize,
    to: Option<Places>,
    from: Places,
    shown: Places,
    /// The left edge of the rail in the window, as `from` and `shown`.
    from_left: Option<f32>,
    shown_left: Option<f32>,
}

impl Glide {
    fn turn(&mut self, to: Places) -> usize {
        match self.to {
            Some(before) if before != to => {
                self.leg += 1;
                self.from = self.shown;
                self.from_left = self.shown_left;
            }
            None => (self.from, self.shown) = (to, to),
            _ => {}
        }
        self.to = Some(to);
        self.leg
    }

    fn at(&mut self, progress: f32) -> Places {
        let (from, to) = (self.from, self.to.unwrap_or_default());
        let mix = |from: f32, to: f32| from + (to - from) * progress;
        self.shown = Places {
            toggle: mix(from.toggle, to.toggle),
            width: mix(from.width, to.width).max(0.),
        };
        self.shown
    }
}

/// How far a button is grown or shrunk under the pointer.
fn pointed(
    pointer: &PointerTracker,
    enabled: bool,
    hover: f32,
    press: f32,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let scale = if !enabled || motion::reduced_motion(cx) {
        1.
    } else if pointer.pressed {
        press
    } else if pointer.hovered {
        hover
    } else {
        1.
    };
    animated("scale", scale, SHELL, window, cx)
}

struct Focus {
    handle: FocusHandle,
    ringed: bool,
}

fn focus(enabled: bool, window: &mut Window, cx: &mut App) -> Focus {
    let handle = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
    let handle = handle.read(cx).clone().tab_stop(enabled);
    let ringed = focus_visible("focus-visible", &handle, window, cx);
    Focus { handle, ringed }
}

/// Tailwind's `ring-2 ring-offset-2`.
fn focus_ring(cx: &App) -> impl IntoElement + use<> {
    let theme = cx.theme();
    box_shadow(
        px(9999.),
        [ring(2., theme.background), ring(4., theme.ring)],
    )
}

type Press = Rc<dyn Fn(&OnPress, &mut Window, &mut App)>;

/// What a pressed button passes on.
struct OnPress {
    id: SharedString,
    own: Option<OnClick>,
}

/// What the buttons share.
struct Shared {
    metrics: Metrics,
    press: Press,
    toggle: Focus,
}

/// One button, with its look as it comes or goes from 0 to 1. It takes input while `open`, and
/// hands its focus to the toggle as it closes.
fn action(
    item: OverflowActionItem,
    shared: &Shared,
    (left, width): (f32, f32),
    presence: motion::Presence,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Div {
    let theme = *cx.theme();
    let metrics = &shared.metrics;
    let id = ElementId::Name(item.id.clone());
    window.with_id(id.clone(), |window| {
        let enabled = !item.disabled && presence.open;
        let pointer = pointer("pointer", window, cx);
        let focus = focus(enabled, window, cx);
        if !presence.open && focus.handle.is_focused(window) {
            let toggle = shared.toggle.handle.clone();
            window.defer(cx, move |window, cx| toggle.focus(window, cx));
        }
        let scale = pointed(&pointer, enabled, 1.008, 0.97, window, cx);
        let icon = item.icon.map(|icon| {
            div()
                .flex()
                .flex_none()
                .size(px(metrics.icon))
                .items_center()
                .justify_center()
                .child(icon)
        });
        let mut button = div()
            .id(id)
            .relative()
            .flex()
            .size_full()
            .items_center()
            .gap(px(metrics.icon_gap))
            .pl(px(metrics.padding))
            .rounded_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .role(Role::Button)
            .aria_disabled(item.disabled)
            .aria_label(item.aria_label.unwrap_or_else(|| item.label.clone()))
            .when(focus.ringed, |this| this.child(focus_ring(cx)))
            .children(icon)
            .child(text(item.label).nowrap());
        if enabled {
            let on_press = OnPress {
                id: item.id,
                own: item.on_click,
            };
            let press = shared.press.clone();
            button = pointer
                .track(button)
                .track_focus(&focus.handle)
                .cursor(CursorStyle::PointingHand)
                .on_click(move |_, window, cx| press(&on_press, window, cx));
        }
        let dimmed = if item.disabled { 0.45 } else { 1. };
        let mut look = effect(button)
            .opacity(presence.progress * dimmed)
            .transform(crate::Transform::new().scale(scale));
        if !motion::reduced_motion(cx) {
            look = look.blur(4. * (1. - presence.progress).max(0.));
        }
        div()
            .absolute()
            .left(px(left))
            .top(px(metrics.gap))
            .w(px(width))
            .h(px(metrics.button))
            .child(look)
    })
}

/// The toggle's dots and cross, which trade places.
fn toggle_icons(
    expanded: bool,
    metrics: &Metrics,
    window: &mut Window,
    cx: &mut App,
) -> Vec<gpui::Div> {
    let reduce = motion::reduced_motion(cx);
    let fade = if reduce {
        Transition::tween(0.3, Ease(0.25, 0.1, 0.35, 1.))
    } else {
        Transition::tween(0.18, Ease::OUT)
    };
    motion::presence_list("icons", &[expanded], fade, fade, window, cx)
        .into_iter()
        .map(|item| {
            let icon = if item.key {
                lucide::X
            } else {
                lucide::ELLIPSIS
            };
            let progress = if item.initial && item.presence.open {
                1.
            } else {
                item.presence.progress
            };
            let blur = if reduce { 0. } else { 3. * (1. - progress) };
            let icon = effect(icon.px(metrics.icon)).opacity(progress).blur(blur);
            div()
                .cover()
                .flex()
                .items_center()
                .justify_center()
                .child(icon)
        })
        .collect()
}

impl RenderOnce for OverflowActions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id, |window| self.render_in_scope(window, cx))
    }
}

impl OverflowActions {
    fn render_in_scope(self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let metrics = self.size.metrics();
        let own = window.use_keyed_state("expanded", cx, |_, _| self.default_expanded);
        let expanded = self.expanded.unwrap_or(*own.read(cx));
        let set: OnExpandedChange = {
            let (controlled, on_change) = (self.expanded, self.on_expanded_change);
            Rc::new(move |next, window, cx| {
                // Two presses can arrive before the next frame.
                if controlled.unwrap_or(*own.read(cx)) == next {
                    return;
                }
                if controlled.is_none() {
                    own.update(cx, |own, cx| {
                        *own = next;
                        cx.notify();
                    });
                }
                if let Some(on_change) = &on_change {
                    on_change(next, window, cx);
                }
            })
        };

        let mut type_ = window.text_style();
        type_.refine(&self.style.text);
        type_.refine(&TextStyleRefinement {
            font_size: Some(px(metrics.font.0).into()),
            line_height: Some(px(metrics.font.1).into()),
            font_weight: Some(gpui::FontWeight::MEDIUM),
            ..Default::default()
        });
        let widths = |items: &[OverflowActionItem], window: &mut Window| -> Vec<f32> {
            items
                .iter()
                .map(|item| item_width(item, &metrics, &type_, window))
                .collect()
        };
        let (primary, overflow) = (
            widths(&self.primary, window),
            widths(&self.overflow, window),
        );
        let (primary_at, end) = line_up(&primary, metrics.gap, metrics.gap);
        let (overflow_at, far_end) = line_up(&overflow, end, metrics.gap);
        let toggle = if expanded { far_end } else { end };
        let places = Places {
            toggle,
            width: toggle + metrics.button + metrics.gap + 2. * BORDER,
        };
        let height = metrics.button + 2. * (metrics.gap + BORDER);

        let shell = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            SHELL
        };
        let glide = window.use_keyed_state("glide", cx, |_, _| Glide::default());
        let leg = glide.update(cx, |glide, _| glide.turn(places));
        let progress = if leg == 0 {
            1.
        } else {
            // `motion` counts to a thousand, which decides how soon the spring stops.
            animated_from(("leg", leg), 0., 1000., shell, window, cx) / 1000.
        };
        let shown = glide.update(cx, |glide, _| glide.at(progress));

        let press: Press = {
            let (on_action, set) = (self.on_action, set.clone());
            let collapse = self.collapse_on_action;
            Rc::new(move |press, window, cx| {
                if let Some(own) = &press.own {
                    own(window, cx);
                }
                if let Some(on_action) = &on_action {
                    on_action(&press.id, window, cx);
                }
                if collapse {
                    set(false, window, cx);
                }
            })
        };
        let shared = Shared {
            metrics,
            press,
            toggle: window.with_id("toggle", |window| focus(true, window, cx)),
        };
        let metrics = &shared.metrics;
        let still = motion::Presence {
            progress: 1.,
            open: true,
        };
        // It starts where it is, so a rail that is expanded from the start brings nothing in.
        let target = if expanded { 1. } else { 0. };
        let extra = motion::Presence {
            progress: animated("extra", target, shell, window, cx),
            open: expanded,
        };
        let mut buttons = Vec::with_capacity(primary.len() + overflow.len());
        for (item, at) in self
            .primary
            .into_iter()
            .zip(primary_at.into_iter().zip(primary))
        {
            buttons.push(action(item, &shared, at, still, window, cx));
        }
        if expanded || extra.progress != 0. {
            for (item, at) in self
                .overflow
                .into_iter()
                .zip(overflow_at.into_iter().zip(overflow))
            {
                buttons.push(action(item, &shared, at, extra, window, cx));
            }
        }

        let label = if expanded {
            self.close_label
        } else {
            self.open_label
        };
        let toggle = window.with_id("toggle", |window| {
            let pointer = pointer("pointer", window, cx);
            let scale = pointed(&pointer, true, 1.03, 0.96, window, cx);
            let button = div()
                .id("toggle")
                .relative()
                .size_full()
                .rounded_full()
                .bg(theme.primary)
                .text_color(theme.primary_foreground)
                .role(Role::Button)
                .aria_label(label)
                .aria_expanded(expanded)
                .when(shared.toggle.ringed, |this| this.child(focus_ring(cx)))
                .children(toggle_icons(expanded, metrics, window, cx));
            let button = pointer
                .track(button)
                .track_focus(&shared.toggle.handle)
                .cursor(CursorStyle::PointingHand)
                .on_click(move |_, window, cx| set(!expanded, window, cx));
            div()
                .absolute()
                .left(px(shown.toggle))
                .top(px(metrics.gap))
                .size(px(metrics.button))
                // It covers the extra actions while they come and go.
                .occlude()
                .child(effect(button).transform(crate::Transform::new().scale(scale)))
        });

        let stretch = shown.width / places.width;
        // Its layer would be cut at the window's edge before a transform makes it narrower, so
        // a rail that moves is drawn as a path.
        let surface = if progress == 1. {
            div()
                .cover()
                .rounded_full()
                .border_1()
                .border_color(theme.border)
                .bg(theme.card)
                .into_any_element()
        } else {
            drawing(move |bounds, window, _| {
                let at = Placement::at(bounds.origin, 1.);
                let outer = [0., 0., shown.width, height];
                let edge = [BORDER * stretch, BORDER];
                let inner = [
                    edge[0],
                    edge[1],
                    shown.width - 2. * edge[0],
                    height - 2. * edge[1],
                ];
                let filled = pill(SvgPath::builder(), outer, stretch, true).build();
                filled.fill(at, theme.card, window);
                let ring = pill(SvgPath::builder(), outer, stretch, true);
                let ring = pill(ring, inner, stretch, false).build();
                ring.fill(at, theme.border, window);
            })
            .cover()
            .into_any_element()
        };
        let content = effect(
            div()
                .size_full()
                .relative()
                .overflow_hidden()
                .children(buttons)
                .child(toggle),
        );
        let content = if progress == 1. {
            content
        } else {
            // The round ends stretch along with the rail, as `motion` has it.
            content.mask(
                drawing(move |bounds, window, _| {
                    let (width, height) = (bounds.size.width.into(), bounds.size.height.into());
                    let ends = pill(SvgPath::builder(), [0., 0., width, height], stretch, true);
                    let at = Placement::at(bounds.origin, 1.);
                    ends.build().fill(at, gpui::white(), window);
                })
                .size_full(),
            )
        };
        let rail = div().relative().size_full().child(surface).child(
            div()
                .absolute()
                .left(px(BORDER))
                .top(px(BORDER))
                .w(px((shown.width - 2. * BORDER).max(0.)))
                .h(px(height - 2. * BORDER))
                .child(content),
        );
        let mut root = div()
            .id(self.id)
            .flex_none()
            .w(px(places.width))
            .h(px(height))
            .type_px(metrics.font.0, metrics.font.1)
            .medium();
        root.style().refine(&self.style);
        root.child(Glided {
            child: rail.into_any_element(),
            glide,
            progress,
        })
    }
}

fn item_width(
    item: &OverflowActionItem,
    metrics: &Metrics,
    style: &TextStyle,
    window: &mut Window,
) -> f32 {
    let label = text(item.label.clone()).nowrap().shape(style, window);
    let label = label
        .clusters
        .last()
        // Chromium's boxes are whole 1/64 pixels.
        .map_or(0., |last| (last.right * 64.).ceil() / 64.);
    let icon = if item.icon.is_some() {
        metrics.icon + metrics.icon_gap
    } else {
        0.
    };
    (2. * metrics.padding + icon + label).max(metrics.button)
}

/// Adds a pill in the box `[left, top, width, height]`, whose round ends are `stretch` times as
/// wide as they would be. One that is not `clockwise` cuts a hole.
fn pill(
    path: SvgPathBuilder,
    [left, top, width, height]: [f32; 4],
    stretch: f32,
    clockwise: bool,
) -> SvgPathBuilder {
    let (x, y) = ((height / 2. * stretch).min(width / 2.), height / 2.);
    let (start, end, bottom) = (left + x, left + width - x, top + height);
    if clockwise {
        path.move_to(start, top)
            .line_to(end, top)
            .arc_to(x, y, false, true, [end, bottom])
            .line_to(start, bottom)
            .arc_to(x, y, false, true, [start, top])
    } else {
        path.move_to(start, top)
            .arc_to(x, y, false, false, [start, bottom])
            .line_to(end, bottom)
            .arc_to(x, y, false, false, [end, top])
    }
    .close()
}

/// The rail, drawn where it has glided to in the window. The pointer finds it there too.
struct Glided {
    child: AnyElement,
    glide: Entity<Glide>,
    progress: f32,
}

impl Element for Glided {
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
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let left = f32::from(bounds.left());
        let shift = self.glide.update(cx, |glide, _| {
            let from = glide.from_left.unwrap_or(left);
            let shift = (from - left) * (1. - self.progress);
            glide.shown_left = Some(left + shift);
            shift
        });
        window.with_element_offset(point(px(shift), px(0.)), |window| {
            self.child.prepaint(window, cx);
        });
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
    use gpui::{
        Context, KeyUpEvent, Keystroke, Modifiers, MouseButton, Render, TestAppContext,
        VisualTestContext,
    };
    use std::time::Duration;

    #[derive(Default)]
    struct Stage {
        /// Controls the rail.
        expanded: Option<bool>,
        many: usize,
        heard: Vec<SharedString>,
    }

    impl Render for Stage {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let hear = |what: &'static str| {
                let this = cx.entity();
                move |cx: &mut App| this.update(cx, |this, _| this.heard.push(what.into()))
            };
            let (own, any, change) = (hear("own"), hear("any"), hear("change"));
            let more = (0..self.many).map(|nth| {
                OverflowActionItem::new(format!("more-{nth}"), "Quite a long label".repeat(9))
            });
            let rail = OverflowActions::new("rail")
                .primary_action(OverflowActionItem::new("off", "Off").disabled(true))
                .overflow_action(
                    OverflowActionItem::new("branch", "Branch").on_click(move |_, cx| own(cx)),
                )
                .overflow_actions(more)
                .on_action(move |id, _, cx| {
                    assert_eq!(id, "branch");
                    any(cx)
                })
                .on_expanded_change(move |_, _, cx| change(cx))
                .collapse_on_action(true);
            let rail = match self.expanded {
                Some(expanded) => rail.expanded(expanded),
                None => rail,
            };
            crate::interaction::browser_focus(div(), window, cx)
                .flex()
                .size_full()
                .child(rail)
        }
    }

    fn wait(cx: &mut VisualTestContext) {
        for _ in 0..100 {
            cx.executor().advance_clock(Duration::from_millis(16));
            cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        }
    }

    fn enter(cx: &mut VisualTestContext) {
        cx.simulate_keystrokes("enter");
        let keystroke = Keystroke::parse("enter").expect("a key");
        cx.simulate_event(KeyUpEvent { keystroke });
    }

    fn heard(stage: &Entity<Stage>, cx: &mut VisualTestContext) -> Vec<SharedString> {
        stage.update(cx, |stage, _| std::mem::take(&mut stage.heard))
    }

    #[gpui::test]
    fn an_action_that_collapses_the_rail_leaves_focus_on_the_toggle(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (stage, cx) = cx.add_window_view(|_, _| Stage::default());
        // The disabled action is skipped.
        cx.simulate_keystrokes("tab");
        enter(cx);
        assert_eq!(heard(&stage, cx), ["change"]);
        let toggle = cx.update(|window, cx| window.focused(cx));
        wait(cx);
        cx.simulate_keystrokes("shift-tab");
        enter(cx);
        assert_eq!(heard(&stage, cx), ["own", "any", "change"]);
        wait(cx);
        assert_eq!(cx.update(|window, cx| window.focused(cx)), toggle);
        enter(cx);
        assert_eq!(heard(&stage, cx), ["change"], "it goes on from there");
    }

    #[gpui::test]
    fn a_controlled_rail_only_asks(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (stage, cx) = cx.add_window_view(|_, _| Stage {
            expanded: Some(false),
            many: 1000,
            ..Stage::default()
        });
        cx.simulate_keystrokes("tab");
        for _ in 0..2 {
            enter(cx);
            assert_eq!(heard(&stage, cx), ["change"]);
        }
        stage.update(cx, |stage, cx| {
            stage.expanded = Some(true);
            cx.notify();
        });
        wait(cx);
        // Where the toggle was is the first extra action now.
        let at = point(px(80.), px(24.));
        cx.simulate_mouse_move(at, None, Modifiers::default());
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
        assert_eq!(heard(&stage, cx), ["own", "any", "change"]);
    }

    /// Chrome's numbers for the preview, from the inside of the rail's border.
    #[test]
    fn buttons_line_up_as_in_chrome() {
        let (lefts, end) = line_up(&[105.25, 72.9375], 6., 6.);
        assert_eq!((lefts, end), (vec![6., 117.25], 196.1875));
        assert_eq!(end + 36. + 6. + 2. * BORDER, 240.1875);
        assert_eq!(line_up(&[], 6., 6.), (vec![], 6.));
    }

    #[test]
    fn a_glide_reversed_halfway_starts_from_what_was_drawn() {
        let (closed, open) = (
            Places {
                toggle: 200.,
                width: 240.,
            },
            Places {
                toggle: 400.,
                width: 440.,
            },
        );
        let mut glide = Glide::default();
        assert_eq!((glide.turn(closed), glide.at(1.)), (0, closed));
        assert_eq!((glide.turn(open), glide.at(0.)), (1, closed));
        let half = glide.at(0.5);
        assert_eq!(half.width, 340.);
        assert_eq!((glide.turn(closed), glide.at(0.)), (2, half));
        assert_eq!((glide.turn(closed), glide.at(1.)), (2, closed));
    }

    #[gpui::test]
    fn a_screen_reader_knows_a_disabled_action(cx: &mut TestAppContext) {
        let tree = crate::aria::testing::read(cx, || {
            OverflowActions::new("bar")
                .primary_action(OverflowActionItem::new("copy", "Copy").disabled(true))
        });
        assert!(tree.contains(r#"Button "Copy" disabled"#), "{tree}");
    }
}
