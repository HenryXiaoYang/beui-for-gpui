//! What the widget is doing, and the timers that move it on.

use super::{FeedbackData, SLIDE, views::View};
use crate::{
    field::{Field, FieldEvent},
    prelude::*,
};
use gpui::{Context, Entity, FocusHandle, Focusable as _, ScrollHandle, Subscription, Task};
use std::{rc::Rc, time::Duration};

/// Resolves to whether the feedback was sent.
pub type OnSubmit = Rc<dyn Fn(FeedbackData, &mut Window, &mut App) -> Task<bool>>;

/// How long the thanks stay.
const THANKS: Duration = Duration::from_millis(1600);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Idle,
    Open,
    Sending,
    Sent,
    Error,
}

impl Status {
    /// Whether the form has been handed in. It looks so while it leaves, too.
    pub fn submitted(self) -> bool {
        matches!(self, Self::Sending | Self::Sent | Self::Error)
    }
}

pub struct Widget {
    pub status: Status,
    /// What the panel shows, also while it closes.
    pub view: View,
    pub field: Entity<Field>,
    pub scroll: ScrollHandle,
    pub trigger_focus: FocusHandle,
    pub panel_focus: FocusHandle,
    on_submit: Option<OnSubmit>,
    /// Focuses the field, or closes the widget, after a while.
    timer: Option<Task<()>>,
    /// The submission whose answer the panel waits for.
    attempt: usize,
    _typing: Subscription,
}

impl Widget {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| Field::new(window, cx).multiline());
        let typing = cx.subscribe(&field, |this, field, event, cx| {
            if matches!(event, FieldEvent::Change) {
                let field = field.read(cx);
                // shortcut: only the end is kept in view, which is where people type; follow the
                // caret once `Field` tells where it is.
                if field.selection().end == field.text().len() {
                    this.scroll.scroll_to_bottom();
                }
            }
            cx.notify();
        });
        Self {
            status: Status::Idle,
            view: View::Form,
            field,
            scroll: ScrollHandle::new(),
            trigger_focus: cx.focus_handle().tab_stop(true),
            panel_focus: cx.focus_handle(),
            on_submit: None,
            timer: None,
            attempt: 0,
            _typing: typing,
        }
    }

    pub fn sync(
        &mut self,
        on_submit: Option<OnSubmit>,
        placeholder: &SharedString,
        cx: &mut Context<Self>,
    ) {
        self.on_submit = on_submit;
        let busy = self.status.submitted();
        self.field.update(cx, |field, cx| {
            field.set_placeholder(placeholder.clone(), cx);
            field.set_disabled(busy, cx);
        });
    }

    fn set(&mut self, status: Status, window: &mut Window, cx: &mut Context<Self>) {
        self.status = status;
        let view = match status {
            Status::Idle => self.view,
            Status::Open | Status::Sending => View::Form,
            Status::Sent => View::Sent,
            Status::Error => View::Error,
        };
        // What has the focus is about to leave.
        let leaves = status == Status::Idle || view != self.view;
        if leaves && self.panel_focus.contains_focused(window, cx) {
            let next = if status == Status::Idle {
                &self.trigger_focus
            } else {
                &self.panel_focus
            };
            next.focus(window, cx);
        }
        self.view = view;
        cx.notify();
    }

    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Cleared here rather than on closing, when the old message can still be seen.
        self.field.update(cx, |field, cx| field.set_text("", cx));
        self.attempt += 1;
        self.set(Status::Open, window, cx);
        // The caret would show in a panel that is still growing.
        let wait = match SLIDE {
            Transition::Tween { duration, .. } if !motion::reduced_motion(cx) => duration,
            _ => 0.,
        };
        self.timer = Some(cx.spawn_in(window, async move |this, cx| {
            let timer = cx
                .background_executor()
                .timer(Duration::from_secs_f32(wait));
            timer.await;
            this.update_in(cx, |this, window, cx| {
                let focus = this.field.focus_handle(cx);
                focus.focus(window, cx);
            })
            .ok();
        }));
    }

    pub fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.timer = None;
        self.set(Status::Idle, window, cx);
    }

    pub fn has_message(&self, cx: &App) -> bool {
        !self.field.read(cx).text().trim().is_empty()
    }

    pub fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // The button can still be pressed while its view leaves.
        if !matches!(self.status, Status::Open | Status::Error) || !self.has_message(cx) {
            return;
        }
        self.timer = None;
        self.attempt += 1;
        self.set(Status::Sending, window, cx);
        let data = FeedbackData {
            message: self.field.read(cx).text().to_string().into(),
        };
        let sent = match self.on_submit.clone() {
            Some(on_submit) => on_submit(data, window, cx),
            None => Task::ready(true),
        };
        let attempt = self.attempt;
        // Detached, as it is sent even if the widget is gone before.
        cx.spawn_in(window, async move |this, cx| {
            let sent = sent.await;
            this.update_in(cx, |this, window, cx| {
                if this.attempt == attempt {
                    this.answered(sent, window, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn answered(&mut self, sent: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !sent {
            self.set(Status::Error, window, cx);
            return;
        }
        self.set(Status::Sent, window, cx);
        self.timer = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(THANKS).await;
            this.update_in(cx, |this, window, cx| this.close(window, cx))
                .ok();
        }));
    }
}
