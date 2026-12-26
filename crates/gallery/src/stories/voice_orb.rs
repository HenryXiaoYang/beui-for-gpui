use beui::{prelude::*, voice_orb::VoiceOrb};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let wide = window.viewport_size().width >= px(640.);
    let activity = if motion::reduced_motion(cx) {
        0.
    } else {
        // Simulated syllables and pauses demonstrate activity without opening audio.
        let t = motion::elapsed("clock", (), None, window, cx);
        let phrase = (t * 0.85).sin().max(0.);
        let syllable = (t * 9.3 + (t * 2.1).sin()).sin().max(0.);
        phrase * (0.12 + syllable.powi(2) * 0.72)
    };
    let preview = VoiceOrb::new("orb")
        .activity(activity)
        .aria_label("Voice visualization")
        .when(wide, |this| this.w_72());

    // What the preview can't show: steady levels, other colors, speeds and shapes, and one that a
    // press on it pauses.
    let paused = window.use_keyed_state("paused", cx, |_, _| false);
    let level = window.use_keyed_state("level", cx, |_, _| 1f32);
    let more = div()
        .flex()
        .items_center()
        .gap_4()
        .child(
            VoiceOrb::new("blue")
                .w_32()
                .activity(0.8)
                .speed(2.)
                .colors([0x4f7cff, 0xffffff, 0x120a4a].map(rgb)),
        )
        .child(
            div()
                .id("pause")
                .child(
                    VoiceOrb::new("pausable")
                        .w_32()
                        .activity(level)
                        .paused(*paused.read(cx)),
                )
                .on_click(move |_, _, cx| {
                    paused.update(cx, |paused, cx| {
                        *paused = !*paused;
                        cx.notify();
                    })
                }),
        )
        .child(VoiceOrb::new("still").w_32().activity(f32::NAN).speed(0.))
        .child({
            let mut wide = VoiceOrb::new("wide").w_40().h_20().activity(0.5);
            wide.style().aspect_ratio = None;
            wide
        });
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_6()
        .child(preview)
        .child(more)
        .into_any_element()
}
