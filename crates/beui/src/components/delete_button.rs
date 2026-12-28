//! Delete button.

pub use crate::shared::pill::ButtonHandle;

use crate::work::{Work, work};
use crate::{
    Transform,
    in_sight::in_sight,
    interaction::{Pointer, focus_visible},
    motion::{Present, SPRING_SWAP},
    prelude::*,
    shared::pill::Action,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{
    CursorStyle, Div, Entity, FocusHandle, MouseButton, Role, Stateful, Task, accesskit::Live,
};
use std::{fmt::Debug, rc::Rc, time::Duration};

type OnDelete = Rc<dyn Fn(&mut Window, &mut App) -> Work>;

/// A delete that asks first. Its bin opens into a cross and a tick. The tick turns into a spinner
/// while the delete runs, then a drawn check with "Deleted", before the bin comes back. The cross,
/// Escape or moving the focus away cancels.
///
/// ```
/// # use beui::{delete_button::DeleteButton, prelude::*};
/// use gpui::Task;
///
/// DeleteButton::new("delete").on_delete(|_, cx| {
///     cx.background_spawn(async { std::fs::remove_file("draft.txt") })
/// });
/// ```
#[derive(IntoElement)]
pub struct DeleteButton {
    id: ElementId,
    on_delete: Option<OnDelete>,
    disabled: bool,
    labels: DeleteButtonLabels,
    sound: bool,
    handle: Option<ButtonHandle>,
    style: StyleRefinement,
}

/// The words of a [`DeleteButton`]. All but `deleted` are only for assistive technology.
#[derive(Clone, Debug, PartialEq)]
pub struct DeleteButtonLabels {
    /// Name of the bin for screen readers, "Delete" by default.
    pub delete: SharedString,
    /// Name of the tick, which deletes, for screen readers, "Confirm delete" by default.
    pub confirm: SharedString,
    /// Name of the cross, which goes back to the bin, for screen readers, "Cancel" by default.
    pub cancel: SharedString,
    /// Read out by screen readers while the task of [`on_delete`](DeleteButton::on_delete) runs,
    /// "Deleting" by default.
    pub deleting: SharedString,
    /// Shown and read out for a moment once it is deleted, "Deleted" by default.
    pub deleted: SharedString,
}

impl Default for DeleteButtonLabels {
    fn default() -> Self {
        Self {
            delete: "Delete".into(),
            confirm: "Confirm delete".into(),
            cancel: "Cancel".into(),
            deleting: "Deleting".into(),
            deleted: "Deleted".into(),
        }
    }
}

impl DeleteButton {
    /// Shows a bin that does nothing but play its steps until [`on_delete`](Self::on_delete) is
    /// set. The step it is at is kept under `id`, so it must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            on_delete: None,
            disabled: false,
            labels: DeleteButtonLabels::default(),
            sound: false,
            handle: None,
            style: StyleRefinement::default(),
        }
    }

    /// Runs when the delete is confirmed. The spinner stays until the task is done, and if it
    /// fails the bin comes back; telling the user why is up to you. The task goes on if the button
    /// disappears. Return `Task::ready(Ok::<_, ()>(()))` when there is nothing to wait for.
    pub fn on_delete<E: Debug + 'static>(
        mut self,
        handler: impl Fn(&mut Window, &mut App) -> Task<Result<(), E>> + 'static,
    ) -> Self {
        self.on_delete = Some(Rc::new(move |window, cx| work(handler(window, cx))));
        self
    }

    /// Dims it and stops the bin, the cross and the tick from being pressed, also by its
    /// [`handle`](Self::handle). A delete that is already running goes on.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Replaces its texts, for translation. Only [`deleted`](DeleteButtonLabels::deleted) is ever
    /// visible.
    pub fn labels(mut self, labels: DeleteButtonLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Plays a tap when it asks, a close when that is cancelled and a crumple once deleted.
    pub fn sound(mut self, sound: bool) -> Self {
        self.sound = sound;
        self
    }

    /// Lets code press the bin, or the tick while it asks.
    pub fn handle(mut self, handle: &ButtonHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
}

impl Styled for DeleteButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Without a task to wait for, the spinner still shows long enough to read.
const DELETING: Duration = Duration::from_millis(900);
/// How long "Deleted" stays before the bin comes back.
const DELETED: Duration = Duration::from_millis(1500);
const EXIT: Transition = Transition::tween(0.12, Ease::OUT);
const FADE_IN: Transition = Transition::tween(0.12, Ease::OUT);
const DRAW: Transition = Transition::tween(0.3, Ease::OUT).delay(0.08);
const SPIN_SECONDS: f64 = 0.8;
/// The cross and the tick open out from the centre, where the bin was.
const SPREAD: f32 = 10.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    Confirm,
    Deleting,
    Deleted,
}

struct State {
    phase: Phase,
    /// Whether it has ever taken a step.
    used: bool,
    /// Whether the focus was in the pill in the last frame.
    focused: bool,
    /// Whether the window was the active one in the last frame.
    active: bool,
    /// Where each phase's face last was in the pill, in whole pixels. One that leaves stays there.
    left: [f32; 4],
    pill: FocusHandle,
    bin: FocusHandle,
    cancel: FocusHandle,
    confirm: FocusHandle,
}

impl State {
    fn has_focus(&self, window: &Window) -> bool {
        [&self.pill, &self.bin, &self.cancel, &self.confirm]
            .iter()
            .any(|handle| handle.is_focused(window))
    }
}

/// Goes from one step to another, taking the focus along if it is in the pill already: to the
/// cross, which is the safe choice, or to the bin. Returns whether it was at that step, as another
/// press can come before the next frame.
fn go(state: &Entity<State>, from: Phase, to: Phase, window: &mut Window, cx: &mut App) -> bool {
    if state.read(cx).phase != from {
        return false;
    }
    let focus = state.update(cx, |state, cx| {
        state.phase = to;
        cx.notify();
        state.has_focus(window).then(|| match to {
            Phase::Confirm => state.cancel.clone(),
            Phase::Deleting => state.pill.clone(),
            _ => state.bin.clone(),
        })
    });
    if let Some(focus) = focus {
        window.focus(&focus, cx);
    }
    true
}

fn delete(
    state: &Entity<State>,
    on_delete: Option<&OnDelete>,
    sound: bool,
    window: &mut Window,
    cx: &mut App,
) {
    if !go(state, Phase::Confirm, Phase::Deleting, window, cx) {
        return;
    }
    let least = cx.background_executor().timer(DELETING);
    let work = on_delete.map(|on_delete| on_delete(window, cx));
    let state = state.downgrade();
    window
        .spawn(cx, async move |cx| {
            if let Some(work) = work
                && work.await.is_err()
            {
                return cx.update(|window, cx| {
                    if let Some(state) = state.upgrade() {
                        go(&state, Phase::Deleting, Phase::Idle, window, cx);
                    }
                });
            }
            least.await;
            cx.update(|_, cx| {
                if sound {
                    crate::sounds::DELETE.play(cx);
                }
                set(&state, Phase::Deleted, cx);
            })?;
            cx.background_executor().timer(DELETED).await;
            cx.update(|_, cx| set(&state, Phase::Idle, cx))
        })
        .detach();
}

fn set(state: &gpui::WeakEntity<State>, phase: Phase, cx: &mut App) {
    // The button may be gone by now.
    state
        .update(cx, |state, cx| {
            state.phase = phase;
            cx.notify();
        })
        .ok();
}

impl RenderOnce for DeleteButton {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let state = window.use_keyed_state("state", cx, |_, cx| State {
                phase: Phase::Idle,
                used: false,
                focused: false,
                active: false,
                left: [0.; 4],
                pill: cx.focus_handle(),
                bin: cx.focus_handle(),
                cancel: cx.focus_handle(),
                confirm: cx.focus_handle(),
            });
            let this = state.clone();
            let (phase, used, pill_focus) = state.update(cx, |state, cx| {
                let focused = state.has_focus(window);
                if state.phase == Phase::Confirm && state.focused && !focused {
                    state.phase = Phase::Idle;
                }
                let active = window.is_window_active();
                if state.phase == Phase::Confirm && focused && state.active && !active {
                    // As a browser takes the focus from a page whose window loses it.
                    let this = this.clone();
                    window.defer(cx, move |window, cx| {
                        go(&this, Phase::Confirm, Phase::Idle, window, cx);
                    });
                }
                state.focused = focused;
                state.active = active;
                state.used |= state.phase != Phase::Idle;
                (state.phase, state.used, state.pill.clone())
            });

            let content_width = self.content_width(phase, window);
            let face_width = content_width.round();
            let spring = if reduce {
                Transition::NONE
            } else {
                SPRING_SWAP
            };
            // Until its first step beUI's pill fits around the face with its border. Only from then
            // on does it spring, to widths that leave the border out.
            let natural = content_width + 2.;
            let width = if used {
                animated_from("width", natural, face_width, spring, window, cx)
            } else {
                natural
            };
            let left = state.update(cx, |state, _| {
                state.left[phase as usize] = ((width - 2. - content_width) / 2.).round();
                state.left
            });

            let sound = self.sound;
            let arm: Action = {
                let state = state.clone();
                Rc::new(move |window, cx| {
                    if go(&state, Phase::Idle, Phase::Confirm, window, cx) && sound {
                        crate::sounds::TAP.play(cx);
                    }
                })
            };
            let cancel: Action = {
                let state = state.clone();
                Rc::new(move |window, cx| {
                    if go(&state, Phase::Confirm, Phase::Idle, window, cx) && sound {
                        crate::sounds::CLOSE.play(cx);
                    }
                })
            };
            let confirm: Action = {
                let (state, on_delete) = (state.clone(), self.on_delete.clone());
                Rc::new(move |window, cx| {
                    delete(&state, on_delete.as_ref(), sound, window, cx);
                })
            };
            if let Some(handle) = &self.handle {
                handle.set(match phase {
                    _ if self.disabled => None,
                    Phase::Idle => Some(arm.clone()),
                    Phase::Confirm => Some(confirm.clone()),
                    _ => None,
                });
            }

            let present =
                motion::presence_list("faces", &[phase], Transition::NONE, EXIT, window, cx);
            let settled = present.len() == 1 && (width == face_width || !used);
            let asked = present
                .iter()
                .any(|item| item.key == Phase::Confirm && !item.presence.open);
            let mut ringed = false;
            let faces: Vec<_> = present
                .into_iter()
                .map(|item| {
                    let at = item.key as usize;
                    window.with_id(at, |window| {
                        let open = item.presence.open;
                        let covered = !open || (asked && item.key == Phase::Idle);
                        let face = Face {
                            item,
                            covered,
                            reduce,
                        };
                        let content = match face.item.key {
                            Phase::Idle => {
                                let focus = state.read(cx).bin.clone();
                                ringed |= focus_visible("ringed", &focus, window, cx);
                                let press = (open && !self.disabled).then(|| arm.clone());
                                self.bin(&face, focus, ringed, press, window, cx)
                            }
                            Phase::Confirm => {
                                let press = (open && !self.disabled)
                                    .then(|| (cancel.clone(), confirm.clone()));
                                self.question(&face, &state, press, window, cx)
                            }
                            Phase::Deleting => self.spinner(&face, window, cx),
                            Phase::Deleted => self.done(&face, window, cx),
                        };
                        let slot = div().flex_none().child(content);
                        if open {
                            slot
                        } else {
                            let top = if at == Phase::Confirm as usize {
                                3.
                            } else {
                                -1.
                            };
                            slot.absolute().left(px(left[at])).top(px(top))
                        }
                    })
                })
                .collect();

            let content = div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .children(faces);
            let content = effect(content);
            let content = if settled && !ringed {
                content
            } else {
                content.rounded(px(17.)).clip()
            };
            let mut pill = div()
                .id(id)
                .relative()
                .flex_none()
                .h_9()
                .w(px(width))
                .rounded_full()
                .border_1()
                .border_color(theme.border)
                .bg(theme.background)
                .type_sm()
                .medium()
                .track_focus(&pill_focus.tab_stop(false))
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "escape" && phase == Phase::Confirm {
                        cx.stop_propagation();
                        cancel(window, cx);
                    }
                })
                .child(div().cover().child(content));
            pill.style().refine(&self.style);
            effect(pill).opacity(if self.disabled { 0.5 } else { 1. })
        })
    }
}

/// One step's content as it comes and goes.
struct Face {
    item: Present<Phase>,
    /// Under another step, so that the pointer doesn't reach it. What comes covers what leaves, but
    /// the cross and the tick cover the bin until they are gone.
    covered: bool,
    reduce: bool,
}

impl Face {
    fn hovered(&self, pointer: &Pointer) -> bool {
        pointer.hovered && !self.covered
    }

    fn spring(&self) -> Transition {
        if self.item.presence.open {
            SPRING_SWAP
        } else {
            EXIT
        }
    }

    fn opacity(&self, window: &mut Window, cx: &mut App) -> f32 {
        let open = self.item.presence.open;
        let fade = if open { FADE_IN } else { EXIT };
        self.toward("opacity", 0., 1., fade, window, cx)
    }

    /// A value that is `away` before the content comes and after it goes.
    fn toward(
        &self,
        id: &'static str,
        away: f32,
        home: f32,
        transition: Transition,
        window: &mut Window,
        cx: &mut App,
    ) -> f32 {
        let start = if self.item.initial { home } else { away };
        let target = if self.item.presence.open { home } else { away };
        animated_from(id, start, target, transition, window, cx)
    }

    /// Fades, grows and sharpens it.
    fn show(
        &self,
        content: impl IntoElement,
        pressed: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let (small, blur) = if self.reduce { (1., 0.) } else { (0.8, 3.) };
        let resting = if pressed && !self.reduce { 0.9 } else { 1. };
        let spring = self.spring();
        let scale = self.toward("scale", small, resting, spring, window, cx);
        let blur = self.toward("blur", blur, 0., spring, window, cx);
        effect(content)
            .opacity(self.opacity(window, cx))
            .transform(Transform::new().scale(scale))
            .blur(blur.max(0.))
            .into_any_element()
    }
}

impl DeleteButton {
    fn content_width(&self, phase: Phase, window: &mut Window) -> f32 {
        match phase {
            Phase::Idle | Phase::Deleting => 36.,
            Phase::Confirm => 68.,
            Phase::Deleted => {
                let mut style = window.text_style();
                style.refine(&self.style.text);
                style.font_size = px(14.).into();
                style.font_weight = gpui::FontWeight::MEDIUM;
                let shaped = text(self.labels.deleted.clone())
                    .nowrap()
                    .shape(&style, window);
                let text = shaped.clusters.last().map_or(0., |last| last.right);
                12. + 16. + 6. + text + 14.
            }
        }
    }

    fn bin(
        &mut self,
        face: &Face,
        focus: FocusHandle,
        ringed: bool,
        press: Option<Action>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let pointer = pointer("pointer", window, cx);
        let color = if face.hovered(&pointer) && !self.disabled {
            theme.destructive
        } else {
            theme.muted_foreground
        };
        let color = animated("color", color, Transition::CSS, window, cx);
        let button = div()
            .id("bin")
            .relative()
            .size_9()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .role(Role::Button)
            .aria_label(self.labels.delete.clone())
            .aria_disabled(self.disabled)
            .when(ringed, |this| {
                let ring = ring(2., alpha(theme.ring, 0.5)).inset();
                this.child(box_shadow(px(18.), [ring]))
            })
            .child(lucide::TRASH_2.size_4().text_color(color));
        let button = pointer.track(button);
        let button = match press {
            Some(press) => button
                .track_focus(&focus.tab_stop(true))
                .cursor(CursorStyle::PointingHand)
                .on_click(move |_, window, cx| press(window, cx)),
            None => button,
        };
        face.show(button, pointer.pressed, window, cx)
    }

    /// The cross and the tick.
    fn question(
        &mut self,
        face: &Face,
        state: &Entity<State>,
        press: Option<(Action, Action)>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let (cancel, confirm) = press.unzip();
        let handles = state.read(cx);
        let (cancel_focus, confirm_focus) = (handles.cancel.clone(), handles.confirm.clone());
        let cross = Side {
            label: self.labels.cancel.clone(),
            icon: lucide::X.size_4(),
            offset: SPREAD,
            background: [gpui::transparent_black(), theme.muted],
            color: [theme.muted_foreground, theme.foreground],
        };
        let tick = Side {
            label: self.labels.confirm.clone(),
            icon: lucide::CHECK.size_4().stroke_width(2.5),
            offset: -SPREAD,
            background: [theme.destructive, alpha(theme.destructive, 0.9)],
            color: [gpui::white(); 2],
        };
        let cross = cross.render("cancel", face, cancel_focus, cancel, window, cx);
        let tick = tick.render("confirm", face, confirm_focus, confirm, window, cx);
        div()
            .w(px(68.))
            .flex()
            .items_center()
            .gap_1()
            .px_1()
            .child(cross)
            .child(tick)
            .into_any_element()
    }

    fn spinner(&self, face: &Face, window: &mut Window, cx: &mut App) -> AnyElement {
        let color = cx.theme().destructive;
        let turn = if face.reduce {
            0.
        } else {
            let turns = motion::elapsed_exact("spin", (), Some(0.), window, cx) / SPIN_SECONDS;
            360. * turns.fract() as f32
        };
        let spinner = drawing(move |bounds, window, _| {
            let at = Placement::fit(bounds, 24., 24.).rotated(turn);
            let stroke = Stroke::round(2.5);
            SvgPath::parse("M20 12a8 8 0 0 1-16 0a8 8 0 0 1 16 0Z").stroke(
                stroke,
                at,
                alpha(color, 0.25),
                window,
            );
            SvgPath::parse("M12 4a8 8 0 0 1 8 8").stroke(stroke, at, color, window);
        });
        let spinner = status("deleting", &self.labels.deleting)
            .size_9()
            .flex()
            .items_center()
            .justify_center()
            .child(in_sight(!face.reduce, spinner.size_4()));
        face.show(spinner, false, window, cx)
    }

    fn done(&self, face: &Face, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let (start, draw) = if face.reduce {
            (1., Transition::NONE)
        } else {
            (0., DRAW)
        };
        let drawn = animated_from("drawn", start, 1., draw, window, cx);
        let check = drawing(move |bounds, window, _| {
            SvgPath::parse("M4.5 12.5l5 5L19.5 7").stroke(
                // Round ends show as a dot before the line starts.
                Stroke::round(2.5).trim(0., drawn.max(0.001)),
                Placement::fit(bounds, 24., 24.),
                theme.foreground,
                window,
            );
        });
        let done = status("deleted", &self.labels.deleted)
            .h_9()
            .flex()
            .items_center()
            .gap_1p5()
            .pr_3p5()
            .pl_3()
            .text_color(theme.muted_foreground)
            .child(check.flex_none().size_4())
            .child(text(self.labels.deleted.clone()).nowrap());
        face.show(done, false, window, cx)
    }
}

/// What assistive technology reads out as soon as it shows.
fn status(id: &'static str, words: &SharedString) -> Stateful<Div> {
    div().id(id).announce(words.clone(), Live::Polite)
}

/// The cross or the tick. Colors are at rest and under the pointer.
struct Side {
    label: SharedString,
    icon: crate::icon::IconElement,
    offset: f32,
    background: [Hsla; 2],
    color: [Hsla; 2],
}

impl Side {
    fn render(
        self,
        id: &'static str,
        face: &Face,
        focus: FocusHandle,
        press: Option<Action>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        window.with_id(id, |window| {
            let ringed = focus_visible("ringed", &focus, window, cx);
            let pointer = pointer("pointer", window, cx);
            let hovered = usize::from(face.hovered(&pointer) && press.is_some());
            let background = self.background[hovered];
            let background = animated("background", background, Transition::CSS, window, cx);
            let color = animated("color", self.color[hovered], Transition::CSS, window, cx);
            let (offset, small) = if face.reduce {
                (0., 1.)
            } else {
                (self.offset, 0.6)
            };
            let spring = face.spring();
            let x = face.toward("x", offset, 0., spring, window, cx);
            let scale = face.toward("scale", small, 1., spring, window, cx);
            let opacity = face.opacity(window, cx);
            let button = div()
                .id(id)
                .relative()
                .flex_none()
                .size_7()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(background)
                .role(Role::Button)
                .aria_label(self.label)
                .when(ringed, |this| {
                    this.child(box_shadow(px(14.), [ring(2., alpha(theme.ring, 0.5))]))
                })
                .child(self.icon.text_color(color));
            let button = pointer
                .track(button)
                // A press leaves the focus where it is, or losing it would cancel before the click.
                .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default());
            let button = match press {
                Some(press) => button
                    .cursor(CursorStyle::PointingHand)
                    .on_click(move |_, window, cx| press(window, cx)),
                None => button,
            };
            // Escape still cancels when it is disabled while it asks.
            let button = button.when(face.item.presence.open, |this| {
                this.track_focus(&focus.tab_stop(true))
            });
            effect(button)
                .opacity(opacity)
                .transform(Transform::new().translate(x, 0.).scale(scale))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render, TestAppContext, VisualTestContext};
    use std::cell::Cell;

    #[derive(Default)]
    struct Stage {
        handle: ButtonHandle,
        focus: Option<FocusHandle>,
        fails: bool,
        disabled: bool,
        removed: bool,
        /// How many deletes began and ended.
        deletes: Rc<Cell<(usize, usize)>>,
    }

    impl Render for Stage {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (fails, deletes) = (self.fails, self.deletes.clone());
            let button = DeleteButton::new("delete")
                .handle(&self.handle)
                .disabled(self.disabled)
                .on_delete(move |_, cx| {
                    deletes.set((deletes.get().0 + 1, deletes.get().1));
                    let deletes = deletes.clone();
                    cx.spawn(async move |cx| {
                        cx.background_executor().timer(WORK).await;
                        deletes.set((deletes.get().0, deletes.get().1 + 1));
                        match fails {
                            true => Err(std::io::Error::other("no")),
                            false => Ok(()),
                        }
                    })
                });
            div()
                .children(
                    self.focus
                        .as_ref()
                        .map(|focus| div().id("elsewhere").track_focus(focus)),
                )
                .children((!self.removed).then_some(button))
        }
    }

    const WORK: Duration = Duration::from_millis(100);

    /// A stage whose button is asking, and that button's handle.
    fn asking(
        fails: bool,
        cx: &mut TestAppContext,
    ) -> (Entity<Stage>, ButtonHandle, &mut VisualTestContext) {
        cx.update(crate::init);
        let (stage, cx) = cx.add_window_view(|_, cx| Stage {
            fails,
            focus: Some(cx.focus_handle()),
            ..Default::default()
        });
        let handle = stage.read_with(cx, |stage, _| stage.handle.clone());
        press(&handle, cx);
        (stage, handle, cx)
    }

    fn press(handle: &ButtonHandle, cx: &mut VisualTestContext) {
        cx.update(|window, cx| handle.press(window, cx));
        cx.run_until_parked();
    }

    fn wait(milliseconds: u64, cx: &mut VisualTestContext) {
        cx.executor()
            .advance_clock(Duration::from_millis(milliseconds));
        cx.run_until_parked();
    }

    fn deletes(stage: &Entity<Stage>, cx: &mut VisualTestContext) -> (usize, usize) {
        stage.read_with(cx, |stage, _| stage.deletes.get())
    }

    #[gpui::test]
    fn deletes_once_and_comes_back(cx: &mut TestAppContext) {
        let (stage, handle, cx) = asking(false, cx);
        cx.update(|window, cx| {
            handle.press(window, cx);
            handle.press(window, cx);
        });
        wait(950, cx);
        assert!(!handle.is_ready());
        wait(1550, cx);
        assert!(handle.is_ready());
        assert_eq!(deletes(&stage, cx), (1, 1));
    }

    #[gpui::test]
    fn a_failed_delete_comes_back_at_once(cx: &mut TestAppContext) {
        let (stage, handle, cx) = asking(true, cx);
        press(&handle, cx);
        assert!(!handle.is_ready());
        wait(110, cx);
        assert!(handle.is_ready());
        // And it can be tried again.
        press(&handle, cx);
        press(&handle, cx);
        assert_eq!(deletes(&stage, cx).0, 2);
    }

    #[gpui::test]
    fn a_delete_outlives_its_button(cx: &mut TestAppContext) {
        let (stage, handle, cx) = asking(false, cx);
        press(&handle, cx);
        stage.update(cx, |stage, cx| {
            stage.removed = true;
            cx.notify();
        });
        wait(3000, cx);
        assert_eq!(deletes(&stage, cx), (1, 1));
        press(&handle, cx);
        assert_eq!(deletes(&stage, cx), (1, 1));
    }

    #[gpui::test]
    fn a_removed_button_cannot_delete(cx: &mut TestAppContext) {
        let (stage, handle, cx) = asking(false, cx);
        stage.update(cx, |stage, cx| {
            stage.removed = true;
            cx.notify();
        });
        // An element lives until the frame after the one it is missing from.
        wait(20, cx);
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        press(&handle, cx);
        assert_eq!(deletes(&stage, cx), (0, 0));
    }

    #[gpui::test]
    fn disabling_it_while_it_asks_stops_the_delete(cx: &mut TestAppContext) {
        let (stage, handle, cx) = asking(false, cx);
        stage.update(cx, |stage, cx| {
            stage.disabled = true;
            cx.notify();
        });
        cx.run_until_parked();
        press(&handle, cx);
        cx.simulate_click(point(px(52.), px(18.)), gpui::Modifiers::default());
        assert_eq!(deletes(&stage, cx), (0, 0));
    }

    /// Asks by keyboard and lets `leave` take the focus away. Then the bin is back: two presses
    /// are needed for a delete.
    fn cancelled_by(
        leave: impl FnOnce(&Entity<Stage>, &mut VisualTestContext),
        cx: &mut TestAppContext,
    ) {
        let (stage, handle, cx) = asking(false, cx);
        cx.update(|window, cx| {
            window.activate_window();
            window.focus_next(cx);
        });
        cx.run_until_parked();
        leave(&stage, cx);
        cx.run_until_parked();
        press(&handle, cx);
        assert_eq!(deletes(&stage, cx), (0, 0));
        press(&handle, cx);
        assert_eq!(deletes(&stage, cx), (1, 0));
    }

    #[gpui::test]
    fn moving_the_focus_away_cancels(cx: &mut TestAppContext) {
        cancelled_by(
            |stage, cx| {
                let focus = stage.read_with(cx, |stage, _| stage.focus.clone().unwrap());
                cx.update(|window, cx| window.focus_next(cx));
                cx.run_until_parked();
                cx.update(|window, cx| window.focus(&focus, cx));
            },
            cx,
        );
    }

    #[gpui::test]
    fn leaving_the_window_cancels(cx: &mut TestAppContext) {
        cancelled_by(|_, cx| cx.deactivate_window(), cx);
    }

    #[gpui::test]
    fn a_screen_reader_knows_a_disabled_button(cx: &mut TestAppContext) {
        let tree = crate::aria::testing::read(cx, || DeleteButton::new("delete").disabled(true));
        assert_eq!(tree, "Button \"Delete\" disabled\n");
    }
}
