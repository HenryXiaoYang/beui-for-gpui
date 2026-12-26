//! Copy button.

#[path = "copy_button/pill.rs"]
#[allow(clippy::duplicate_mod)]
mod pill;

use crate::{Transform, motion::SPRING_SWAP, prelude::*};
use gpui::{ClipboardItem, Task};
use pill::{Action, Look, Pill, Shape, pill_button};
use std::{rc::Rc, time::Duration};

type Value = Rc<dyn Fn(&mut Window, &mut App) -> Task<gpui::Result<SharedString>>>;
type OnCopy = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Copies text and confirms it: the pill tints, the icon blurs into a check that draws itself, and
/// with a label Copy morphs into Copied.
///
/// ```
/// # use beui::{copy_button::CopyButton, prelude::*};
/// CopyButton::new("copy").value("cargo add beui").show_label();
/// ```
#[derive(IntoElement)]
pub struct CopyButton {
    pill: Pill,
    value: Option<Value>,
    on_copy: Option<OnCopy>,
    timeout: Duration,
    show_label: bool,
    labels: CopyButtonLabels,
}

/// The words of a [`CopyButton`].
#[derive(Clone, Debug, PartialEq)]
pub struct CopyButtonLabels {
    pub copy: SharedString,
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
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            pill: Pill::new(id),
            value: None,
            on_copy: None,
            timeout: Duration::from_millis(1600),
            show_label: false,
            labels: CopyButtonLabels::default(),
        }
    }

    /// The text to copy.
    pub fn value(self, value: impl Into<SharedString>) -> Self {
        let value = value.into();
        self.value_with(move |_, _| Task::ready(Ok(value.clone())))
    }

    /// Finds the text to copy when the button is pressed. It confirms once the task is done and the
    /// text is on the clipboard, and stays as it is if the task fails. Another press starts over.
    pub fn value_with(
        mut self,
        value: impl Fn(&mut Window, &mut App) -> Task<gpui::Result<SharedString>> + 'static,
    ) -> Self {
        self.value = Some(Rc::new(value));
        self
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
    pub fn show_label(mut self) -> Self {
        self.show_label = true;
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
    /// The copy under way, then the time until it settles back.
    task: Option<Task<()>>,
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

            let (value, on_copy) = (self.value, self.on_copy);
            let (sound, timeout) = (self.pill.sound, self.timeout);
            let press: Action = Rc::new(move |window, cx| {
                let Some(value) = &value else { return };
                let (value, on_copy, copying) = (value(window, cx), on_copy.clone(), state.clone());
                let weak = copying.downgrade();
                let task = window.spawn(cx, async move |cx| {
                    let Ok(value) = value.await else { return };
                    let shown = cx.update(|window, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(value.to_string()));
                        if sound {
                            crate::sounds::COPY.play(cx);
                        }
                        set(&weak, true, cx);
                        if let Some(on_copy) = &on_copy {
                            on_copy(&value, window, cx);
                        }
                    });
                    if shown.is_ok() {
                        cx.background_executor().timer(timeout).await;
                        cx.update(|_, cx| set(&weak, false, cx)).ok();
                    }
                });
                copying.update(cx, |state, _| state.task = Some(task));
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
                    .aria_label(copy)
                    .child(icon)
                    .when(self.show_label, |this| this.child(pill::word(word)))
                    .child(pill::announcement(said))
            })
        })
    }
}

fn set(state: &gpui::WeakEntity<State>, copied: bool, cx: &mut App) {
    // The button may be gone by now.
    state
        .update(cx, |state, cx| {
            state.copied = copied;
            cx.notify();
        })
        .ok();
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
            let spring = pill::from_rest(SPRING_SWAP);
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
    use gpui::{Context, Render, TestAppContext, VisualTestContext};

    struct Stage {
        fails: bool,
        copied: usize,
    }

    impl Render for Stage {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let (this, fails) = (cx.entity(), self.fails);
            let button = CopyButton::new("copy")
                .value_with(move |_, _| {
                    Task::ready(if fails {
                        Err(std::io::Error::other("no").into())
                    } else {
                        Ok("secret".into())
                    })
                })
                .on_copy(move |_, _, cx| this.update(cx, |this, _| this.copied += 1));
            crate::interaction::browser_focus(div().child(button), window, cx)
        }
    }

    fn copy(fails: bool, cx: &mut TestAppContext) -> (Option<String>, usize) {
        cx.update(crate::init);
        cx.write_to_clipboard(ClipboardItem::new_string("before".into()));
        let (stage, cx) = cx.add_window_view(|_, _| Stage { fails, copied: 0 });
        cx.simulate_click(point(px(16.), px(16.)), gpui::Modifiers::default());
        cx.run_until_parked();
        let cx: &mut VisualTestContext = cx;
        let text = cx.read_from_clipboard().and_then(|item| item.text());
        (text, stage.read_with(cx, |stage, _| stage.copied))
    }

    #[gpui::test]
    fn it_only_says_copied_when_the_text_is_on_the_clipboard(cx: &mut TestAppContext) {
        assert_eq!(copy(false, cx), (Some("secret".into()), 1));
        assert_eq!(copy(true, cx), (Some("before".into()), 0));
    }
}
