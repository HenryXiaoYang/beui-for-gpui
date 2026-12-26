//! Copy button.

use crate::{
    Transform,
    motion::SPRING_SWAP,
    prelude::*,
    shared::pill::{self, Action, Look, Pill, Shape, pill_button},
};
use gpui::{ClipboardItem, Context, Task};
use std::{rc::Rc, time::Duration};

type Value = Rc<dyn Fn(&mut Window, &mut App) -> Task<gpui::Result<SharedString>>>;
type OnCopy = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Copies text and confirms it: the pill tints, the icon blurs into a check that draws itself, and
/// with a label Copy morphs into Copied.
///
/// ```
/// # use beui::{copy_button::CopyButton, prelude::*};
/// CopyButton::new("copy", "cargo add beui").show_label(true);
/// ```
#[derive(IntoElement)]
pub struct CopyButton {
    pill: Pill,
    value: Value,
    on_copy: Option<OnCopy>,
    timeout: Duration,
    show_label: bool,
    labels: CopyButtonLabels,
}

/// The words of a [`CopyButton`].
#[derive(Clone, Debug, PartialEq)]
pub struct CopyButtonLabels {
    /// What it says before a press, "Copy" by default. Without
    /// [`show_label`](CopyButton::show_label) only screen readers hear it.
    pub copy: SharedString,
    /// What it says once the text is copied, "Copied" by default. Screen readers hear it in any
    /// case, and [`show_label`](CopyButton::show_label) shows it.
    pub copied: SharedString,
}

impl Default for CopyButtonLabels {
    fn default() -> Self {
        Self {
            copy: "Copy".into(),
            copied: "Copied".into(),
        }
    }
}

impl CopyButton {
    /// A button that copies `value`.
    pub fn new(id: impl Into<ElementId>, value: impl Into<SharedString>) -> Self {
        let value = value.into();
        Self::lazy(id, move |_, _| Task::ready(Ok(value.clone())))
    }

    /// A button that finds the text to copy when it is pressed. It confirms once the task is done
    /// and the text is on the clipboard, and stays as it is if the task fails. Another press starts
    /// over. The task goes on if the button disappears.
    pub fn lazy(
        id: impl Into<ElementId>,
        value: impl Fn(&mut Window, &mut App) -> Task<gpui::Result<SharedString>> + 'static,
    ) -> Self {
        Self {
            pill: Pill::new(id),
            value: Rc::new(value),
            on_copy: None,
            timeout: Duration::from_millis(1600),
            show_label: false,
            labels: CopyButtonLabels::default(),
        }
    }

    /// Called with the text once it is on the clipboard.
    pub fn on_copy(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_copy = Some(Rc::new(handler));
        self
    }

    /// How long it says that it has copied, 1.6 seconds by default.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Shows Copy and Copied next to the icon.
    pub fn show_label(mut self, show_label: bool) -> Self {
        self.show_label = show_label;
        self
    }
}

pill_button!(
    CopyButton,
    CopyButtonLabels,
    "Plays two quick ticks once the text is copied."
);

const EXIT: Transition = Transition::tween(0.12, Ease::OUT);
/// Fast, so that the swap never shows an empty slot.
const FADE_IN: Transition = Transition::tween(0.12, Ease::OUT);
/// The stroke starts a beat after the check begins to appear.
const DRAW: Transition = Transition::tween(0.28, Ease::OUT).delay(0.06);

#[derive(Default)]
struct State {
    copied: bool,
    /// How often it was pressed, so that only the last press copies.
    presses: usize,
    /// Settles it back after a copy.
    timer: Option<Task<()>>,
}

impl State {
    fn show_copied(&mut self, timeout: Duration, cx: &mut Context<Self>) {
        self.copied = true;
        self.timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(timeout).await;
            this.update(cx, |this, cx| {
                this.copied = false;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }
}

impl RenderOnce for CopyButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.pill.id.clone();
        window.with_id(id, |window| {
            let state = window.use_keyed_state("state", cx, |_, _| State::default());
            let copied = state.read(cx).copied;
            let pointer = pointer("pointer", window, cx);
            let look = if copied {
                Look::tinted(cx)
            } else {
                Look::quiet(self.pill.hovered(&pointer), cx)
            };
            let icon = icon(copied, window, cx);
            let CopyButtonLabels { copy, copied: done } = self.labels;
            let (word, said) = if copied {
                (done.clone(), done)
            } else {
                (copy.clone(), SharedString::default())
            };
            let name = if self.show_label { &word } else { &copy }.clone();

            let (value, on_copy) = (self.value, self.on_copy);
            let (sound, timeout) = (self.pill.sound, self.timeout);
            let press: Action = Rc::new(move |window, cx| {
                let (value, on_copy) = (value(window, cx), on_copy.clone());
                let press = state.update(cx, |state, _| {
                    state.presses += 1;
                    state.presses
                });
                // The button may be gone by the time the text is there.
                let state = state.downgrade();
                window
                    .spawn(cx, async move |cx| {
                        let Ok(value) = value.await else { return };
                        cx.update(|window, cx| {
                            let button = state.upgrade();
                            if button
                                .as_ref()
                                .is_some_and(|it| it.read(cx).presses != press)
                            {
                                return;
                            }
                            cx.write_to_clipboard(ClipboardItem::new_string(value.to_string()));
                            if sound {
                                crate::sounds::COPY.play(cx);
                            }
                            if let Some(button) = button {
                                button.update(cx, |state, cx| state.show_copied(timeout, cx));
                            }
                            if let Some(on_copy) = &on_copy {
                                on_copy(&value, window, cx);
                            }
                        })
                        .ok();
                    })
                    .detach();
            });
            let shape = Shape {
                height: 32.,
                look,
                press: 0.95,
                gap: false,
            };
            self.pill.show(pointer, shape, press, window, cx, |button| {
                button
                    .px_2()
                    .aria_label(name)
                    .child(icon)
                    .when(self.show_label, |this| this.child(pill::word(word)))
                    .child(pill::announcement(said))
            })
        })
    }
}

/// The sheets and the check, each in from a little smaller and blurred and out the same way.
fn icon(copied: bool, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let (small, soft) = if motion::reduced_motion(cx) {
        (1., 0.)
    } else {
        (0.5, 4.)
    };
    let draw = if motion::reduced_motion(cx) {
        Transition::NONE
    } else {
        DRAW
    };
    let mut slot = div().relative().flex_none().size_4();
    for face in pill::faces(copied, EXIT, window, cx) {
        slot = slot.child(window.with_id(usize::from(face.key), |window| {
            let opacity = face.travel("opacity", [0., 1., 0.], FADE_IN, window, cx);
            let scale = face.travel("scale", [small, 1., small], SPRING_SWAP, window, cx);
            let spring = SPRING_SWAP.from_rest();
            let blur = face.travel("blur", [soft, 0., soft], spring, window, cx);
            let icon = if face.key {
                pill::check(animated_from("draw", 0., 1., draw, window, cx))
            } else {
                lucide::COPY.size_4()
            };
            div().cover().child(
                effect(icon)
                    .transform(Transform::new().scale(scale))
                    .opacity(opacity)
                    .blur(blur.max(0.)),
            )
        }));
    }
    slot
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Entity, Render, TestAppContext, VisualTestContext};

    #[derive(Default)]
    struct Stage {
        /// What each press gives, the last one first, and after how many milliseconds.
        work: Work,
        copied: Vec<SharedString>,
        gone: bool,
    }

    impl Render for Stage {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let (this, copied) = (cx.entity(), cx.entity());
            let button = CopyButton::lazy("copy", move |_, cx| {
                let (takes, text) = this.update(cx, |this, _| this.work.pop().unwrap());
                let work = cx.background_executor().timer(Duration::from_millis(takes));
                cx.background_spawn(async move {
                    work.await;
                    text.map(Into::into).ok_or(std::fmt::Error.into())
                })
            })
            .on_copy(move |text, _, cx| {
                copied.update(cx, |this, _| this.copied.push(text.clone()));
            });
            let button = (!self.gone).then_some(button);
            crate::interaction::browser_focus(div().children(button), window, cx)
        }
    }

    type Work = Vec<(u64, Option<&'static str>)>;

    fn stage(work: Work, cx: &mut TestAppContext) -> (Entity<Stage>, &mut VisualTestContext) {
        cx.update(crate::init);
        cx.write_to_clipboard(ClipboardItem::new_string("before".into()));
        cx.add_window_view(|_, _| Stage {
            work,
            ..Default::default()
        })
    }

    fn click(cx: &mut VisualTestContext) {
        cx.simulate_click(point(px(16.), px(16.)), gpui::Modifiers::default());
    }

    /// What is on the clipboard a second later, and what was reported.
    fn result(stage: &Entity<Stage>, cx: &mut VisualTestContext) -> (String, Vec<SharedString>) {
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
        let text = cx.read_from_clipboard().and_then(|item| item.text());
        let copied = stage.read_with(cx, |stage, _| stage.copied.clone());
        (text.unwrap_or_default(), copied)
    }

    #[gpui::test]
    fn copies_what_the_task_gives(cx: &mut TestAppContext) {
        let (stage, cx) = stage(vec![(0, Some("secret"))], cx);
        click(cx);
        assert_eq!(result(&stage, cx), ("secret".into(), vec!["secret".into()]));
    }

    #[gpui::test]
    fn a_task_that_fails_copies_nothing(cx: &mut TestAppContext) {
        let (stage, cx) = stage(vec![(0, None)], cx);
        click(cx);
        assert_eq!(result(&stage, cx), ("before".into(), vec![]));
    }

    #[gpui::test]
    fn only_the_last_press_copies(cx: &mut TestAppContext) {
        let (stage, cx) = stage(vec![(100, Some("new")), (500, Some("old"))], cx);
        click(cx);
        click(cx);
        assert_eq!(result(&stage, cx), ("new".into(), vec!["new".into()]));
    }

    #[gpui::test]
    fn copies_even_if_the_press_closes_the_menu_it_is_in(cx: &mut TestAppContext) {
        let (stage, cx) = stage(vec![(100, Some("secret"))], cx);
        click(cx);
        stage.update(cx, |stage, cx| {
            stage.gone = true;
            cx.notify();
        });
        cx.run_until_parked();
        cx.update(|window, cx| window.simulate_next_frame(cx));
        assert_eq!(result(&stage, cx), ("secret".into(), vec!["secret".into()]));
    }

    #[gpui::test]
    fn settles_back_after_the_last_copy(cx: &mut TestAppContext) {
        let state = cx.new(|_| State::default());
        let copied = |ms, cx: &mut TestAppContext| {
            cx.executor().advance_clock(Duration::from_millis(ms));
            cx.run_until_parked();
            state.read_with(cx, |state, _| state.copied)
        };
        for _ in 0..2 {
            state.update(cx, |state, cx| {
                state.show_copied(Duration::from_millis(100), cx)
            });
            assert!(copied(90, cx));
        }
        assert!(!copied(20, cx));
    }
}
