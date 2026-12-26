use beui::{
    font,
    interaction::focus_visible,
    prelude::*,
    sound::Sound,
    sounds::{self, *},
};
use gpui::{Entity, MouseButton, Subscription, Task};

/// Name, shortcut, and the sounds it plays in turn.
type Item = (&'static str, Option<&'static str>, &'static [Sound]);

#[rustfmt::skip]
const ITEMS: [Item; 48] = [
    ("Tap", Some("1"), &[TAP]), ("Press", Some("2"), &[PRESS]), ("Type", Some("3"), &[TYPE]),
    ("Select", Some("4"), &[SELECT]), ("Toggle", Some("5"), &[TOGGLE_ON, TOGGLE_OFF]),
    ("Open", Some("6"), &[OPEN]), ("Close", Some("7"), &[CLOSE]),
    ("Navigate", Some("8"), &[NAVIGATE]), ("Success", Some("9"), &[SUCCESS]),
    ("Error", Some("0"), &[ERROR]), ("Warning", Some("q"), &[WARNING]),
    ("Notify", Some("w"), &[NOTIFY]), ("Copy", Some("e"), &[COPY]),
    ("Delete", Some("r"), &[DELETE]), ("Drop", Some("t"), &[DROP]), ("Tick", Some("y"), &[TICK]),
    ("Shutter", Some("u"), &[SHUTTER]), ("Bell", Some("i"), &[BELL]),
    ("Switch", Some("o"), &[SWITCH]), ("Burst", Some("p"), &[BURST]),
    ("Camera", Some("a"), &[CAMERA]), ("Lock", Some("s"), &[LOCK]),
    ("Unlock", Some("d"), &[UNLOCK]), ("Coin", Some("f"), &[COIN]), ("Chime", Some("g"), &[CHIME]),
    ("Pop", Some("h"), &[POP]), ("Trash", Some("j"), &[TRASH]), ("Heart", Some("k"), &[HEART]),
    ("Buzz", Some("l"), &[BUZZ]), ("Swipe", Some("z"), &[SWIPE]),
    ("Refresh", Some("x"), &[REFRESH]), ("Snap", Some("c"), &[SNAP]),
    ("Bubble", Some("v"), &[BUBBLE]), ("Expand", Some("b"), &[EXPAND]),
    ("Collapse", Some("n"), &[COLLAPSE]), ("Ping", Some("m"), &[PING]), ("Check", None, &[CHECK]),
    ("Send", None, &[SEND]), ("Receive", None, &[RECEIVE]), ("Star", None, &[STAR]),
    ("Lift", None, &[LIFT]), ("Dock", None, &[DOCK]), ("Connect", None, &[CONNECT]),
    ("Disconnect", None, &[DISCONNECT]), ("Dismiss", None, &[DISMISS]),
    ("Reveal", None, &[REVEAL]), ("Timer", None, &[TIMER]), ("Whisper", None, &[WHISPER]),
];

const BARS: usize = 32;

/// How loud a sound is in each of `BARS` slices of its length, next to its loudest.
fn peaks(sound: &Sound) -> [f32; BARS] {
    let samples = sound.render(1., 1., 1);
    let frames = (sound.duration * 48_000.) as usize;
    let mono = |i: usize| {
        samples
            .get(i * 2..i * 2 + 2)
            .map_or(0., |s| (s[0] + s[1]) / 2.)
    };
    let size = frames / BARS;
    let peaks: [f32; BARS] = std::array::from_fn(|bar| {
        (bar * size..(bar + 1) * size).fold(0., |peak, i| mono(i).abs().max(peak))
    });
    let max = peaks.iter().fold(0f32, |a, b| a.max(*b)).max(f32::EPSILON);
    peaks.map(|peak| peak / max)
}

struct Pad {
    pulse: usize,
    /// Which of its sounds is drawn: the one that played last.
    shown: usize,
}

struct Board {
    pads: [Pad; ITEMS.len()],
    /// By name, once measured.
    peaks: Vec<(&'static str, [f32; BARS])>,
    _measure: Task<()>,
    _keys: Subscription,
}

impl Board {
    fn play(&mut self, index: usize, cx: &mut App) {
        let (_, _, sounds) = ITEMS[index];
        let pad = &mut self.pads[index];
        pad.shown = pad.pulse % sounds.len();
        pad.pulse += 1;
        sounds[pad.shown].play(cx);
    }
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let board = window.use_keyed_state("board", cx, |_, cx| Board {
        pads: std::array::from_fn(|_| Pad { pulse: 0, shown: 0 }),
        peaks: Vec::new(),
        _measure: cx.spawn(async move |this, cx| {
            let measured = cx.background_executor().spawn(async {
                let measure = |sound: &Sound| (sound.name, peaks(sound));
                sounds::ALL.iter().map(measure).collect()
            });
            let measured = measured.await;
            this.update(cx, |this: &mut Board, cx| {
                this.peaks = measured;
                cx.notify();
            })
            .ok();
        }),
        _keys: cx.observe_keystrokes(|this, event, _, cx| {
            let keystroke = &event.keystroke;
            let held = keystroke.modifiers;
            if held.platform || held.control || held.alt {
                return;
            }
            let pressed = |item: &Item| item.1 == Some(keystroke.key.as_str());
            if let Some(index) = ITEMS.iter().position(pressed) {
                this.play(index, cx);
                cx.notify();
            }
        }),
    });
    let bounds = bounds_tracker("bounds", window, cx);
    // Columns follow the board's own width, so it fits a page or a preview stage.
    let columns = match bounds.get(cx).map_or(0., |b| f32::from(b.size.width)) {
        768.0.. => 4,
        576.0.. => 3,
        _ => 2,
    };
    let pads: Vec<_> = (0..ITEMS.len())
        .map(|index| window.with_id(index, |window| pad(index, &board, window, cx)))
        .collect();
    div()
        .w_full()
        .px_4()
        .py_6()
        .child(
            div()
                .relative()
                .child(bounds.probe())
                .grid()
                .grid_cols(columns)
                .gap_3()
                .children(pads),
        )
        .into_any_element()
}

/// Plays a sound when pressed and draws its waveform.
fn pad(index: usize, board: &Entity<Board>, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let (name, key, sounds) = ITEMS[index];
    let state = board.read(cx);
    let (pulse, sound) = (state.pads[index].pulse, &sounds[state.pads[index].shown]);
    let measured = state.peaks.iter().find(|(name, _)| *name == sound.name);
    let peaks = measured.map(|(_, peaks)| *peaks);

    let focus = window
        .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let ringed = focus_visible("ringed", &focus, window, cx);
    let pointer = pointer("pointer", window, cx);
    let over_name = beui::interaction::pointer("over-name", window, cx);
    let hovered = pointer.hovered || over_name.hovered;
    let scale = if pointer.pressed && !motion::reduced_motion(cx) {
        0.98
    } else {
        1.
    };
    let press = Transition::css(0.15, Ease::OUT);
    let scale = animated("scale", scale, press, window, cx);

    let hint = key.map(|key| {
        div()
            .absolute()
            .top_2()
            .right_2()
            .size_5()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(theme.muted)
            .type_px(10., 15.)
            .medium()
            .text_color(theme.muted_foreground)
            .child(text(key.to_uppercase()))
    });
    let wave = wave(sound, peaks, pulse, hovered, window, cx);
    let stage = div()
        .relative()
        .m_2()
        .mb_0()
        .rounded_2xl()
        .bg(theme.background)
        .px_5()
        .py_6()
        .child(wave)
        .children(hint);
    let row = div()
        .flex()
        .min_w_0()
        .items_center()
        .justify_between()
        .gap_2()
        .px_4()
        .py_3p5()
        .child(
            // The name lies over the button, so pressing it plays nothing.
            over_name
                .track(div().id("name"))
                .min_w_0()
                .occlude()
                .on_mouse_down(MouseButton::Left, |_, window, cx| window.blur(cx))
                .font_family(font::DISPLAY)
                .type_base()
                .medium()
                .text_color(theme.foreground)
                .child(text(name).tracking(-0.025).truncate()),
        )
        .child(
            div()
                .flex_none()
                .type_xs()
                .text_color(theme.muted_foreground)
                .child(
                    text(format!("{:.0} ms", sound.duration * 1000.))
                        .nowrap()
                        .tabular(),
                ),
        );
    let play = board.clone();
    let card = pointer
        .track(
            div()
                .id(index)
                .relative()
                .flex()
                .flex_col()
                .rounded_3xl()
                .bg(theme.card),
        )
        .role(gpui::Role::Button)
        .aria_label(format!("Play {name}"))
        .track_focus(&focus.tab_stop(true))
        .on_click(move |_, _, cx| {
            play.update(cx, |board, cx| {
                board.play(index, cx);
                cx.notify();
            })
        })
        .child(stage)
        .child(row)
        .when(ringed, |this| {
            let rings = [ring(2., theme.background), ring(4., theme.ring)];
            this.child(box_shadow(px(24.), rings))
        });
    effect(card)
        .transform(beui::Transform::new().scale(scale))
        .into_any_element()
}

/// A sound's waveform. Each new `pulse` lights the bars and runs a playhead across for its length.
fn wave(
    sound: &Sound,
    peaks: Option<[f32; BARS]>,
    pulse: usize,
    hovered: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let strength = match (hovered, theme.dark) {
        (false, false) => 0.25,
        (false, true) => 0.35,
        (true, false) => 0.45,
        (true, true) => 0.55,
    };
    let fade = Transition::css(0.3, Ease::TAILWIND);
    let shown = if peaks.is_some() { 1. } else { 0.5 };
    let shown = animated("shown", shown, fade, window, cx);
    let resting = alpha(theme.muted_foreground, strength);
    let resting = animated("resting", resting, fade, window, cx);
    // Short sounds still get a sweep the eye can follow.
    let sweep = sound.duration.max(0.3);
    let seconds = if pulse > 0 {
        motion::elapsed("lit", pulse, Some(sweep + 0.25), window, cx)
    } else {
        f32::INFINITY
    };
    let lit = 1. - Ease::OUT.at((seconds / (sweep + 0.25)).min(1.));
    let progress = (seconds / sweep).min(1.);
    let head = (progress < 1. && !motion::reduced_motion(cx)).then(|| {
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(gpui::relative(progress))
            .w(px(1.))
            .bg(alpha(theme.primary, 1. - Ease::OUT.at(progress)))
    });
    div()
        .relative()
        .h_10()
        .w_full()
        .overflow_hidden()
        .child(bars(peaks, alpha(resting, shown)))
        .when(lit > 0., |this| {
            this.child(bars(peaks, alpha(theme.primary, lit)))
        })
        .children(head)
}

fn bars(peaks: Option<[f32; BARS]>, color: Hsla) -> impl IntoElement {
    let bar = |i: usize| {
        let height = peaks.map_or(0.06, |peaks| peaks[i].max(0.06));
        div()
            .h(gpui::relative(height))
            .min_h(px(3.))
            .flex_1()
            .rounded_full()
            .bg(color)
    };
    div()
        .cover()
        .flex()
        .items_center()
        .gap(px(3.))
        .children((0..BARS).map(bar))
}
