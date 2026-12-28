//! What a stack remembers between frames.

use super::{
    BACK_LAYERS, OnDismiss, RISE, SHRINK, TUCK,
    rows::Places,
    swipe::Slide,
    timers::Countdowns,
    toast::{Toast, ToastId, ToastStatus},
};
use crate::{interaction::DragEvent, motion, overlay::Side};
use gpui::{
    App, Context, Entity, FocusHandle, Keystroke, Subscription, Task, WeakFocusHandle, Window,
};
use std::time::Duration;

/// Closing waits a beat, so that moving the pointer across the gap between two toasts doesn't
/// fold the list.
const COLLAPSE_DELAY: Duration = Duration::from_millis(120);
/// `motion` tells beUI about the end of a drag one frame later.
const FRAME: Duration = Duration::from_millis(16);

/// A toast on screen, or one that is leaving.
#[derive(Clone)]
pub(super) struct Shown {
    pub toast: Toast,
    /// 0 is the newest toast, at the anchored edge.
    depth: usize,
    pub back_layers: usize,
    /// The opacity, offset and scale it comes in from.
    pub enter: [f32; 3],
    /// Those it leaves to, once it does.
    pub exit: Option<[f32; 3]>,
    pub slide: Slide,
    /// Where it was thrown to.
    pub flung: Option<[f32; 2]>,
}

pub(super) struct State {
    pub focus: FocusHandle,
    /// What had focus before the stack.
    pub restore: Option<WeakFocusHandle>,
    /// `None` before the first frame, whose toasts are there already.
    pub shown: Option<Vec<Shown>>,
    /// The toasts the stack held in the last frame, drawn or tucked away.
    held: Vec<ToastId>,
    toasts: Vec<Toast>,
    pub on_dismiss: Option<OnDismiss>,
    countdowns: Countdowns,
    /// When the next countdown runs out, and what waits for it.
    next: Option<(f64, Task<()>)>,
    /// What the pointer is over: toasts, and what peeks out behind them.
    over: Vec<(ToastId, bool)>,
    hovered: bool,
    /// Opened by a tap on a touch screen.
    pub tapped: bool,
    collapse: Option<Task<()>>,
    /// Someone is reading the stack.
    pub reading: bool,
    pub hotkey: Option<Keystroke>,
    pub places: Places,
    _subscriptions: [Subscription; 2],
}

impl State {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let handle = window.window_handle();
        let this = cx.weak_entity();
        let app: &mut App = cx;
        let hotkey = app.observe_keystrokes(move |event, window, cx| {
            if window.window_handle() != handle {
                return;
            }
            this.update(cx, |this, cx| {
                let pressed = this.hotkey.as_ref().is_some_and(|hotkey| {
                    hotkey.key == event.keystroke.key
                        && hotkey.modifiers == event.keystroke.modifiers
                });
                if pressed && !this.toasts.is_empty() {
                    this.focus.focus(window, cx);
                }
            })
            .ok();
        });
        let this = cx.weak_entity();
        let visibility = window.observe_window_visibility(move |_, _, cx| {
            this.update(cx, |_, cx| cx.notify()).ok();
        });
        Self {
            focus: cx.focus_handle(),
            restore: None,
            shown: None,
            held: Vec::new(),
            toasts: Vec::new(),
            on_dismiss: None,
            countdowns: Countdowns::default(),
            next: None,
            over: Vec::new(),
            hovered: false,
            tapped: false,
            collapse: None,
            reading: false,
            hotkey: None,
            places: Places::default(),
            _subscriptions: [hotkey, visibility],
        }
    }

    /// Lets focus go back to where it was.
    pub fn give_focus_back(&mut self, window: &mut Window, cx: &mut App) {
        if !self.focus.contains_focused(window, cx) {
            return;
        }
        match self.restore.take().and_then(|focus| focus.upgrade()) {
            Some(focus) => focus.focus(window, cx),
            None => window.blur(cx),
        }
    }

    /// Takes in all of the toasts and runs their countdowns. Returns the most important thing
    /// that happened since the last frame.
    pub fn sync(
        &mut self,
        toasts: Vec<Toast>,
        focused: bool,
        duration: Duration,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<ToastStatus> {
        let first = self.shown.is_none();
        let news = news(&self.toasts, &toasts).filter(|_| !first);
        self.toasts = toasts;
        if self.toasts.is_empty() {
            // The next toast arrives into a closed stack, and its countdown runs.
            (self.hovered, self.tapped, self.collapse) = (false, false, None);
        }
        self.reading = (self.hovered || focused || self.tapped) && !self.toasts.is_empty();
        let held = self.reading || !window.is_visible();
        let now = motion::now(cx);
        let next = self.countdowns.sync(&self.toasts, duration, held, now);
        if next != self.next.as_ref().map(|(at, _)| *at) {
            self.next = next.map(|at| {
                let left = Duration::from_secs_f64((at - now).max(0.));
                let timer = cx.background_executor().timer(left);
                let this = cx.weak_entity();
                let wait = window.spawn(cx, async move |cx| {
                    timer.await;
                    cx.update(|window, cx| {
                        if let Some(this) = this.upgrade() {
                            Self::expire(&this, window, cx);
                        }
                    })
                    .ok();
                });
                (at, wait)
            });
        }
        news
    }

    fn expire(this: &Entity<Self>, window: &mut Window, cx: &mut App) {
        let now = motion::now(cx);
        let (over, on_dismiss) = this.update(cx, |this, cx| {
            cx.notify();
            let mut over = this.toasts.clone();
            over.retain(|toast| this.countdowns.finish(&toast.key(), now));
            // Dropping the task that runs this only stops it at its next await, and it has none.
            this.next = None;
            (over, this.on_dismiss.clone())
        });
        for toast in over {
            if let Some(on_auto_close) = &toast.on_auto_close {
                on_auto_close(&toast, window, cx);
            }
            if let Some(on_dismiss) = &on_dismiss {
                on_dismiss(&toast.key(), window, cx);
            }
        }
    }

    /// Someone closed `toast`.
    pub fn close_toast(this: &Entity<Self>, toast: &Toast, window: &mut Window, cx: &mut App) {
        let on_dismiss = this.read(cx).on_dismiss.clone();
        if let Some(on_dismiss) = on_dismiss {
            if let Some(handler) = &toast.on_dismiss {
                handler(toast, window, cx);
            }
            on_dismiss(&toast.key(), window, cx);
        }
    }

    pub fn swipe(
        this: &Entity<Self>,
        toast: &Toast,
        event: &DragEvent,
        directions: &[Side],
        window: &mut Window,
        cx: &mut App,
    ) {
        let (now, id) = (motion::now(cx), toast.key());
        let reduce = motion::reduced_motion(cx);
        let to = this.update(cx, |this, cx| {
            cx.notify();
            this.find(&id)?.slide.drag(event, directions, now)
        });
        let Some(to) = to else { return };
        let (this, toast) = (this.clone(), toast.clone());
        window
            .spawn(cx, async move |cx| {
                cx.background_executor().timer(FRAME).await;
                cx.update(|window, cx| {
                    this.update(cx, |this, _| {
                        if let Some(shown) = this.find(&id) {
                            shown.flung = (!reduce).then_some(to);
                        }
                    });
                    Self::close_toast(&this, &toast, window, cx);
                })
                .ok();
            })
            .detach();
    }

    /// Lets a toast that can't be swiped go back to its place.
    pub fn keep(&mut self, id: &ToastId, now: f64) {
        if let Some(shown) = self.find(id) {
            shown.slide.drop(now);
        }
    }

    fn find(&mut self, id: &ToastId) -> Option<&mut Shown> {
        let mut shown = self.shown.iter_mut().flatten();
        shown.find(|shown| shown.toast.key() == *id)
    }

    /// The pointer came over a part of the stack or left it.
    pub fn hover(&mut self, part: (ToastId, bool), over: bool, cx: &mut Context<Self>) {
        self.over.retain(|other| *other != part);
        if over {
            self.over.push(part);
            self.collapse = None;
            if !self.hovered {
                self.hovered = true;
                cx.notify();
            }
        } else {
            self.collapse_soon(cx);
        }
    }

    fn collapse_soon(&mut self, cx: &mut Context<Self>) {
        if !self.over.is_empty() || !self.hovered {
            return;
        }
        self.collapse = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(COLLAPSE_DELAY).await;
            this.update(cx, |this, cx| {
                // The pointer may have come back in the meantime.
                if this.over.is_empty() {
                    this.hovered = false;
                    cx.notify();
                }
            })
            .ok();
        }));
    }

    pub fn tap(&mut self, cx: &mut Context<Self>) {
        self.tapped = !self.tapped;
        cx.notify();
    }

    /// Folds the list, whatever opened it.
    pub fn close(&mut self, cx: &mut Context<Self>) {
        (self.hovered, self.tapped) = (false, false);
        cx.notify();
    }

    /// Lets go of toasts that have left. The pointer may still be where they were.
    pub fn forget(&mut self, gone: &[ToastId], cx: &mut Context<Self>) {
        if let Some(shown) = &mut self.shown {
            shown.retain(|shown| !gone.contains(&shown.toast.key()));
        }
        let before = self.over.len();
        self.over.retain(|(id, _)| !gone.contains(id));
        if self.over.len() != before {
            self.collapse_soon(cx);
        }
    }

    /// Decides what to draw of the toasts the stack holds, which are given oldest first.
    pub fn arrange(
        &mut self,
        toasts: &[Toast],
        open: bool,
        custom: bool,
        from_bottom: bool,
        reduce: bool,
    ) {
        let (edge, held) = (if from_bottom { 1. } else { -1. }, &self.held);
        let ids: Vec<_> = toasts.iter().map(Toast::key).collect();
        let first = self.shown.is_none();
        // Your own content has a shape the back layers can't match, so it stands alone.
        let custom = custom || toasts.last().is_some_and(|newest| newest.custom.is_some());
        let layers = if open || custom {
            0
        } else {
            toasts.len().saturating_sub(1).min(BACK_LAYERS)
        };
        let count = if open { toasts.len() } else { 1 };
        let column = toasts.iter().rev().take(count).enumerate();
        let column = column.map(|(depth, toast)| Shown {
            toast: toast.clone(),
            depth,
            back_layers: if depth == 0 { layers } else { 0 },
            enter: match depth {
                _ if first => [1., 0., 1.],
                _ if reduce => [0., 0., 1.],
                // It just arrived.
                0 if !held.contains(&toast.key()) => [0., RISE * edge, 1.],
                // It comes forward from the back.
                0 => [0., -TUCK * edge, 1. - SHRINK],
                // The list fans out: it slides out from behind the one in front.
                _ => [0., RISE * 1.5 * edge, 1. - SHRINK],
            },
            exit: None,
            slide: Slide::Rest,
            flung: None,
        });
        let old = self.shown.take().unwrap_or_default();
        self.shown = Some(merge(old, column.collect(), |leaving| {
            if reduce || leaving.flung.is_some() {
                return [0., 0., 1.];
            }
            if !ids.contains(&leaving.toast.key()) {
                // Dismissed or timed out: it drops back the way it came in.
                return [0., RISE * edge, 1.];
            }
            // Still in the stack: the front toast steps back for a newer one, and a row of the
            // open list folds back behind the front.
            match leaving.depth {
                0 => [0., -TUCK * edge, 1. - SHRINK],
                _ => [0., RISE * 1.5 * edge, 1. - SHRINK],
            }
        }));
        self.held = ids;
    }
}

/// `new` with the toasts of `old` that aren't in it put back at their old places, leaving to
/// `exit`. This is the order `AnimatePresence` keeps, and what is later is on top.
fn merge(old: Vec<Shown>, mut new: Vec<Shown>, exit: impl Fn(&Shown) -> [f32; 3]) -> Vec<Shown> {
    for (i, mut old) in old.into_iter().enumerate() {
        let id = old.toast.key();
        if let Some(same) = new.iter_mut().find(|new| new.toast.key() == id) {
            same.enter = old.enter;
            // One that comes back while it leaves starts over from where it is.
            if old.exit.is_none() {
                (same.slide, same.flung) = (old.slide, old.flung);
            }
        } else {
            if old.exit.is_none() {
                old.exit = Some(exit(&old));
            }
            new.insert(i.min(new.len()), old);
        }
    }
    new
}

/// The most important status that a toast arrived with or settled on, so that a batch of toasts
/// never plays a chord of sounds.
fn news(before: &[Toast], now: &[Toast]) -> Option<ToastStatus> {
    now.iter()
        .filter_map(|toast| {
            let status = toast.get_status();
            let news = match before.iter().find(|old| old.id == toast.id) {
                Some(old) => old.get_status() != status && status != ToastStatus::Loading,
                None => true,
            };
            news.then_some(status)
        })
        .max_by_key(|status| match status {
            ToastStatus::Loading => 0,
            ToastStatus::Neutral | ToastStatus::Info | ToastStatus::Warning => 1,
            ToastStatus::Success => 2,
            ToastStatus::Error => 3,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(id: &'static str) -> Shown {
        Shown {
            toast: Toast::new(id).id(id),
            depth: 0,
            back_layers: 0,
            enter: [0.; 3],
            exit: None,
            slide: Slide::Rest,
            flung: None,
        }
    }

    fn order(shown: &[Shown]) -> String {
        shown
            .iter()
            .map(|shown| {
                let mark = if shown.exit.is_some() { "-" } else { "" };
                format!("{}{mark} ", shown.toast.key().0)
            })
            .collect()
    }

    #[test]
    fn leaving_toasts_keep_their_places() {
        let merge = |old: Vec<Shown>, new: &[&'static str]| {
            merge(old, new.iter().map(|id| shown(id)).collect(), |_| [0.; 3])
        };
        let closed = merge(vec![shown("a")], &["b"]);
        assert_eq!(order(&closed), "a- b ");
        let open = merge(closed, &["b", "a"]);
        assert_eq!(order(&open), "b a ");
        let folded = merge(merge(open, &["c", "b", "a"]), &["c"]);
        assert_eq!(order(&folded), "c b- a- ");
    }

    #[test]
    fn an_error_is_never_drowned_out() {
        let loading = [Toast::loading("a").id("a")];
        let settled = [Toast::success("a").id("a"), Toast::error("b").id("b")];
        assert_eq!(news(&[], &loading), Some(ToastStatus::Loading));
        assert_eq!(news(&loading, &settled), Some(ToastStatus::Error));
        assert_eq!(news(&loading, &settled[..1]), Some(ToastStatus::Success));
        assert_eq!(news(&settled, &settled), None);
        assert_eq!(news(&settled, &loading), None);
    }
}
