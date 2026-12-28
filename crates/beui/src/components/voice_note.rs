//! Voice Note.

mod recording;
#[cfg(test)]
mod tests;

use crate::{
    Transform,
    in_sight::in_sight,
    interaction::focus_visible,
    motion::{SPRING_PRESS, elapsed_exact, keyframes},
    palette,
    prelude::*,
    shared::agent::icon_swap,
    tooltip::Tooltip,
    vector::{Placement, SvgPath, drawing},
};
use gpui::{CursorStyle, Entity, FocusHandle, Role, linear_color_stop, linear_gradient};
use recording::{BARS, Note, Sample, clock, scale_at, slide_at};
use std::{rc::Rc, time::Duration};

type Notify = Rc<dyn Fn(&mut Window, &mut App)>;
type OnSend = Rc<dyn Fn(Duration, &mut Window, &mut App)>;

/// Half the control's height: the mic's radius, and the bar's end caps.
const RADIUS: f32 = 20.;
/// Room on each side for the bounce as it opens: the bar rests this far inside a frame that is
/// wider than the control.
const OVERSHOOT: f32 = 16.;
/// One bar of the waveform and the gap after it: how far the strip moves for each sample.
const BAR_STEP: f32 = 5.;
const BAR_WIDTH: f32 = 3.;
const WAVE_HEIGHT: f32 = 24.;

/// The controls fade in as the bar opens, and out as soon as it starts to close.
const CONTENT_IN: Transition = Transition::tween(0.2, Ease::OUT).delay(0.08);
const CONTENT_OUT: Transition = Transition::tween(0.1, Ease::OUT);
/// The mic's icon fades in at the bar's centre as it folds, so the bar lands as the mic itself.
const ICON_IN: Transition = Transition::tween(0.16, Ease::OUT).delay(0.06);

/// A visible bounce both ways.
fn unfold() -> Transition {
    Transition::spring_for(0.55, 0.34)
}

/// Squeezes past the mic's circle and pops back. More bounce would pinch it to a sliver.
fn fold() -> Transition {
    Transition::spring_for(0.5, 0.25)
}

/// A mic button that opens into a recording bar with a timer, a live waveform, and buttons to
/// discard and send. The bar springs out of the mic to both sides and folds back into it.
///
/// It never opens the microphone: start and stop your recorder in the handlers, and pass the input
/// level in on every render. It asks for one each frame while it records. It takes the width of
/// its parent.
///
/// ```
/// # use beui::{prelude::*, voice_note::VoiceNote};
/// # let level = 0.4;
/// VoiceNote::new("note")
///     .level(level)
///     .on_record_start(|_, _| println!("start the recorder"))
///     .on_send(|length, _, _| println!("send {} ms", length.as_millis()));
/// ```
#[derive(IntoElement)]
pub struct VoiceNote {
    id: ElementId,
    level: Option<f32>,
    on_record_start: Option<Notify>,
    on_discard: Option<Notify>,
    on_send: Option<OnSend>,
    max_duration: Option<Duration>,
    disabled: bool,
    labels: VoiceNoteLabels,
    style: StyleRefinement,
}

/// The names of the buttons of a [`VoiceNote`], which their tooltips show too.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoiceNoteLabels {
    /// Tooltip and name of the mic, "Record voice note" by default.
    pub record: SharedString,
    /// Tooltip and name of the button that sends the recording, "Send voice note" by default.
    pub send: SharedString,
    /// Tooltip and name of the button that throws it away, "Discard recording" by default.
    pub discard: SharedString,
    /// Read out as recording starts, "Recording" by default.
    pub recording: SharedString,
    /// Read out once the note is sent, "Voice note sent" by default.
    pub sent: SharedString,
}

impl Default for VoiceNoteLabels {
    fn default() -> Self {
        Self {
            record: "Record voice note".into(),
            send: "Send voice note".into(),
            discard: "Discard recording".into(),
            recording: "Recording".into(),
            sent: "Voice note sent".into(),
        }
    }
}

impl VoiceNote {
    /// A mic that isn't recording. `id` is unique among its siblings, as the recording is kept
    /// under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            level: None,
            on_record_start: None,
            on_discard: None,
            on_send: None,
            max_duration: None,
            disabled: false,
            labels: VoiceNoteLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// The input level while recording, from 0 to 1. Without it the waveform idles softly.
    pub fn level(mut self, level: f32) -> Self {
        self.level = Some(level);
        self
    }

    /// Called when recording starts.
    pub fn on_record_start(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_record_start = Some(Rc::new(handler));
        self
    }

    /// Called when the recording is thrown away, with the button or Escape.
    pub fn on_discard(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_discard = Some(Rc::new(handler));
        self
    }

    /// Called with the length of the recording when it is sent.
    pub fn on_send(mut self, handler: impl Fn(Duration, &mut Window, &mut App) + 'static) -> Self {
        self.on_send = Some(Rc::new(handler));
        self
    }

    /// Stops and sends once the recording is this long. There is no limit by default.
    pub fn max_duration(mut self, duration: Duration) -> Self {
        self.max_duration = Some(duration);
        self
    }

    /// Blocks starting a recording. One that is going on continues.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Replaces the names of the buttons and what is read out, which are English by default.
    pub fn labels(mut self, labels: VoiceNoteLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for VoiceNote {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn status_icon(sent: bool) -> impl IntoElement {
    if sent { lucide::CHECK } else { lucide::MIC }.size_4()
}

impl RenderOnce for VoiceNote {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let theme = *cx.theme();
            let reduce = motion::reduced_motion(cx);
            let note = window.use_keyed_state("note", cx, |_, cx| Note::new(cx));
            note.update(cx, |note, _| {
                note.level = self.level;
                note.limit = self.max_duration;
                note.on_send = self.on_send.clone();
            });
            let (recording, sent) = {
                let note = note.read(cx);
                (note.recording, note.sent.is_some())
            };

            // How far the bar is cut in from each side. At `closed` it is exactly the mic's
            // circle, and at `OVERSHOOT` the full bar. One spring drives both sides.
            let bounds = bounds_tracker("bounds", window, cx);
            let width = bounds.get(cx).map_or(0., |bounds| bounds.size.width.into());
            let closed = (width / 2. + OVERSHOOT - RADIUS).max(0.);
            let was_shown = note.read(cx).shown;
            let (inset, spring) = match (recording, was_shown) {
                (true, _) => (OVERSHOOT, unfold()),
                (false, true) => (closed, fold()),
                (false, false) => (closed, Transition::NONE),
            };
            let spring = if reduce { Transition::NONE } else { spring };
            let inset_now = animated("inset", inset, spring, window, cx);
            let shown = recording || was_shown && inset_now != closed;
            if was_shown != shown {
                // Focus follows the control that took the mic's place, and comes back, unless it
                // has gone somewhere else meanwhile.
                let focused = window.focused(cx);
                let focus = note.update(cx, |note, _| {
                    note.shown = shown;
                    if shown {
                        return Some(note.send.clone());
                    }
                    let still_here = focused
                        .is_none_or(|focused| [&note.send, &note.discard].contains(&&focused));
                    still_here.then(|| note.mic.clone())
                });
                if let Some(focus) = focus {
                    window.on_next_frame(move |window, cx| focus.focus(window, cx));
                }
            }

            let mic = self.mic(&note, shown, sent, window, cx);
            let bar = shown.then(|| {
                let turn = note.read(cx).turn;
                window.with_id(("bar", turn), |window| {
                    self.bar(&note, inset_now, width, window, cx)
                })
            });
            let mut root = div()
                .id(id)
                .relative()
                .flex()
                .justify_center()
                .h_10()
                .w_full()
                .text_color(theme.foreground);
            root.style().refine(&self.style);
            let status = match (recording, sent) {
                (true, _) => self.labels.recording,
                (false, true) => self.labels.sent,
                (false, false) => SharedString::default(),
            };
            // Only read out, not shown.
            let spoken = div()
                .absolute()
                .size(px(1.))
                .overflow_hidden()
                .opacity(0.)
                .child(text(status).id("status").live());
            let root = root
                .child(bounds.probe())
                .child(spoken)
                .child(mic)
                .children(bar);
            in_sight(recording, root)
        })
    }
}

impl VoiceNote {
    fn mic(
        &self,
        note: &Entity<Note>,
        shown: bool,
        sent: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let pointer = pointer("mic-pointer", window, cx);
        let usable = !self.disabled && !shown;
        let color = if sent {
            palette::EMERALD_500.into()
        } else if pointer.hovered && usable {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let color = animated("mic-color", color, Transition::CSS, window, cx);
        let focus = note.read(cx).mic.clone();
        let ringed = focus_visible("mic-ring", &focus, window, cx) && !shown;
        let pressed = pointer.pressed && usable && !motion::reduced_motion(cx);
        let key = if sent { "sent" } else { "mic" };
        let icon = icon_swap("icon", key, window, cx, |key, _, _| {
            status_icon(key == "sent")
        });
        let button = pointer
            .track(div().id("mic"))
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size_10()
            .rounded_full()
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .text_color(color)
            .when(ringed, |this| {
                this.child(box_shadow(px(RADIUS), [ring(2., theme.ring)]).border(1.))
            })
            .child(icon)
            .when(!shown, |this| {
                let disabled = self.disabled;
                this.role(Role::Button)
                    .aria_label(self.labels.record.clone())
                    .aria(move |node| {
                        if disabled {
                            node.set_disabled();
                        }
                    })
            })
            .when(usable, |this| {
                let (note, on_record_start) = (note.clone(), self.on_record_start.clone());
                this.track_focus(&focus)
                    .cursor(CursorStyle::PointingHand)
                    .on_click(move |_, window, cx| {
                        Note::start(&note, window, cx);
                        if let Some(on_record_start) = &on_record_start {
                            on_record_start(window, cx);
                        }
                    })
            });
        let opacity = match (shown, self.disabled) {
            (true, _) => 0.,
            (false, true) => 0.5,
            (false, false) => 1.,
        };
        let button = effect(button)
            .opacity(opacity)
            .transform(Transform::new().scale(if pressed { 0.95 } else { 1. }));
        Tooltip::new("mic-tip")
            .label(self.labels.record.clone())
            .disabled(shown)
            .child(button)
    }

    fn bar(
        &self,
        note: &Entity<Note>,
        inset: f32,
        width: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let now = motion::now(cx);
        let (recording, sent) = {
            let note = note.read(cx);
            (note.recording, note.sent.is_some())
        };
        let (content, icon) = match recording {
            true => ((1., CONTENT_IN), (0., CONTENT_OUT)),
            false => ((0., CONTENT_OUT), (1., ICON_IN)),
        };
        let controls_shown = animated_from("content", 0., content.0, content.1, window, cx);
        let icon_shown = animated_from("folded-icon", 0., icon.0, icon.1, window, cx);
        // With reduced motion the bar doesn't morph, so it fades instead.
        let fade = Transition::tween(0.15, Ease::CSS_OUT);
        let opacity = match reduce {
            true => animated_from("fade", 0., 1., fade, window, cx),
            false => 1.,
        };

        let discard = {
            let (note, on_discard) = (note.clone(), self.on_discard.clone());
            Rc::new(move |window: &mut Window, cx: &mut App| {
                if note.update(cx, |note, cx| note.stop(cx)).is_none() {
                    return;
                }
                if let Some(on_discard) = &on_discard {
                    on_discard(window, cx);
                }
            })
        };
        let trash = {
            let discard = discard.clone();
            let focus = note.read(cx).discard.clone();
            control(
                Control {
                    id: "discard",
                    label: self.labels.discard.clone(),
                    icon: lucide::TRASH_2,
                    solid: false,
                    enabled: recording,
                },
                &focus,
                move |window, cx| discard(window, cx),
                window,
                cx,
            )
        };
        let send = {
            let focus = note.read(cx).send.clone();
            let note = note.clone();
            control(
                Control {
                    id: "send",
                    label: self.labels.send.clone(),
                    icon: lucide::ARROW_UP,
                    solid: true,
                    enabled: recording,
                },
                &focus,
                move |window, cx| Note::send(&note, window, cx),
                window,
                cx,
            )
        };

        let pulse = if reduce {
            1.
        } else {
            let breath = (elapsed_exact("pulse", (), Some(0.), window, cx) / 1.2).fract();
            keyframes(&[1., 0.35, 1.], &[], Ease::CSS_IN_OUT, breath as f32)
        };
        let length = note.read(cx).length;
        let timer = div()
            .flex()
            .flex_none()
            .items_center()
            .gap_1p5()
            .mono()
            .type_xs()
            .child(
                div()
                    .size_1p5()
                    .rounded_full()
                    .bg(alpha(palette::ROSE_500, pulse)),
            )
            .child(text(clock(length)).tabular().nowrap().id("clock"));
        let (bars, slide) = {
            let note = note.read(cx);
            let slide = if reduce {
                0.
            } else {
                slide_at(note.ticked, now)
            };
            let scales = note.samples.iter().map(|sample| match reduce {
                true => sample.value.max(Sample::LEAST),
                false => scale_at(sample, now),
            });
            (scales.collect::<Vec<_>>(), slide * BAR_STEP)
        };
        let wave = wave(bars, slide, alpha(theme.foreground, 0.7));

        let full = width + 2. * OVERSHOOT;
        // The controls keep their places while the ends of the bar move over them.
        let content = div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(px(-inset))
            .w(px(full - 2.))
            .flex()
            .items_center()
            .gap_2()
            .px(px(19.))
            .child(trash)
            .child(timer)
            .child(wave)
            .child(send);
        let icon_color = if sent {
            palette::EMERALD_500.into()
        } else {
            theme.muted_foreground
        };
        let middle = div()
            .cover()
            .flex()
            .items_center()
            .justify_center()
            .text_color(icon_color)
            .child(effect(status_icon(sent)).opacity(icon_shown));

        let shown = (full - 2. * inset).max(0.);
        let round = |inside: f32| px((RADIUS - inside).min(shown / 2.).max(0.));
        let surface = div()
            .relative()
            .size_full()
            .bg(theme.background)
            .child(middle)
            .child(effect(content).opacity(controls_shown));
        let bar = div()
            .id("bar")
            .absolute()
            .top_0()
            .bottom_0()
            .left(px(inset - OVERSHOOT))
            .w(px(shown))
            .rounded(round(0.))
            // The border is a ring of the frame around the surface, so it goes along with the ends.
            .bg(theme.border)
            .p(px(1.))
            .child(effect(surface).rounded(round(1.)).clip())
            .when(recording, |this| {
                this.occlude().on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "escape" {
                        cx.stop_propagation();
                        discard(window, cx);
                    }
                })
            });
        effect(bar).opacity(opacity)
    }
}

/// A round button in the bar.
struct Control {
    id: &'static str,
    label: SharedString,
    icon: Icon,
    /// The one that stands out, on the primary color.
    solid: bool,
    enabled: bool,
}

fn control(
    control: Control,
    focus: &FocusHandle,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Tooltip {
    let theme = *cx.theme();
    window.with_id(control.id, |window| {
        let pointer = pointer("pointer", window, cx);
        let hovered = pointer.hovered && control.enabled;
        let (color, fill) = match (control.solid, hovered) {
            (true, true) => (theme.primary_foreground, alpha(theme.primary, 0.9)),
            (true, false) => (theme.primary_foreground, theme.primary),
            (false, true) => (palette::ROSE_500.into(), alpha(theme.foreground, 0.06)),
            (false, false) => (theme.muted_foreground, alpha(theme.foreground, 0.)),
        };
        let color = animated("color", color, Transition::CSS, window, cx);
        let fill = animated("fill", fill, Transition::CSS, window, cx);
        let pressed = pointer.pressed && control.enabled && !motion::reduced_motion(cx);
        let scale = if pressed { 0.95 } else { 1. };
        let scale = animated("scale", scale, SPRING_PRESS, window, cx);
        let ringed = focus_visible("ring", focus, window, cx) && control.enabled;
        let rings = match control.solid {
            true => vec![ring(2., theme.background), ring(4., theme.ring)],
            false => vec![ring(2., theme.ring)],
        };
        let button = pointer
            .track(div().id(control.id))
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size_8()
            .rounded_full()
            .bg(fill)
            .text_color(color)
            .when(ringed, |this| this.child(box_shadow(px(16.), rings)))
            .child(control.icon.size_4())
            .when(control.enabled, |this| {
                this.track_focus(focus)
                    .role(Role::Button)
                    .aria_label(control.label.clone())
                    .cursor(CursorStyle::PointingHand)
                    .on_click(move |_, window, cx| on_click(window, cx))
            });
        Tooltip::new((ElementId::from(control.id), "tip"))
            .label(control.label)
            .disabled(!control.enabled)
            .child(effect(button).transform(Transform::new().scale(scale)))
    })
}

/// The waveform, whose newest sample is at the right. The oldest fade out at the left instead of
/// being cut off.
fn wave(scales: Vec<f32>, slide: f32, color: Hsla) -> impl IntoElement {
    const FADE: f32 = 28.;
    let strip = BARS as f32 * BAR_STEP - (BAR_STEP - BAR_WIDTH);
    let bars = drawing(move |bounds, window, _| {
        let start = f32::from(bounds.size.width) - strip + slide;
        let mut path = SvgPath::builder();
        for (index, scale) in scales.iter().enumerate() {
            let left = start + index as f32 * BAR_STEP;
            // Stretched round ends, as the bars are scaled and not resized.
            let (across, along) = (BAR_WIDTH / 2., BAR_WIDTH / 2. * scale);
            let (right, half) = (left + BAR_WIDTH, WAVE_HEIGHT / 2. * scale - along);
            let middle = WAVE_HEIGHT / 2.;
            path = path
                .move_to(left, middle - half)
                .arc_to(across, along, false, true, [right, middle - half])
                .line_to(right, middle + half)
                .arc_to(across, along, false, true, [left, middle + half])
                .close();
        }
        let mask = gpui::ContentMask { bounds };
        window.with_content_mask(Some(mask), |window| {
            path.build()
                .fill(Placement::at(bounds.origin, 1.), color, window);
        });
    });
    let fade = linear_gradient(
        90.,
        linear_color_stop(gpui::transparent_black(), 0.),
        linear_color_stop(gpui::black(), 1.),
    );
    let mask = div()
        .size_full()
        .flex()
        .child(div().flex_none().w(px(FADE)).h_full().bg(fade))
        .child(div().flex_1().h_full().bg(gpui::black()));
    let wave = effect(bars.size_full()).mask(mask);
    div().flex_1().min_w_0().h(px(WAVE_HEIGHT)).child(wave)
}
