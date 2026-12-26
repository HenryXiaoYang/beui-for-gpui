use beui::{prelude::*, voice_note::VoiceNote};

/// Simulated syllables and pauses stand in for a real microphone.
fn level(seconds: f64) -> f32 {
    // Mostly speaking, with short breaths between phrases.
    let phrase = 0.55 + 0.45 * (seconds * 0.9).sin();
    let syllable = (seconds * 8.7 + (seconds * 2.3).sin()).sin().max(0.);
    (0.1 + phrase * (0.18 + syllable.powi(2) * 0.72)) as f32
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let message = window.use_keyed_state("message", cx, |_, _| SharedString::default());
    let level = if motion::reduced_motion(cx) {
        0.3
    } else {
        // `useAnimationFrame` counts from the first frame after the one that mounts it.
        let seconds = motion::elapsed("speech", (), Some(0.), window, cx) - 0.016;
        level(seconds.max(0.).into())
    };
    let say = |what: SharedString| {
        let message = message.clone();
        move |cx: &mut App| {
            message.update(cx, |message, cx| {
                *message = what.clone();
                cx.notify();
            });
        }
    };
    let (started, discarded) = (say("".into()), say("Recording discarded.".into()));
    let sent = message.clone();
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .w_full()
        .max_w(px(384.))
        .child(
            VoiceNote::new("note")
                .level(level)
                .on_record_start(move |_, cx| started(cx))
                .on_discard(move |_, cx| discarded(cx))
                .on_send(move |length, _, cx| {
                    let seconds = length.as_secs_f64().round().max(1.);
                    sent.update(cx, |message, cx| {
                        *message = format!("Sent a {seconds}s voice note.").into();
                        cx.notify();
                    });
                }),
        )
        .child(
            div()
                .h_4()
                .type_xs()
                .text_color(cx.theme().muted_foreground)
                .child(text(message.read(cx).clone())),
        )
        .into_any_element()
}
