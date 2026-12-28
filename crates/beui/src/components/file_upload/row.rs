//! One attachment.

use super::{
    attachments::{AttachmentKind, AttachmentUploadItem, ITEM, List, UPLOAD},
    files::{fill, format_bytes},
    parts::{Press, RoundButton},
    preview::thumbnail,
    rows::{Rows, Shift, gliding},
    turn::turn,
};
use crate::{
    Transform,
    in_sight::in_sight,
    interaction::{is_web_link, open_web_link},
    palette,
    prelude::*,
    tooltip::Tooltip,
    vector::{Placement, SvgPath, drawing},
};
use gpui::{Entity, Role, accesskit::Live};
use std::time::Duration;

/// What a row is busy with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RowState {
    Idle,
    Uploading,
    Complete,
    Failed,
    Removing,
}

#[derive(Clone)]
pub(super) struct Row {
    pub item: AttachmentUploadItem,
    pub state: RowState,
    pub playing: bool,
    /// `false` while it leaves.
    pub open: bool,
    /// It comes in, rather than being there from the start.
    pub new: bool,
    /// Its place among the files that are being uploaded.
    pub arrival: Option<usize>,
}

/// The seconds its upload takes, and its leaving.
const FILL: Transition = Transition::tween(UPLOAD.as_millis() as f32 / 1000., Ease::OUT);

pub(super) fn row(
    row: Row,
    list: &Entity<List>,
    rows: &Entity<Rows>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let reduce = motion::reduced_motion(cx);
    let Row {
        item,
        state,
        playing,
        open,
        new,
        arrival,
    } = row;
    let failed = item.status == super::AttachmentStatus::Failed;

    let (spring, fade) = match arrival.filter(|_| !reduce) {
        Some(nth) => {
            let delay = nth.min(5) as f32 * 0.055;
            (
                motion::SPRING_LAYOUT.delay(delay),
                Transition::tween(0.16, Ease::OUT).delay(delay),
            )
        }
        None => (ITEM, ITEM),
    };
    let (from_y, from_scale) = match arrival {
        _ if reduce || !new => (0., 1.),
        Some(_) => (-16., 0.985),
        None => (6., 1.),
    };
    let shown = if open { 1. } else { 0. };
    let start = if new { 0. } else { 1. };
    let opacity = animated_from("opacity", start, shown, fade, window, cx);
    let away = if open || reduce { 0. } else { -4. };
    let y = animated_from("y", from_y, away, spring, window, cx);
    let scale = animated_from("scale", from_scale, 1., spring, window, cx);

    let content = match item.kind {
        AttachmentKind::Audio => audio(&item, playing, list, window, cx).into_any_element(),
        _ => words(&item, failed, list, cx).into_any_element(),
    };
    let leading = match item.kind {
        AttachmentKind::Image => thumbnail(&item, list, window, cx),
        kind => div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size_7()
            .text_color(theme.muted_foreground)
            .child(
                match kind {
                    AttachmentKind::Link => lucide::LINK,
                    AttachmentKind::Audio => lucide::MIC,
                    _ => lucide::PAPERCLIP,
                }
                .size_4(),
            )
            .into_any_element(),
    };
    let progress = progress(&item, state, list, window, cx);

    let body = div()
        .id(item.id.clone())
        .role(Role::ListItem)
        .flex()
        .items_center()
        .gap_1()
        .min_h(px(56.))
        .p_1()
        .rounded(px(16.))
        .bg(alpha(theme.muted, 0.7))
        .child(
            div()
                .relative()
                .flex()
                .items_center()
                .self_stretch()
                .flex_1()
                .min_w_0()
                .gap_3()
                .px_2()
                .py_1()
                .rounded(px(12.))
                .bg(theme.background)
                .when(failed, |this| {
                    let tint = alpha(theme.destructive, 0.1);
                    this.child(div().cover().rounded(px(12.)).bg(tint))
                })
                .children(progress)
                .child(leading)
                .child(content),
        )
        .child(action(&item, state, open, list, cx));
    let key = item.id.clone();
    gliding(
        effect(body).opacity(opacity),
        (!reduce).then(|| rows.clone()),
        &key,
        spring,
        Shift::new(y, scale),
    )
}

/// The green that fills the row while its file is uploaded, and fades after.
fn progress(
    item: &AttachmentUploadItem,
    state: RowState,
    list: &Entity<List>,
    window: &mut Window,
    cx: &mut App,
) -> Option<impl IntoElement + use<>> {
    let theme = *cx.theme();
    let reduce = motion::reduced_motion(cx);
    let showing = matches!(state, RowState::Uploading | RowState::Complete);
    let leaving = window.use_keyed_state("leaving", cx, |_, _| false);
    // It appears at once, but one that comes back while it fades takes its time.
    let enter = match *leaving.read(cx) {
        true => FILL,
        false => Transition::NONE,
    };
    let exit = if reduce { Transition::NONE } else { FILL };
    let shown = presence("filled", showing, enter, exit, window, cx);
    leaving.update(cx, |leaving, _| *leaving = !showing && shown.is_some());
    let shown = shown?;
    let filling = match reduce {
        true => Transition::tween(0.1, Ease::OUT),
        false => FILL,
    };
    let filled = animated_from("filling", 0., 1., filling, window, cx);
    let color = match theme.dark {
        true => alpha(palette::EMERALD_500, 0.2),
        false => alpha(palette::EMERALD_400, 0.25),
    };
    let label = fill(&list.read(cx).labels().uploading, &[("name", &item.name)]);
    let bar = div()
        .id("uploading")
        .size_full()
        .role(Role::ProgressIndicator)
        .aria_label(label)
        .bg(color);
    let bar = effect(bar)
        .transform(Transform::new().scale_xy(filled, 1.))
        .origin(0., 0.5)
        .opacity(shown.progress);
    Some(
        div()
            .cover()
            .child(effect(div().size_full().child(bar)).rounded(px(12.)).clip()),
    )
}

/// The name and size of anything but a recording.
fn words(
    item: &AttachmentUploadItem,
    failed: bool,
    list: &Entity<List>,
    cx: &App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let labels = list.read(cx).labels();
    let link = item.kind == AttachmentKind::Link;
    let size = item.size.filter(|size| *size > 0 && !link);
    let size = match size {
        Some(size) => format_bytes(size, 4).into(),
        None if link => labels.web.clone(),
        None => SharedString::default(),
    };
    let href = item.href.clone().filter(|href| link && is_web_link(href));
    let open = href.map(|href| {
        let label = fill(&labels.open, &[("name", &item.name)]);
        RoundButton::new("open", label, lucide::EXTERNAL_LINK.size_4(), 32., cx)
            .link()
            .press(Press::Spring(1.))
            .on_click(move |_, cx| open_web_link(&href, cx))
    });
    let error = failed.then(|| {
        let error = item.error.clone();
        let error = error.unwrap_or_else(|| labels.upload_failed.clone());
        div()
            .type_ratio(11.)
            .text_color(theme.destructive)
            .child(text(error).id("error").truncate())
    });
    div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap_3()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .type_sm()
                        .medium()
                        .text_color(theme.foreground)
                        .child(text(item.name.clone()).id("name").truncate()),
                )
                .children(error),
        )
        .child(
            div()
                .flex_none()
                .type_xs()
                .text_color(theme.muted_foreground)
                .child(text(size).id("size").nowrap()),
        )
        .children(open)
}

/// The heights of the waveform, which is the same for every recording.
const BARS: [f32; 28] = [
    18., 31., 24., 39., 30., 43., 27., 18., 9., 29., 38., 24., 34., 18., 26., 37., 21., 14., 7.,
    11., 22., 35., 18., 26., 41., 29., 17., 33.,
];

/// How tall a bar is while the recording plays, `seconds` in.
fn pulse(index: usize, seconds: f64) -> f32 {
    let seconds = (seconds - index as f64 * 0.018).max(0.);
    let progress = (seconds / 0.55).fract() as f32;
    motion::keyframes(&[0.72, 1., 0.78], &[], Ease::OUT, progress)
}

fn clock(seconds: f32) -> String {
    let seconds = if seconds.is_finite() { seconds } else { 0. };
    let seconds = seconds.round().max(0.) as u64;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn audio(
    item: &AttachmentUploadItem,
    playing: bool,
    list: &Entity<List>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let reduce = motion::reduced_motion(cx);
    let labels = list.read(cx).labels();
    let progress = match item.duration > Duration::ZERO {
        true => item.current_time.div_duration_f32(item.duration).min(1.),
        false => 0.,
    };
    let time = |id: &'static str, seconds: f32| {
        div()
            .flex_none()
            .w_9()
            .type_xs()
            .text_color(theme.muted_foreground)
            .child(text(clock(seconds)).tabular().nowrap().id(id))
    };
    // In beUI they only pulse in rows that came later: `initial={false}` stills what is in the others.
    let pulsing = if playing && !reduce { 1. } else { 0. };
    let pulsing = animated("pulsing", pulsing, ITEM, window, cx);
    let seconds = (pulsing > 0.).then(|| motion::elapsed_exact("pulse", (), Some(0.), window, cx));
    let wave = drawing(move |bounds, window, _| {
        for (index, height) in BARS.into_iter().enumerate() {
            let scale = seconds.map_or(1., |seconds| pulse(index, seconds));
            let scale = 1. + (scale - 1.) * pulsing;
            let done = index as f32 / BARS.len() as f32 <= progress;
            let color = match done {
                true => theme.primary,
                false => alpha(theme.muted_foreground, 0.35),
            };
            // The scale squeezes the round ends too.
            let (end, half) = (1.5 * scale, height * scale / 2.);
            let (left, middle) = (index as f32 * 6., f32::from(bounds.size.height) / 2.);
            let (top, bottom) = (middle - half + end, middle + half - end);
            let bar = SvgPath::builder()
                .move_to(left, top)
                .arc_to(1.5, end, false, true, [left + 3., top])
                .line_to(left + 3., bottom)
                .arc_to(1.5, end, false, true, [left, bottom])
                .close()
                .build();
            bar.fill(Placement::at(bounds.origin, 1.), color, window);
        }
    });

    let turn = turn("playing", playing, ITEM, window, cx);
    let icon = match turn.shown {
        true => lucide::PAUSE,
        false => lucide::PLAY,
    };
    let icon = icon.size_4().filled(theme.primary_foreground);
    let icon = match turn.shown {
        true => icon.into_any_element(),
        false => effect(icon)
            .transform(Transform::new().translate(1., 0.))
            .into_any_element(),
    };
    let scale = match reduce {
        true => 1.,
        false => 0.8 + 0.2 * turn.progress,
    };
    let icon = effect(icon)
        .transform(Transform::new().scale(scale))
        .opacity(turn.progress);
    let label = if playing { &labels.pause } else { &labels.play };
    let (list, toggled) = (list.clone(), item.clone());
    let button = RoundButton::new("play", fill(label, &[("name", &item.name)]), icon, 36., cx)
        .solid(cx)
        .press(Press::Spring(0.94))
        .on_click(move |window, cx| List::toggle_audio(&list, &toggled, window, cx));

    div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap_3()
        .child(time("now", item.current_time.as_secs_f32()))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .h_11()
                .overflow_hidden()
                .child(in_sight(seconds.is_some(), wave.size_full())),
        )
        .child(time("length", item.duration.as_secs_f32()).text_right())
        .child(button)
}

/// The button at the end of the row, or what shows in its place.
fn action(
    item: &AttachmentUploadItem,
    state: RowState,
    open: bool,
    list: &Entity<List>,
    cx: &App,
) -> AnyElement {
    let theme = *cx.theme();
    let labels = list.read(cx).labels();
    let named = |template: &SharedString| fill(template, &[("name", &item.name)]);
    let (on_click, item) = (list.clone(), item.clone());
    // What shows in place of the button keeps the focus for the next one.
    let kept = || Some(list.read(cx).focus(&item.id)?.tab_stop(false));
    let round = |id: &'static str, label: SharedString, color: Hsla| {
        div()
            .id(id)
            .when_some(kept(), |this, focus| this.track_focus(&focus))
            .announce(label, Live::Polite)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size_9()
            .rounded_full()
            .text_color(color)
    };
    let (hint, child) = match state {
        RowState::Uploading => {
            let space = div().flex_none().size_9();
            let space = space.when_some(kept(), |this, focus| this.track_focus(&focus));
            return space.into_any_element();
        }
        RowState::Complete => {
            let color = match theme.dark {
                true => palette::EMERALD_400,
                false => palette::EMERALD_600,
            };
            let label = named(&labels.upload_complete_for);
            let check = round("complete", label, color.into()).child(lucide::CHECK.size_4());
            (
                &labels.upload_complete,
                Pop(check.into_any_element()).into_any_element(),
            )
        }
        RowState::Removing => {
            let label = named(&labels.removing);
            let spinner = round("removing", label, theme.muted_foreground);
            (
                &labels.removing_attachment,
                spinner.child(Spinner).into_any_element(),
            )
        }
        RowState::Failed if !list.read(cx).retryable() => {
            let label = named(&labels.upload_failed_for);
            let alert = round("failed", label, theme.destructive);
            (
                &labels.upload_failed,
                alert
                    .child(lucide::CIRCLE_ALERT.size_4())
                    .into_any_element(),
            )
        }
        // One button, so that it keeps the focus as it turns into the other.
        RowState::Failed => {
            let icon = lucide::ROTATE_CCW.size_4();
            let button = RoundButton::new("action", named(&labels.retry), icon, 36., cx)
                .color(theme.destructive)
                .hover(alpha(theme.destructive, 0.1), theme.destructive)
                .press(Press::Spring(0.92))
                .focus(list.read(cx).focus(&item.id))
                .on_click(move |window, cx| {
                    if open {
                        List::retry(&on_click, &item, window, cx);
                    }
                });
            (&labels.retry_upload, button.into_any_element())
        }
        RowState::Idle => {
            let icon = lucide::X.size_4();
            let button = RoundButton::new("action", named(&labels.remove), icon, 36., cx)
                .press(Press::Spring(0.92))
                .focus(list.read(cx).focus(&item.id))
                .on_click(move |window, cx| {
                    if open {
                        List::remove(&on_click, &item, window, cx);
                    }
                });
            (&labels.remove_attachment, button.into_any_element())
        }
    };
    // The button is gone while it removes, so the pointer comes in anew.
    let id = match state {
        RowState::Removing => "removing-tip",
        _ => "action-tip",
    };
    Tooltip::new(id)
        .label(hint.clone())
        .delay(Duration::from_millis(100))
        .child(child)
        .into_any_element()
}

/// Lets its child pop in.
#[derive(IntoElement)]
struct Pop(AnyElement);

impl RenderOnce for Pop {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shown = animated_from("pop", 0., 1., ITEM, window, cx);
        let scale = match motion::reduced_motion(cx) {
            true => 1.,
            false => 0.75 + 0.25 * shown,
        };
        effect(self.0)
            .transform(Transform::new().scale(scale))
            .opacity(shown)
    }
}

#[derive(IntoElement)]
struct Spinner;

impl RenderOnce for Spinner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let still = motion::reduced_motion(cx);
        let angle = match still {
            true => 0.,
            false => {
                let turns = motion::elapsed_exact("spin", (), Some(0.), window, cx) / 0.7;
                360. * turns.fract() as f32
            }
        };
        in_sight(!still, lucide::LOADER_CIRCLE.size_4().rotate(angle))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_read_as_clocks() {
        for (seconds, shown) in [
            (0., "0:00"),
            (12.4, "0:12"),
            (59.6, "1:00"),
            (-3., "0:00"),
            (f32::NAN, "0:00"),
            (3725., "62:05"),
        ] {
            assert_eq!(clock(seconds), shown);
        }
    }

    #[test]
    fn bars_take_turns() {
        assert_eq!(pulse(0, 0.), 0.72);
        assert_eq!(pulse(9, 0.1), 0.72);
        assert!((pulse(0, 0.275) - 1.).abs() < 1e-3);
        assert!(pulse(4, 5.) >= 0.72);
    }
}
