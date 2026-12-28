//! Toasts.

mod body;
mod rows;
mod state;
mod swipe;
#[cfg(test)]
mod tests;
mod timers;
mod toast;

use toast::Seat;
pub use toast::{Toast, ToastContent, ToastId, ToastList, ToastPosition, ToastPress, ToastStatus};

use crate::{
    Transform,
    interaction::draggable,
    motion::Animatable as _,
    overlay::{Side, overlay},
    prelude::*,
};
use body::Close;
use gpui::{Edges, Entity, HoverListenerMode, Keystroke, MouseButton, Role};
use rows::{Row, Rows};
use state::{Shown, State};
use std::{rc::Rc, time::Duration};

/// Older toasts tuck behind the newest: each one 6px further back and 5% smaller.
const TUCK: f32 = 6.;
const SHRINK: f32 = 0.05;
/// Back layers drawn behind the newest toast while the stack is closed.
const BACK_LAYERS: usize = 2;
/// Toasts rise this far as they arrive and drop it again as they leave.
const RISE: f32 = 8.;
const ENTER_TIME: f32 = 0.22;
const ENTER: Transition = Transition::tween(ENTER_TIME, Ease::OUT);
const EXIT: Transition = Transition::tween(0.16, Ease::OUT);
const FADE: Transition = Transition::tween(0.12, Ease::OUT);

type OnDismiss = Rc<dyn Fn(&ToastId, &mut Window, &mut App)>;
type OnRead = Rc<dyn Fn(&mut Window, &mut App)>;
type RenderToast = Rc<dyn Fn(&Toast, &mut Window, &mut App) -> AnyElement>;

/// How a stack is positioned.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastPlacement {
    /// Where it is in the layout.
    #[default]
    Static,
    /// At an edge of its positioned parent.
    Absolute,
    /// At an edge of the window, above everything else.
    Fixed,
}

/// What [`Toaster`] and [`AnimatedToastStack`] have in common.
#[derive(Clone)]
struct Options {
    duration: Duration,
    position: ToastPosition,
    offset: Edges<Pixels>,
    mobile_offset: Edges<Pixels>,
    max_visible: usize,
    expand: bool,
    gap: Pixels,
    close_button: bool,
    rich_colors: bool,
    swipe_directions: Option<Vec<Side>>,
    hotkey: Option<Keystroke>,
    icons: Vec<(ToastStatus, ToastContent)>,
    render_toast: Option<RenderToast>,
    dismiss_label: SharedString,
    region_label: SharedString,
    sound: bool,
    on_pause: Option<OnRead>,
    on_resume: Option<OnRead>,
    style: StyleRefinement,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            duration: Duration::from_secs(4),
            position: ToastPosition::default(),
            offset: Edges::all(px(24.)),
            mobile_offset: Edges::all(px(16.)),
            max_visible: 3,
            expand: false,
            gap: px(8.),
            close_button: false,
            rich_colors: false,
            swipe_directions: None,
            hotkey: Keystroke::parse("alt-t").ok(),
            icons: Vec::new(),
            render_toast: None,
            dismiss_label: "Dismiss toast".into(),
            region_label: "Notifications".into(),
            sound: false,
            on_pause: None,
            on_resume: None,
            style: StyleRefinement::default(),
        }
    }
}

macro_rules! options {
    ($name:ident) => {
        impl $name {
            /// Time before a toast without its own duration closes: 4 seconds by default. Zero
            /// keeps toasts open.
            pub fn duration(mut self, duration: Duration) -> Self {
                self.options.duration = duration;
                self
            }

            /// The edge or corner the stack is anchored to. Bottom center by default.
            pub fn position(mut self, position: ToastPosition) -> Self {
                self.options.position = position;
                self
            }

            /// Space from the edges when the window is at least 640px wide. 24px by default.
            pub fn offset(mut self, offset: impl Into<Edges<Pixels>>) -> Self {
                self.options.offset = offset.into();
                self
            }

            /// Space from the edges when the window is narrower than 640px. 16px by default.
            pub fn mobile_offset(mut self, offset: impl Into<Edges<Pixels>>) -> Self {
                self.options.mobile_offset = offset.into();
                self
            }

            /// How many toasts the stack holds on screen. 3 by default. The others wait, and
            /// their time runs.
            pub fn max_visible(mut self, count: usize) -> Self {
                self.options.max_visible = count;
                self
            }

            /// Shows the toasts as an open list all the time, not tucked behind each other.
            pub fn expand(mut self, expand: bool) -> Self {
                self.options.expand = expand;
                self
            }

            /// Space between the toasts of the open list. 8px by default.
            pub fn gap(mut self, gap: impl Into<Pixels>) -> Self {
                self.options.gap = gap.into();
                self
            }

            /// Shows a close button on every toast that doesn't say otherwise itself.
            pub fn close_button(mut self, close_button: bool) -> Self {
                self.options.close_button = close_button;
                self
            }

            /// Tints every toast in its status color, unless it says otherwise itself.
            pub fn rich_colors(mut self, rich_colors: bool) -> Self {
                self.options.rich_colors = rich_colors;
                self
            }

            /// Where a toast can be swiped away to. By default left, right and toward the
            /// stack's edge.
            pub fn swipe_directions(mut self, directions: impl IntoIterator<Item = Side>) -> Self {
                self.options.swipe_directions = Some(directions.into_iter().collect());
                self
            }

            /// The key that moves focus to the stack, which opens it. Alt+T by default, and
            /// `None` turns it off.
            pub fn hotkey(mut self, hotkey: impl Into<Option<Keystroke>>) -> Self {
                self.options.hotkey = hotkey.into();
                self
            }

            /// An icon for a status, in place of the built-in one and of a toast's own
            /// [`Toast::icon`].
            pub fn icon(mut self, status: ToastStatus, icon: impl Into<ToastContent>) -> Self {
                self.options.icons.push((status, icon.into()));
                self
            }

            /// Draws the whole of each toast, in place of the built-in pill.
            pub fn render_toast<E: IntoElement>(
                mut self,
                render: impl Fn(&Toast, &mut Window, &mut App) -> E + 'static,
            ) -> Self {
                self.options.render_toast = Some(Rc::new(move |toast, window, cx| {
                    render(toast, window, cx).into_any_element()
                }));
                self
            }

            /// Names the close buttons. "Dismiss toast" by default.
            pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
                self.options.dismiss_label = label.into();
                self
            }

            /// Names the stack for assistive technology. "Notifications" by default.
            pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
                self.options.region_label = label.into();
                self
            }

            /// Plays a sound for toasts that arrive and for loading ones that settle: rising
            /// notes for success, falling knocks for an error, a soft pop for loading and a bell
            /// for the others.
            pub fn sound(mut self, sound: bool) -> Self {
                self.options.sound = sound;
                self
            }

            /// Called when someone starts reading the stack, by hover or focus. Countdowns hold
            /// until they stop.
            pub fn on_pause(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
                self.options.on_pause = Some(Rc::new(handler));
                self
            }

            /// Called when they stop, and the countdowns run again.
            pub fn on_resume(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
                self.options.on_resume = Some(Rc::new(handler));
                self
            }
        }

        /// Styles the layer the stack sits in.
        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.options.style
            }
        }
    };
}

/// Shows the toasts from [`Toast::show`], above everything else in the window. Put one anywhere in
/// the root of each window; the window in front shows a new toast.
///
/// Toasts stack up behind the newest one. Hovering or focusing the stack fans it out and holds the
/// countdowns, which also hold while the window is out of sight. A toast can be swiped away, and
/// one with its own [`Toast::position`] gets a stack at that edge.
///
/// ```
/// # use beui::{animated_toast_stack::{Toast, Toaster}, prelude::*};
/// div()
///     .size_full()
///     .child(div().id("save").child(text("Save")).on_click(|_, _, cx| {
///         Toast::success("Changes saved").show(cx);
///     }))
///     .child(Toaster::new("toaster"));
/// ```
#[derive(IntoElement)]
pub struct Toaster {
    id: ElementId,
    name: Option<SharedString>,
    options: Options,
}

impl Toaster {
    /// Shows nothing until a toast comes. `id` must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            name: None,
            options: Options::default(),
        }
    }

    /// Shows only the toasts sent here with [`Toast::toaster`], such as those for one certain
    /// window. Without a name it shows those that name none.
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }
}

options!(Toaster);

impl RenderOnce for Toaster {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let position = self.options.position;
        let edge = |toast: &Toast| toast.position.unwrap_or(position);
        crate::scope::scoped(self.id, window, |window| {
            let key = self.name.clone().unwrap_or_default();
            let seat = window.use_keyed_state(key, cx, |window, cx| {
                Seat::new(self.name.clone(), window, cx)
            });
            toast::send_home(cx);
            let here = window.window_handle().window_id();
            let mut toasts = toast::store(cx).read(cx).toasts().to_vec();
            toasts.retain(|toast| toast.toaster == self.name && toast.window == Some(here));
            let edges = seat.update(cx, |seat, _| {
                for wanted in std::iter::once(position).chain(toasts.iter().map(edge)) {
                    if !seat.edges.contains(&wanted) {
                        seat.edges.push(wanted);
                    }
                }
                seat.edges.clone()
            });
            let stacks: Vec<_> = edges
                .into_iter()
                .map(|at| {
                    let mut options = self.options.clone();
                    // Only the main stack answers the hotkey.
                    options.hotkey = options.hotkey.filter(|_| at == position);
                    options.position = at;
                    AnimatedToastStack {
                        options,
                        ..AnimatedToastStack::new(("stack", at as usize))
                    }
                    .placement(ToastPlacement::Fixed)
                    .toasts(toasts.iter().filter(|toast| edge(toast) == at).cloned())
                    .on_dismiss(|id, _, cx| Toast::dismiss(id, cx))
                })
                .collect();
            div().absolute().children(stacks)
        })
    }
}

/// A stack of toasts that you keep yourself, in a [`ToastList`]. For toasts that any code can
/// show, use a [`Toaster`].
///
/// ```
/// # use beui::{animated_toast_stack::*, prelude::*};
/// struct Uploads {
///     toasts: ToastList,
/// }
///
/// impl Render for Uploads {
///     fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
///         let this = cx.weak_entity();
///         AnimatedToastStack::new("uploads")
///             .toasts(self.toasts.toasts().to_vec())
///             .on_dismiss(move |id, _, cx| {
///                 this.update(cx, |this, cx| {
///                     this.toasts.dismiss(id);
///                     cx.notify();
///                 })
///                 .ok();
///             })
///     }
/// }
/// # use gpui::{Context, Render};
/// ```
#[derive(IntoElement)]
pub struct AnimatedToastStack {
    id: ElementId,
    toasts: Vec<Toast>,
    on_dismiss: Option<OnDismiss>,
    placement: ToastPlacement,
    options: Options,
}

impl AnimatedToastStack {
    /// Shows nothing until it has [`toasts`](Self::toasts). `id` must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            toasts: Vec::new(),
            on_dismiss: None,
            placement: ToastPlacement::default(),
            options: Options::default(),
        }
    }

    /// The toasts to show, oldest first.
    pub fn toasts(mut self, toasts: impl IntoIterator<Item = Toast>) -> Self {
        self.toasts = toasts.into_iter().collect();
        self
    }

    /// Called when a toast closes: by hand, by a swipe or when its time runs out. Take it out of
    /// your list here. Toasts can't close without this.
    pub fn on_dismiss(
        mut self,
        handler: impl Fn(&ToastId, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }

    /// Whether it stays in the layout or goes to an edge, [`ToastPlacement::Static`] by default.
    pub fn placement(mut self, placement: ToastPlacement) -> Self {
        self.placement = placement;
        self
    }
}

options!(AnimatedToastStack);

impl RenderOnce for AnimatedToastStack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            toasts,
            on_dismiss,
            placement,
            options,
        } = self;
        crate::scope::scoped(id, window, |window| {
            let state = window.use_keyed_state("state", cx, State::new);
            let has_toasts = !toasts.is_empty();
            let focus = state.read(cx).focus.clone();
            let mut focused = focus.contains_focused(window, cx);
            if let Some(elsewhere) = window.focused(cx).filter(|_| !focused) {
                state.update(cx, |state, _| state.restore = Some(elsewhere.downgrade()));
            }
            if focused && !has_toasts {
                // Or the next toast would arrive into an open stack and stay for good.
                focused = false;
                let state = state.clone();
                window.on_next_frame(move |window, cx| {
                    state.update(cx, |state, cx| state.give_focus_back(window, cx));
                });
            }

            let visible = toasts.len().saturating_sub(options.max_visible.max(1));
            let visible = toasts[visible..].to_vec();
            // One toast hides the others, so all of them are read out from here.
            let spoken: Vec<_> = toasts
                .iter()
                .filter(|_| window.is_a11y_active())
                .map(|toast| text(toast.spoken()).id(toast.key().0).live())
                .collect();
            let closes = on_dismiss.is_some();
            let was_reading = state.read(cx).reading;
            let status = state.update(cx, |state, cx| {
                state.hotkey = options.hotkey.clone();
                state.on_dismiss = on_dismiss;
                state.sync(toasts, focused, options.duration, window, cx)
            });
            let reading = state.read(cx).reading;
            if reading != was_reading {
                let handler = if reading {
                    options.on_pause.clone()
                } else {
                    options.on_resume.clone()
                };
                if let Some(handler) = handler {
                    window.defer(cx, move |window, cx| handler(window, cx));
                }
            }
            if let Some(status) = status.filter(|_| options.sound) {
                match status {
                    ToastStatus::Error => crate::sounds::ERROR.play(cx),
                    ToastStatus::Success => crate::sounds::SUCCESS.play(cx),
                    ToastStatus::Loading => crate::sounds::POP.play_with(0.6, 1., cx),
                    _ => crate::sounds::NOTIFY.play(cx),
                }
            }

            let open = options.expand || reading;
            let reduce = motion::reduced_motion(cx);
            state.update(cx, |state, _| {
                state.arrange(
                    &visible,
                    open,
                    options.render_toast.is_some(),
                    options.position.is_bottom(),
                    reduce,
                )
            });

            let viewport = window.viewport_size();
            let width = px(360.).min(viewport.width - px(32.)).max(px(0.));
            let rows = stack_rows(&state, &options, closes, width, window, cx);
            let shown = bounds_tracker("shown", window, cx);
            let layer = (!rows.is_empty()).then(|| {
                let section = div()
                    .id("section")
                    // Has the height of the toasts but no width, so that it holds the focus
                    // without taking presses beside them.
                    .w(px(0.))
                    .flex_none()
                    .role(Role::Region)
                    .aria_label(options.region_label.clone())
                    .when_some(options.hotkey.as_ref(), |this, key| {
                        this.aria_keyshortcuts(shortcut(key))
                    })
                    .track_focus(&focus.tab_stop(has_toasts))
                    .on_key_down({
                        let state = state.clone();
                        move |event, window, cx| {
                            if event.keystroke.key == "escape" {
                                state.update(cx, |state, cx| {
                                    state.close(cx);
                                    state.give_focus_back(window, cx);
                                });
                            }
                        }
                    })
                    .child(Rows {
                        rows,
                        state: state.clone(),
                        width,
                        gap: options.gap,
                        from_bottom: options.position.is_bottom(),
                        along: options.position.along(),
                    });
                let mut layer = div()
                    .flex()
                    .flex_none()
                    .w(width)
                    .child(
                        div()
                            .id("spoken")
                            .absolute()
                            .size(px(0.))
                            .overflow_hidden()
                            .children(spoken),
                    )
                    .child(section)
                    .child(shown.probe());
                layer = match placement {
                    ToastPlacement::Static => layer.relative(),
                    _ => layer.absolute(),
                };
                layer.style().refine(&options.style);
                layer
            });
            layer
                .map(|layer| match placement {
                    ToastPlacement::Static => layer.into_any_element(),
                    ToastPlacement::Absolute => {
                        // A box as wide as the parent, to centre in.
                        let across = div().absolute().left_0().right_0().h(px(0.));
                        let across = if options.position.is_bottom() {
                            across.bottom_0()
                        } else {
                            across.top_0()
                        };
                        let parent = bounds_tracker("parent", window, cx);
                        let space = parent.get(cx).map_or(width, |bounds| bounds.size.width);
                        across
                            .child(parent.probe())
                            .child(anchor(layer, &options, width, space, viewport.width))
                            .into_any_element()
                    }
                    ToastPlacement::Fixed => {
                        let layer = anchor(layer, &options, width, viewport.width, viewport.width);
                        overlay("layer", layer)
                            .panel(&shown)
                            .notice()
                            .into_any_element()
                    }
                })
                .unwrap_or_else(|| div().absolute().into_any_element())
        })
    }
}

/// A key as ARIA writes it, such as `Alt+T`.
fn shortcut(key: &Keystroke) -> String {
    let modifiers = key.modifiers;
    let names = [
        (modifiers.alt, "Alt+"),
        (modifiers.control, "Control+"),
        (modifiers.platform, "Meta+"),
        (modifiers.shift, "Shift+"),
    ];
    let held = names.iter().filter(|(held, _)| *held);
    let held: String = held.map(|(_, name)| *name).collect();
    held + &key.key.to_uppercase()
}

/// Puts the layer at its edge of something `space` wide.
fn anchor(
    layer: gpui::Div,
    options: &Options,
    width: Pixels,
    space: Pixels,
    window: Pixels,
) -> gpui::Div {
    let offset = if window < px(640.) {
        options.mobile_offset
    } else {
        options.offset
    };
    let layer = if options.position.is_bottom() {
        layer.bottom(offset.bottom)
    } else {
        layer.top(offset.top)
    };
    match options.position.along() {
        0. => layer.left(offset.left),
        1. => layer.right(offset.right),
        _ => layer.left((space - width) / 2.),
    }
}

fn stack_rows(
    state: &Entity<State>,
    options: &Options,
    closes: bool,
    width: Pixels,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Row> {
    let now = motion::now(cx);
    let shown = state.read(cx).shown.clone().unwrap_or_default();
    let mut rows = Vec::with_capacity(shown.len());
    let mut gone = Vec::new();
    for shown in shown {
        let id = shown.toast.key();
        let row = window.with_id(id.0.clone(), |window| {
            row(shown, state, options, closes, width, now, window, cx)
        });
        match row {
            Some(row) => rows.push(row),
            None => gone.push(id),
        }
    }
    if !gone.is_empty() {
        state.update(cx, |state, cx| state.forget(&gone, cx));
        let focus = state.read(cx).focus.clone();
        if !rows.is_empty() && focus.contains_focused(window, cx) {
            // A button of a toast that has gone takes its focus along.
            window.on_next_frame(move |window, cx| {
                if window.focused(cx).is_none() {
                    focus.focus(window, cx);
                }
            });
        }
    }
    rows
}

/// One toast, with the stack's back layers behind it when it is in front. `None` once it has left.
#[expect(clippy::too_many_arguments, reason = "all of it is the stack's")]
fn row(
    shown: Shown,
    state: &Entity<State>,
    options: &Options,
    closes: bool,
    width: Pixels,
    now: f64,
    window: &mut Window,
    cx: &mut App,
) -> Option<Row> {
    let reduce = motion::reduced_motion(cx);
    let Shown {
        toast,
        back_layers,
        enter,
        exit,
        slide,
        flung,
        ..
    } = shown;
    let id = toast.key();
    let leaving = exit.is_some();
    let target = exit.unwrap_or([1., 0., 1.]);
    let transition = match (reduce, leaving) {
        (true, _) => FADE,
        (false, true) => EXIT,
        (false, false) => ENTER,
    };
    let at = animated_from("motion", enter, target, transition, window, cx);
    if leaving && at == target {
        return None;
    }
    let slid = slide.at(now);
    if slid.is_some() {
        window.request_animation_frame();
    }
    let mut slid = slid.unwrap_or_default();
    // How far on its way out a thrown toast is.
    let thrown = if leaving && !reduce { 1. } else { 0. };
    let thrown = animated("thrown", thrown, EXIT, window, cx);
    if let Some(to) = flung.filter(|_| leaving) {
        slid = slid.between(&to, thrown);
    }

    let edge = if options.position.is_bottom() {
        1.
    } else {
        -1.
    };
    let dismissible = toast.is_dismissible() && closes;
    if !dismissible && !leaving {
        state.update(cx, |state, _| state.keep(&id, now));
    }
    let close: Close = (!leaving && closes).then(|| {
        let state = state.clone();
        Rc::new(move |toast: &Toast, window: &mut Window, cx: &mut App| {
            State::close_toast(&state, toast, window, cx)
        }) as _
    });
    let layers = back(&toast, options, back_layers, edge, reduce, window, cx);
    let over = |part: bool| {
        let (state, id) = (state.clone(), id.clone());
        move |over: &bool, window: &mut Window, cx: &mut App| {
            if !window.last_input_was_touch() {
                state.update(cx, |state, cx| state.hover((id.clone(), part), *over, cx));
            }
        }
    };
    let peek = px(TUCK * back_layers as f32);
    let focus = state.read(cx).focus.clone();
    let tap = state.clone();
    let mut element = div()
        .id(id.0.clone())
        .relative()
        .flex()
        .flex_col()
        .max_w(width)
        .role(Role::ListItem)
        .aria_label(toast.spoken())
        .block_mouse_except_scroll()
        .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
        .on_hover(over(false))
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            // A press on a toast focuses the stack, as it is what can take focus there.
            if !window.default_prevented() {
                focus.focus(window, cx);
                window.prevent_default();
            }
        })
        .on_click(move |_, window, cx| {
            if window.last_input_was_touch() && !window.default_prevented() {
                tap.update(cx, |state, cx| state.tap(cx));
            }
        })
        .when(back_layers > 0, |this| {
            // What peeks out belongs to the stack too.
            let strip = div()
                .id("peek")
                .absolute()
                .left_0()
                .right_0()
                .h(peek)
                .block_mouse_except_scroll()
                .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
                .on_hover(over(true));
            this.child(if edge > 0. {
                strip.top(-peek)
            } else {
                strip.bottom(-peek)
            })
        })
        .children(layers);
    if dismissible && !leaving {
        let directions = options.swipe_directions.clone();
        let directions = directions.unwrap_or_else(|| options.position.swipes());
        let (state, toast) = (state.clone(), toast.clone());
        element = draggable("swipe", element, window, cx, move |event, window, cx| {
            State::swipe(&state, &toast, event, &directions, window, cx);
        });
    }
    let element = element.child(body::body(&toast, options, dismissible, close, window, cx));
    let [opacity, y, scale] = at;
    Some(Row {
        id,
        leaving,
        slide: slid,
        element: effect(element)
            .opacity(opacity)
            .transform(Transform::new().translate(0., y).scale(scale))
            .origin(0.5, if edge > 0. { 1. } else { 0. })
            .into_any_element(),
    })
}

/// The edges of older toasts behind the newest one, farthest first.
fn back(
    toast: &Toast,
    options: &Options,
    count: usize,
    edge: f32,
    reduce: bool,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    let rich = toast.rich_colors.unwrap_or(options.rich_colors);
    let (background, border) = body::surface(toast, rich, cx.theme());
    let mut layers = Vec::new();
    for level in (1..=BACK_LAYERS).rev() {
        const HIDDEN: [f32; 3] = [0., 0., 1.];
        let n = level as f32;
        let (target, transition) = if level <= count {
            let opacity = if level == 1 { 1. } else { 0.6 };
            let enter = if reduce { Transition::NONE } else { ENTER };
            ([opacity, -TUCK * n * edge, 1. - SHRINK * n], enter)
        } else {
            (HIDDEN, EXIT)
        };
        let at = animated(("layer", level), target, transition, window, cx);
        if at == HIDDEN {
            continue;
        }
        let [opacity, y, scale] = at;
        let layer = div()
            .size_full()
            .rounded(body::radius(toast))
            .border_1()
            .border_color(border)
            .bg(background);
        layers.push(
            div()
                .cover()
                .child(
                    effect(layer)
                        .opacity(opacity)
                        .transform(Transform::new().translate(0., y).scale(scale))
                        // From the edge that peeks out, so that each shows exactly `TUCK`.
                        .origin(0.5, if edge > 0. { 0. } else { 1. }),
                )
                .into_any_element(),
        );
    }
    layers
}
