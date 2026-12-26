use beui::{
    agent_activity::{AgentActivity, AgentActivityKind, AgentActivityStatus, AgentActivityText},
    prelude::*,
};
use gpui::{Context, Entity, Task};
use std::time::Duration;

const REASONING: [&str; 8] = [
    "Reading the request and separating the content model from its presentation.",
    "The activity shell can stay consistent while each event supplies its own compact renderer.",
    "Text remains freeform so partial tokens can update without recreating the surrounding timeline.",
    "As each sentence wraps, the measured stream moves upward through a single transform instead of repeatedly jumping the native scroll position.",
    "Older context stays available above the fold while the newest tokens remain crisp at the bottom edge.",
    "Once the run finishes, the viewport switches from automatic following to ordinary user-controlled scrolling.",
    "Opening the completed disclosure returns to the beginning so the reasoning can be read in order.",
    "The capped viewport follows the latest sentence and preserves the full log after completion.",
];

const CHARACTERS_PER_SECOND: f32 = 90.;

/// A run that goes from step to step at given times.
#[derive(Default)]
pub(super) struct Demo {
    pub(super) run: usize,
    pub(super) step: usize,
    /// In milliseconds since the start.
    times: Vec<u64>,
    timer: Option<Task<()>>,
}

impl Demo {
    fn start(&mut self, cx: &mut Context<Self>) {
        self.run += 1;
        self.step = 0;
        let mut now = 0;
        let waits = self.times.iter().map(|time| {
            let wait = time - now;
            now = *time;
            Duration::from_millis(wait)
        });
        let waits: Vec<_> = waits.collect();
        self.timer = Some(cx.spawn(async move |demo, cx| {
            for wait in waits {
                cx.background_executor().timer(wait).await;
                demo.update(cx, |demo, cx| {
                    demo.step += 1;
                    cx.notify();
                })
                .ok();
            }
        }));
        cx.notify();
    }
}

/// The demo, how many steps it has taken, and what all previews have in common. With reduced
/// motion they are complete and open at once.
pub(super) fn demo(
    times: &[u64],
    window: &mut Window,
    cx: &mut App,
) -> (Entity<Demo>, usize, AgentActivity) {
    let demo = window.use_keyed_state("demo", cx, |_, cx| {
        let mut demo = Demo {
            times: times.to_vec(),
            ..Demo::default()
        };
        demo.start(cx);
        demo
    });
    let reduce = motion::reduced_motion(cx);
    let Demo { run, step, .. } = *demo.read(cx);
    let step = if reduce { times.len() } else { step };
    let activity = AgentActivity::new(("activity", run))
        .default_open(reduce)
        .collapse_on_complete(!reduce)
        .max_height(220.)
        .status(status(step == times.len()));
    (demo, step, activity)
}

fn status(complete: bool) -> AgentActivityStatus {
    if complete {
        AgentActivityStatus::Complete
    } else {
        AgentActivityStatus::Working
    }
}

pub(super) fn stage(
    activity: AgentActivity,
    demo: Entity<Demo>,
    width: f32,
    height: f32,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    div()
        .relative()
        .h(px(height))
        .w_full()
        .max_w(px(width))
        .child(activity)
        .child(replay_button(window, cx, move |cx| {
            demo.update(cx, Demo::start)
        }))
        .into_any_element()
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let length = REASONING.iter().map(|line| line.len() + 1).sum::<usize>() - 1;
    let seconds = length as f32 / CHARACTERS_PER_SECOND;
    // The last frame of the stream, and half a second.
    let end = (f64::from(seconds) * 1000. / 16.).ceil() as u64 * 16 + 500;
    let (demo, step, activity) = demo(&[end], window, cx);
    let run = demo.read(cx).run;
    let elapsed = motion::elapsed("stream", run, Some(seconds + 0.05), window, cx);
    let mut cursor = if step > 0 {
        length
    } else {
        (elapsed * CHARACTERS_PER_SECOND + 1e-3) as usize
    };
    let mut texts = Vec::new();
    for (nth, line) in REASONING.into_iter().enumerate() {
        let shown = &line[..cursor.min(line.len())];
        if !shown.is_empty() {
            let id = format!("reasoning-{nth}");
            texts.push(AgentActivityText::new(id, shown));
        }
        cursor = cursor.saturating_sub(line.len() + 1);
    }
    let activity = activity
        .items(texts)
        .content_type(AgentActivityKind::Text)
        .duration(Duration::from_secs_f32(seconds))
        .max_height(180.);
    stage(activity, demo, 512., 330., window, cx)
}

fn replay_button(
    window: &mut Window,
    cx: &mut App,
    replay: impl Fn(&mut App) + 'static,
) -> impl IntoElement {
    let theme = *cx.theme();
    let pointer = pointer("replay-pointer", window, cx);
    let (background, color) = if pointer.hovered {
        (theme.muted, theme.foreground)
    } else {
        (gpui::transparent_black(), theme.muted_foreground)
    };
    let background = animated("replay-background", background, Transition::CSS, window, cx);
    let color = animated("replay-color", color, Transition::CSS, window, cx);
    let focus = window
        .use_keyed_state("replay-focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone();
    let ringed = beui::interaction::focus_visible("replay-ring", &focus, window, cx);
    pointer
        .track(div().id("replay"))
        .track_focus(&focus)
        .role(gpui::Role::Button)
        .aria_label("Replay")
        .when(ringed, |this| {
            this.child(box_shadow(px(99.), [ring(2., theme.ring)]))
        })
        .absolute()
        .bottom_0()
        .left_0()
        .flex()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .px_2p5()
        .py_1()
        .type_xs()
        .medium()
        .bg(background)
        .text_color(color)
        .cursor_pointer()
        .on_click(move |_, _, cx| replay(cx))
        .child(lucide::ROTATE_CCW.size_3())
        .child(text("Replay").nowrap())
}
