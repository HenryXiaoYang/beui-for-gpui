//! When a tooltip opens and closes.

use super::{OnOpenChange, geometry::Grace};
use crate::{overlay::Placed, prelude::*};
use gpui::{Bounds, Context, FocusHandle, Global, Hitbox, Point, Subscription, Task, WeakEntity};
use std::{cell::RefCell, time::Duration};

/// How long tooltips wait.
#[derive(Clone, Copy)]
pub(super) struct Timing {
    pub(super) delay: Duration,
    pub(super) close_delay: Duration,
    pub(super) skip_delay: Duration,
}

thread_local! {
    /// What the `TooltipProvider`s around the element being laid out say.
    pub(super) static TIMING: RefCell<Timing> = const { RefCell::new(Timing {
        delay: Duration::from_millis(120),
        close_delay: Duration::ZERO,
        skip_delay: Duration::from_millis(300),
    }) };
}

/// The tooltip on screen, and when the last one left it. Moving along a toolbar is instant after
/// the first label, and only one shows at a time.
#[derive(Default)]
struct Showing {
    current: Option<WeakEntity<State>>,
    last_closed: Option<f64>,
}

impl Global for Showing {}

/// The props that listeners read.
pub(super) struct Settings {
    pub(super) timing: Timing,
    pub(super) hidden: bool,
    pub(super) controlled: bool,
    pub(super) external: bool,
    pub(super) follow_cursor: bool,
    pub(super) on_open_change: Option<OnOpenChange>,
}

pub(super) struct State {
    pub(super) settings: Option<Settings>,
    pub(super) open: bool,
    /// Shows and hides without a fade: keyboard focus, a warm toolbar, a label being replaced.
    pub(super) instant: bool,
    pub(super) open_timer: Option<Task<()>>,
    pub(super) close_timer: Option<Task<()>>,
    pub(super) grace: Option<Grace>,
    pub(super) over_trigger: bool,
    pub(super) over_surface: bool,
    /// The pointer came with a button down, so it isn't resting here.
    pub(super) dragged_in: bool,
    /// An external anchor was pressed, and keeps the pointer to itself until it is released.
    pub(super) held: bool,
    /// A press put the tooltip away until the pointer leaves.
    pub(super) suppressed: bool,
    pub(super) keyboard_focus: bool,
    /// The window went away while the trigger had the focus. Coming back to it shows nothing.
    away: bool,
    /// The pointer left the window, whose last known position is out of date.
    pub(super) outside_window: bool,
    /// Where the trigger is, and whether it is scrolled out of sight.
    pub(super) trigger: Option<(Bounds<Pixels>, bool)>,
    /// The surface, while it takes the pointer.
    pub(super) surface: Option<Hitbox>,
    pub(super) cursor: Option<Point<Pixels>>,
    pub(super) placed: Option<Placed>,
    pub(super) focus: FocusHandle,
    _subscriptions: [Subscription; 3],
}

impl State {
    pub(super) fn new(open: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        // GPUI tells of focus while it is still drawing, when a change wouldn't be drawn.
        let subscriptions = [
            cx.on_focus_in(&focus, window, |this, window, cx| {
                if std::mem::take(&mut this.away) {
                    return;
                }
                cx.defer_in(window, |this, window, cx| {
                    let external = this.settings.as_ref().is_some_and(|s| s.external);
                    if !external && window.last_input_was_keyboard() {
                        this.keyboard_focus = true;
                        this.open_now(true, window, cx);
                    }
                });
            }),
            cx.on_focus_out(&focus, window, |this, _, window, cx| {
                this.away = !window.is_window_active();
                cx.defer_in(window, |this, window, cx| {
                    let from_keyboard = std::mem::take(&mut this.keyboard_focus);
                    this.finish(from_keyboard, window, cx);
                });
            }),
            // An inactive window doesn't hear that the pointer has left.
            cx.observe_window_activation(window, |this, window, cx| {
                if !window.is_window_active() {
                    this.finish(false, window, cx);
                }
            }),
        ];
        Self {
            settings: None,
            open,
            instant: false,
            open_timer: None,
            close_timer: None,
            grace: None,
            over_trigger: false,
            over_surface: false,
            held: false,
            dragged_in: false,
            suppressed: false,
            keyboard_focus: false,
            away: false,
            outside_window: false,
            trigger: None,
            surface: None,
            cursor: None,
            placed: None,
            focus,
            _subscriptions: subscriptions,
        }
    }

    pub(super) fn sync(
        &mut self,
        settings: Settings,
        open: Option<bool>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let was_hidden = self.settings.as_ref().is_some_and(|s| s.hidden);
        // An external owner swaps the content as it goes and closes for itself.
        let hide = settings.hidden && !was_hidden && !settings.external;
        self.settings = Some(settings);
        if let Some(open) = open {
            self.open = open;
        }
        if hide {
            self.finish(false, window, cx);
        }
        if window.last_input_was_keyboard() {
            self.cursor = None;
        }
    }

    /// Nothing is on screen any more.
    pub(super) fn gone(&mut self) {
        self.surface = None;
        self.over_surface = false;
        self.placed = None;
        if !self.over_trigger {
            self.cursor = None;
        }
    }

    fn timing(&self) -> Timing {
        self.settings.as_ref().map_or_else(
            || TIMING.with_borrow(Timing::clone),
            |settings| settings.timing,
        )
    }

    fn hidden(&self) -> bool {
        self.settings.as_ref().is_none_or(|s| s.hidden)
    }

    fn clear_timers(&mut self) {
        self.open_timer = None;
        self.close_timer = None;
    }

    fn commit(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.open == open {
            return;
        }
        let Some(settings) = &self.settings else {
            return;
        };
        if !settings.controlled {
            self.open = open;
        }
        cx.notify();
        if let Some(changed) = settings.on_open_change.clone() {
            // This may run while GPUI draws, when what the caller changes would not be drawn.
            window.defer(cx, move |window, cx| changed(open, window, cx));
        }
    }

    fn open_now(&mut self, instant: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_timers();
        self.grace = None;
        if self.hidden() {
            return;
        }
        let this = cx.weak_entity();
        let replaced = cx
            .default_global::<Showing>()
            .current
            .replace(this.clone())
            .filter(|current| *current != this)
            .and_then(|current| current.upgrade());
        // The label being replaced leaves at once, so two never show together.
        if let Some(replaced) = replaced {
            replaced.update(cx, |other, cx| other.finish(true, window, cx));
        }
        self.instant = instant;
        self.commit(true, window, cx);
    }

    pub(super) fn finish(&mut self, instant: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_timers();
        self.grace = None;
        let (this, now) = (cx.weak_entity(), motion::now(cx));
        let showing = cx.default_global::<Showing>();
        if showing.current.as_ref() == Some(&this) {
            showing.current = None;
        }
        if self.open {
            showing.last_closed = Some(now);
            self.instant = instant;
        }
        self.commit(false, window, cx);
    }

    fn request_open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_timers();
        if self.open || self.hidden() {
            return;
        }
        let Timing {
            delay, skip_delay, ..
        } = self.timing();
        let now = motion::now(cx);
        let this = cx.weak_entity();
        let showing = cx.default_global::<Showing>();
        // Another label shows, as the pointer crosses over from it, or one closed a moment ago.
        let warm = showing
            .current
            .as_ref()
            .is_some_and(|current| *current != this && current.upgrade().is_some())
            || showing
                .last_closed
                .is_some_and(|closed| now - closed < skip_delay.as_secs_f64());
        if warm {
            self.open_now(true, window, cx);
        } else if delay.is_zero() {
            self.open_now(false, window, cx);
        } else {
            self.open_timer = Some(Self::after(delay, window, cx, |this, window, cx| {
                this.open_now(false, window, cx)
            }));
        }
    }

    fn request_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let delay = self.timing().close_delay;
        self.close_after(delay, window, cx);
    }

    fn close_after(&mut self, delay: Duration, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_timers();
        if delay.is_zero() {
            self.finish(false, window, cx);
        } else {
            self.close_timer = Some(Self::after(delay, window, cx, |this, window, cx| {
                this.finish(false, window, cx)
            }));
        }
    }

    fn after(
        delay: Duration,
        window: &mut Window,
        cx: &mut Context<Self>,
        run: fn(&mut Self, &mut Window, &mut Context<Self>),
    ) -> Task<()> {
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(delay).await;
            cx.update(|window, cx| this.update(cx, |this, cx| run(this, window, cx)).ok())
                .ok();
        })
    }

    /// The pointer moved, or something moved under it.
    pub(super) fn pointer_moved(
        &mut self,
        at: Point<Pixels>,
        over_trigger: bool,
        over_surface: bool,
        pressed: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(&Settings {
            external,
            follow_cursor,
            ..
        }) = self.settings.as_ref()
        else {
            return;
        };
        self.held &= pressed;
        if follow_cursor && (over_trigger || self.held) && self.cursor != Some(at) {
            self.cursor = Some(at);
            if self.open {
                cx.notify();
            }
        }
        let was_over_trigger = std::mem::replace(&mut self.over_trigger, over_trigger);
        let was_over_surface = std::mem::replace(&mut self.over_surface, over_surface);
        let trigger = self.trigger.map(|(bounds, _)| bounds);
        let surface = self.surface.as_ref().map(|surface| surface.bounds);
        let corridor = |from: Option<_>, to: Option<_>| Some(Grace::new(at, from?, to?));

        // One move can leave the trigger and enter the surface, and leaving comes first.
        if was_over_trigger && !over_trigger && !external {
            let rested = !std::mem::take(&mut self.dragged_in);
            if rested {
                self.suppressed = false;
            }
            if rested && !self.keyboard_focus {
                if self.open_timer.is_some() {
                    self.clear_timers();
                } else {
                    self.grace = corridor(trigger, surface).filter(|_| self.open);
                    if self.grace.is_none() {
                        self.request_close(window, cx);
                    }
                }
            }
        }
        if was_over_surface && !over_surface && self.open {
            if external {
                // Bridges the small gap back onto a chart, which reopens it on its own terms.
                self.close_after(Duration::from_millis(100), window, cx);
            } else {
                self.grace = corridor(surface, trigger);
            }
        }
        if over_trigger && !was_over_trigger && !external {
            self.dragged_in = pressed;
            if !pressed {
                self.grace = None;
                self.close_timer = None;
                if !self.suppressed {
                    self.request_open(window, cx);
                }
            }
        }
        if over_surface && !was_over_surface {
            self.grace = None;
            self.clear_timers();
        }
        if self.grace.as_ref().is_some_and(|grace| !grace.holds(at)) {
            self.request_close(window, cx);
        }
    }

    pub(super) fn pointer_left_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.outside_window = true;
        if self.held {
            return;
        }
        if !self.over_trigger && !self.over_surface && self.grace.is_none() {
            return;
        }
        self.over_trigger = false;
        self.over_surface = false;
        self.dragged_in = false;
        self.suppressed = false;
        if !self.keyboard_focus {
            self.request_close(window, cx);
        }
    }

    pub(super) fn pointer_pressed(
        &mut self,
        over_trigger: bool,
        over_surface: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let external = self.settings.as_ref().is_some_and(|s| s.external);
        self.held = over_trigger && external;
        if over_surface || (over_trigger && external) {
            return;
        }
        // Hovering a control that was just pressed shouldn't bring its label back.
        self.suppressed |= over_trigger;
        if over_trigger || self.open {
            self.finish(false, window, cx);
        }
    }
}
