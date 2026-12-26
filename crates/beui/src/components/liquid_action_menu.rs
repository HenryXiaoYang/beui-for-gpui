//! Liquid action menu.

#[cfg(test)]
mod tests;

use crate::{
    Filter, Transform,
    interaction::{BoundsTracker, focus_visible},
    overlay::{Dismiss, overlay},
    prelude::*,
};
use gpui::{Entity, FocusHandle, Role};
use std::{collections::HashMap, f32::consts::PI, rc::Rc};

type OnSelect = Rc<dyn Fn(&mut Window, &mut App)>;
type OnOpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// An action of a [`LiquidActionMenu`].
#[derive(Clone)]
pub struct LiquidAction {
    id: SharedString,
    label: SharedString,
    icon: Option<Icon>,
    disabled: bool,
    on_select: Option<OnSelect>,
}

impl LiquidAction {
    /// `id` has to be unique in the menu.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            disabled: false,
            on_select: None,
        }
    }

    /// Goes before the label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Shows the action but blocks picking it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called when the action is picked, before the menu closes.
    pub fn on_select(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

/// Which way the actions go from the trigger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LiquidSide {
    /// The actions stand above the trigger.
    #[default]
    Top,
    /// The actions stand below the trigger.
    Bottom,
}

/// How the pills line up with the trigger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LiquidAlign {
    /// The left edges of the pills are in line with that of the trigger.
    Start,
    /// The pills are centred on the trigger.
    Center,
    /// The right edges of the pills are in line with that of the trigger.
    #[default]
    End,
}

/// A round button whose actions bud off it as drops of liquid, spread into pills with labels, and
/// melt back in when it closes. The pills keep their place in the layout while it is closed.
///
/// Escape and a press outside close it. With reduced motion the pills only fade.
///
/// ```
/// # use beui::{liquid_action_menu::*, prelude::*};
/// LiquidActionMenu::new("actions").items([
///     LiquidAction::new("upload", "Upload file")
///         .icon(lucide::UPLOAD)
///         .on_select(|_, _| println!("uploading")),
///     LiquidAction::new("note", "New note").icon(lucide::SQUARE_PEN),
/// ]);
/// ```
#[derive(IntoElement)]
pub struct LiquidActionMenu {
    id: ElementId,
    items: Vec<LiquidAction>,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OnOpenChange>,
    side: LiquidSide,
    align: LiquidAlign,
    gap: Pixels,
    close_on_select: bool,
    icon: Option<AnyElement>,
    label: SharedString,
    style: StyleRefinement,
}

impl LiquidActionMenu {
    /// A round button with a plus and no actions yet. `id` is unique among its siblings, and
    /// whether the menu is open is kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            open: None,
            default_open: false,
            on_open_change: None,
            side: LiquidSide::default(),
            align: LiquidAlign::default(),
            gap: px(10.),
            close_on_select: true,
            icon: None,
            label: "Actions".into(),
            style: StyleRefinement::default(),
        }
    }

    /// Adds one action below those that are there.
    pub fn item(self, item: LiquidAction) -> Self {
        self.items([item])
    }

    /// Adds actions, shown from top to bottom on either side of the trigger.
    pub fn items(mut self, items: impl IntoIterator<Item = LiquidAction>) -> Self {
        self.items.extend(items);
        self
    }

    /// Controls whether it is open.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether it is open at first.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Called when it opens or closes, or asks to if [`open`](Self::open) controls it.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Whether the actions stand above or below the trigger. [`LiquidSide::Top`] by default. It
    /// doesn't look for room.
    pub fn side(mut self, side: LiquidSide) -> Self {
        self.side = side;
        self
    }

    /// Which edges of the pills and the trigger are in line. [`LiquidAlign::End`] by default, the
    /// right ones.
    pub fn align(mut self, align: LiquidAlign) -> Self {
        self.align = align;
        self
    }

    /// Space from pill to pill and from the trigger to the nearest one. 10px by default.
    pub fn gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.gap = gap.into();
        self
    }

    /// Whether it closes when an action is picked, which it does by default.
    pub fn close_on_select(mut self, close: bool) -> Self {
        self.close_on_select = close;
        self
    }

    /// What is in the trigger, which turns by 45 degrees while the menu is open. A plus by default.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Names the trigger for assistive technology. "Actions" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}

impl Styled for LiquidActionMenu {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

// Each drop's progress is linear in time, and the phases below have their own easing. Closing
// plays the same path backwards.
const DURATION: f32 = 0.65;
/// Drops pinch off this far apart, the farthest first, so that each shows its own neck.
const STAGGER: f32 = 0.05;
/// The goo is a blur and a cut through its alpha. At rest pills 10px apart stay apart. While drops
/// move it is thicker, so that threads join them.
const GOO_BLUR: f32 = 5.;
const GOO_BLUR_ACTIVE: f32 = 7.5;
const GOO: Filter = Filter::ColorMatrix([
    [1., 0., 0., 0., 0.],
    [0., 1., 0., 0., 0.],
    [0., 0., 1., 0., 0.],
    [0., 0., 0., 20., -9.],
]);
/// The trigger swells by this share while a drop is within `NECK` of its rise.
const SWELL: f32 = 0.1;
const NECK: f32 = 0.35;
/// A drop is this share of the trigger. It rises until `RISE`, spreads sideways from `SPREAD` to
/// `SPREAD_END`, and wobbles until the end.
const DROP_W: f32 = 0.42;
const DROP_H: f32 = 0.62;
const RISE: f32 = 0.36;
const SPREAD: f32 = 0.32;
const SPREAD_END: f32 = 0.53;
/// How far it rises past its row, and when.
const BOUNCE: f32 = 7.;
const BOUNCE_AT: (f32, f32) = (0.29, 0.52);
/// How much a pill swings in width as it lands, how often, from when, and how much of that its
/// height gives back.
const JELLY: f32 = 0.17;
const JELLY_SWINGS: f32 = 1.5;
const JELLY_FROM: f32 = 0.5;
const JELLY_SQUASH: f32 = 0.7;
/// A pressed pill squashes, but not its text.
const JELLY_PRESS: Transition = Transition::spring(650., 13., 0.6);
/// Held back at first, as if by surface tension.
const RISE_EASE: Ease = Ease(0.5, 0., 0.15, 1.);
/// How much longer a drop is at full speed, and how much flatter as it lands.
const STRETCH: f32 = 9.;
const LAND: f32 = 3.;
/// When the outline, the icon and the label of a pill show up.
const OUTLINE_IN: (f32, f32) = (0.51, 0.58);
const ICON_IN: (f32, f32) = (0.53, 0.65);
const LABEL_IN: (f32, f32) = (0.56, 0.7);
const CONTENT_BLUR: f32 = 4.;

/// How far `p` is from the start to the end of a range.
fn within(p: f32, (from, to): (f32, f32)) -> f32 {
    ((p - from) / (to - from)).clamp(0., 1.)
}

fn rise(p: f32) -> f32 {
    RISE_EASE.at(within(p, (0., RISE)))
}

fn spread(p: f32) -> f32 {
    1. - (1. - within(p, (SPREAD, SPREAD_END))).powi(3)
}

fn bounce(p: f32) -> f32 {
    BOUNCE * (PI * within(p, BOUNCE_AT)).sin()
}

/// Above 0 is wider and flatter, and below it is narrower and taller.
fn jelly(p: f32) -> f32 {
    let x = within(p, (JELLY_FROM, 1.));
    JELLY * (2. * JELLY_SWINGS * PI * x).sin() * (1. - x).powf(1.6)
}

/// The speed of the rise, where 1 is its fastest.
fn rise_speed(p: f32) -> f32 {
    let x = within(p, (0., RISE));
    let slope = RISE_EASE.at((x + 0.02).min(1.)) - RISE_EASE.at((x - 0.02).max(0.));
    (slope / 0.04 / 2.4).clamp(0., 1.)
}

/// Left, top, width and height.
type Rect = [f32; 4];

/// The drop on its way from the trigger to its pill.
fn drop_at(trigger: Rect, target: Rect, p: f32) -> Rect {
    let center = |[x, y, w, h]: Rect| [x + w / 2., y + h / 2.];
    let ([from_x, from_y], [to_x, to_y]) = (center(trigger), center(target));
    let (rise, spread, jelly) = (rise(p), spread(p), jelly(p));
    // Along the trigger's own axis first, a little past the row and back, and then across.
    let x = from_x + (to_x - from_x) * spread;
    let past = if to_y == from_y {
        0.
    } else {
        (to_y - from_y).signum() * bounce(p)
    };
    let y = from_y + (to_y - from_y) * rise + past;
    let (width, height) = (trigger[2] * DROP_W, trigger[3] * DROP_H);
    let stretch = STRETCH * rise_speed(p) * (1. - spread);
    let landing = within(p, (RISE - 0.1, RISE - 0.1 + 0.22));
    let land = LAND * (PI * landing).sin() * (1. - spread);
    let w = (width + (target[2] - width) * spread - stretch * 0.3 + land) * (1. + jelly);
    let h = (height + (target[3] - height) * spread + stretch - land) * (1. - jelly * JELLY_SQUASH);
    [x - w / 2., y - h / 2., w, h]
}

/// When a drop leaves, counted in staggers. The farthest is first to leave and last to come home,
/// except for the action that was picked, which comes last so that the choice reads.
fn slot(index: usize, count: usize, side: LiquidSide, open: bool, picked: Option<usize>) -> usize {
    // From the trigger.
    let near = |index| match side {
        LiquidSide::Top => count - 1 - index,
        LiquidSide::Bottom => index,
    };
    match picked {
        _ if open => count - 1 - near(index),
        None => near(index),
        Some(picked) if picked == index => count - 1,
        Some(picked) => near(index) - usize::from(near(index) > near(picked)),
    }
}

struct Menu {
    open: bool,
    /// The action that was picked just now.
    picked: Option<SharedString>,
    trigger: FocusHandle,
    list: FocusHandle,
    /// How far each drop is.
    progress: HashMap<SharedString, f32>,
}

/// What closing and opening need.
#[derive(Clone)]
struct Control {
    menu: Entity<Menu>,
    controlled: bool,
    on_open_change: Option<OnOpenChange>,
}

impl Control {
    fn set(&self, open: bool, picked: Option<SharedString>, window: &mut Window, cx: &mut App) {
        let changed = self.menu.update(cx, |menu, cx| {
            menu.picked = picked;
            let changed = menu.open != open;
            if !self.controlled {
                menu.open = open;
            }
            cx.notify();
            changed
        });
        if changed && let Some(on_open_change) = &self.on_open_change {
            on_open_change(open, window, cx);
        }
    }

    /// Closes it, and gives focus back to the trigger if an action has it.
    fn close(&self, picked: Option<SharedString>, window: &mut Window, cx: &mut App) {
        let menu = self.menu.read(cx);
        let (trigger, list) = (menu.trigger.clone(), menu.list.clone());
        if list.contains_focused(window, cx) {
            trigger.focus(window, cx);
        }
        self.set(false, picked, window, cx);
    }
}

impl RenderOnce for LiquidActionMenu {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        crate::scope::scoped(self.id.clone(), window, |window| {
            let first = self.open.unwrap_or(self.default_open);
            let menu = window.use_keyed_state("menu", cx, |_, cx| Menu {
                open: first,
                picked: None,
                trigger: cx.focus_handle(),
                list: cx.focus_handle(),
                progress: HashMap::new(),
            });
            let reduce = motion::reduced_motion(cx);
            let (open, picked) = menu.update(cx, |menu, _| {
                menu.open = self.open.unwrap_or(menu.open);
                let here = |id: &SharedString| self.items.iter().any(|item| item.id == *id);
                menu.progress.retain(|id, _| here(id));
                (menu.open, menu.picked.clone())
            });
            let state = menu.read(cx);
            if !open && state.list.contains_focused(window, cx) {
                // Whatever closed it: an action that is gone can't keep the focus.
                let trigger = state.trigger.clone();
                window.defer(cx, move |window, cx| trigger.focus(window, cx));
            }
            let control = Control {
                menu: menu.clone(),
                controlled: self.open.is_some(),
                on_open_change: self.on_open_change.clone(),
            };

            let count = self.items.len();
            let picked = picked.and_then(|id| self.items.iter().position(|item| item.id == id));
            let progress: Vec<f32> = (0..count)
                .map(|index| {
                    let id = self.items[index].id.clone();
                    let target = if open { 1. } else { 0. };
                    let from = menu.read(cx).progress.get(&id).copied().unwrap_or(target);
                    let full = if reduce { 0.15 } else { DURATION };
                    // Turned around on the way it goes back at once, in the time it came.
                    let transition = if from > 0.001 && from < 0.999 {
                        Transition::tween(full * (target - from).abs(), Ease::LINEAR)
                    } else {
                        let slot = slot(index, count, self.side, open, picked);
                        let delay = if reduce { 0. } else { slot as f32 * STAGGER };
                        Transition::tween(full, Ease::LINEAR).delay(delay)
                    };
                    let key = ("progress", id.clone());
                    let p = window.with_id(key.0, |window| {
                        animated(key.1, target, transition, window, cx)
                    });
                    menu.update(cx, |menu, _| menu.progress.insert(id, p));
                    p
                })
                .collect();

            let root = bounds_tracker("root", window, cx);
            let trigger = bounds_tracker("trigger-bounds", window, cx);
            let list = bounds_tracker("list-bounds", window, cx);
            let rows: Vec<BoundsTracker> = self
                .items
                .iter()
                .map(|item| {
                    window.with_id(item.id.clone(), |window| bounds_tracker("row", window, cx))
                })
                .collect();
            let place = |of: &BoundsTracker, cx: &App| -> Option<Rect> {
                let (of, root) = (of.get(cx)?, root.get(cx)?);
                let at = of.origin - root.origin;
                let rect = [at.x, at.y, of.size.width, of.size.height];
                // As `offsetLeft` and the like, which are whole.
                Some(rect.map(|v| f32::from(v).round()))
            };
            // At rest the trigger covers all of it.
            let moves = progress.iter().any(|p| *p > 0. && *p < 1.);
            let goo = place(&trigger, cx).filter(|_| moves).map(|disc| {
                let drops: Vec<_> = rows
                    .iter()
                    .zip(&progress)
                    .filter_map(|(row, p)| Some((place(row, cx)?, *p)))
                    .collect();
                goo(disc, &drops, reduce, cx)
            });

            let button = self.trigger(&control, open, &trigger, window, cx);
            let pills: Vec<_> = self
                .items
                .iter()
                .zip(&progress)
                .zip(&rows)
                .map(|((item, p), row)| {
                    window.with_id(item.id.clone(), |window| {
                        self.pill(item, &control, open, *p, row, window, cx)
                    })
                })
                .collect();
            let align = |this: gpui::Div| match self.align {
                LiquidAlign::Start => this.items_start(),
                LiquidAlign::Center => this.items_center(),
                LiquidAlign::End => this.items_end(),
            };
            let pills = align(div().relative().flex().flex_col().flex_none())
                .gap(self.gap)
                .when(open, |this| {
                    this.block_mouse_except_scroll()
                        .track_focus(&menu.read(cx).list)
                })
                .child(list.probe())
                .children(pills);
            // The trigger is first, so that Tab goes from it to the actions.
            let mut layers = align(div().relative().flex().flex_none())
                .map(|this| match self.side {
                    LiquidSide::Top => this.flex_col_reverse(),
                    LiquidSide::Bottom => this.flex_col(),
                })
                .gap(self.gap)
                .child(root.probe())
                .children(goo)
                .child(button)
                .child(pills)
                .when(open, |this| {
                    // Draws nothing: it only waits for Escape and presses outside.
                    let layer = overlay("dismiss", div())
                        .panel(&list)
                        .ignore(&trigger)
                        .on_dismiss(move |reason, window, cx| {
                            if reason == Dismiss::Escape {
                                control.close(None, window, cx);
                            } else {
                                control.set(false, None, window, cx);
                            }
                        });
                    this.child(layer)
                });
            layers.style().refine(&self.style);
            layers
        })
    }
}

impl LiquidActionMenu {
    fn trigger(
        &mut self,
        control: &Control,
        open: bool,
        bounds: &BoundsTracker,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let focus = control.menu.read(cx).trigger.clone();
        let ringed = focus_visible("trigger-ring", &focus, window, cx);
        let turn = if open && !reduce { 45. } else { 0. };
        let transition = Transition::tween(0.3, Ease::OUT);
        let turn = animated("trigger-turn", turn, transition, window, cx);
        let icon = self.icon.take().unwrap_or_else(|| {
            let icon = if reduce && open {
                lucide::X
            } else {
                lucide::PLUS
            };
            icon.size_4().into_any_element()
        });
        let control = control.clone();
        div()
            .id("trigger")
            .relative()
            .flex()
            .flex_none()
            .size(px(44.))
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(theme.primary)
            .text_color(theme.primary_foreground)
            .cursor_pointer()
            .role(Role::Button)
            .aria_label(self.label.clone())
            .aria_expanded(open)
            .track_focus(&focus.tab_stop(true))
            .on_click(move |_, window, cx| control.set(!open, None, window, cx))
            .child(bounds.probe())
            .when(ringed, |this| {
                let rings = [ring(2., theme.background), ring(4., theme.ring)];
                this.child(box_shadow(px(22.), rings))
            })
            .child(effect(icon).transform(Transform::new().rotate(turn)))
    }

    #[expect(clippy::too_many_arguments, reason = "all of it is the menu's")]
    fn pill(
        &self,
        item: &LiquidAction,
        control: &Control,
        open: bool,
        p: f32,
        bounds: &BoundsTracker,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let focus = window
            .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let works = open && !item.disabled;
        let pointer = pointer("pointer", window, cx);
        let pressed = pointer.pressed && works && !reduce;
        let squash = if pressed { [1.06, 0.88] } else { [1., 1.] };
        let squash = animated("squash", squash, JELLY_PRESS, window, cx);
        let hovered = pointer.hovered && works;
        let fill = if hovered {
            theme.muted
        } else {
            theme.background
        };
        let fill = animated("fill", fill, Transition::CSS, window, cx);
        let ringed = focus_visible("ring", &focus, window, cx) && works;

        let jelly = if reduce { 0. } else { jelly(p) };
        let surface = effect(
            div()
                .size_full()
                .rounded_full()
                .border_1()
                .border_color(theme.border_strong)
                .bg(fill),
        )
        .transform(Transform::new().scale_xy(
            squash[0] * (1. + jelly),
            squash[1] * (1. - jelly * JELLY_SQUASH),
        ));
        let part = |content: AnyElement, range| {
            let shown = if reduce { p } else { within(p, range) };
            let blur = if reduce {
                0.
            } else {
                (1. - shown) * CONTENT_BLUR
            };
            effect(content).opacity(shown).blur(blur)
        };
        let shown = if reduce { p } else { within(p, OUTLINE_IN) };
        let button = div()
            .id(item.id.clone())
            .relative()
            .flex()
            .h_9()
            .items_center()
            .gap_2()
            .rounded_full()
            .px(px(14.))
            .type_sm()
            .text_color(if item.disabled {
                theme.muted_foreground
            } else {
                theme.foreground
            })
            .when(open, |this| {
                let disabled = item.disabled;
                this.role(Role::Button)
                    .aria_label(item.label.clone())
                    .aria(move |node| {
                        if disabled {
                            node.set_disabled();
                        }
                    })
            })
            .when(ringed, |this| {
                this.child(box_shadow(px(18.), [ring(2., theme.ring)]))
            })
            .child(div().cover().child(surface))
            .children(
                item.icon
                    .map(|icon| part(icon.size_4().into_any_element(), ICON_IN)),
            )
            .child(part(
                text(item.label.clone()).nowrap().into_any_element(),
                LABEL_IN,
            ));
        let button = pointer.track(button);
        let button = if works {
            let (control, on_select) = (control.clone(), item.on_select.clone());
            let close = self.close_on_select.then(|| item.id.clone());
            button
                .cursor_pointer()
                .track_focus(&focus.tab_stop(true))
                .on_click(move |_, window, cx| {
                    if let Some(on_select) = &on_select {
                        on_select(window, cx);
                    }
                    if let Some(id) = &close {
                        control.close(Some(id.clone()), window, cx);
                    }
                })
        } else {
            button
        };
        div()
            .relative()
            .flex_none()
            .child(bounds.probe())
            .child(effect(button).opacity(shown))
    }
}

/// The liquid behind the buttons: a copy of the trigger and a drop for each action, given by where
/// it goes and how far it is.
fn goo(trigger: Rect, drops: &[(Rect, f32)], reduce: bool, cx: &App) -> AnyElement {
    let theme = *cx.theme();
    let shape = |[x, y, w, h]: Rect, color| {
        div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(w))
            .h(px(h))
            .rounded(px(w.min(h) / 2.))
            .bg(color)
    };
    if reduce {
        return shape(trigger, theme.primary).into_any_element();
    }
    let most = |of: &dyn Fn(f32) -> f32| drops.iter().map(|(_, p)| of(*p)).fold(0., f32::max);
    let moving = most(&|p| (PI * p).sin());
    let leaving = most(&|p| {
        let rise = rise(p);
        if p > 0.001 && rise < NECK {
            (PI * rise / NECK).sin()
        } else {
            0.
        }
    });
    let [x, y, w, h] = trigger;
    let more = SWELL * leaving;
    let disc = [
        x - w * more / 2.,
        y - h * more / 2.,
        w * (1. + more),
        h * (1. + more),
    ];
    let source = || {
        let drops = drops.iter().filter(|(_, p)| *p < 0.999);
        let drops = drops.map(|(target, p)| {
            // It takes on the color of its pill, and has it when the pill shows up.
            let tint = (spread(*p) / spread(OUTLINE_IN.0)).clamp(0., 1.);
            let color = mix(theme.primary, theme.background, tint);
            shape(drop_at(trigger, *target, *p), color)
        });
        div()
            .size_full()
            .relative()
            .child(shape(disc, theme.primary))
            // In beUI a drop is a hole in a layer as large as the menu, so it ends there.
            .child(div().cover().overflow_hidden().children(drops))
    };
    let blur = GOO_BLUR + (GOO_BLUR_ACTIVE - GOO_BLUR) * moving;
    let melted = || effect(source()).blur(blur).filter(GOO);
    // `feComposite` with `atop`: the crisp shapes on the goo, and nowhere else.
    div()
        .cover()
        .child(div().cover().child(melted()))
        .child(div().cover().child(effect(source()).mask(melted())))
        .into_any_element()
}
