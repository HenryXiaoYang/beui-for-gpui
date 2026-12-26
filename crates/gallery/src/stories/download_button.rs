use beui::{
    download_button::{DownloadButton, DownloadButtonHandle, DownloadProgress},
    prelude::*,
};
use gpui::Task;
use std::time::Duration;

const DEMO_SECONDS: f64 = 2.4;
const FRAME: u64 = 16;

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let handle = window.use_keyed_state("handle", cx, |_, _| DownloadButtonHandle::default());
    let handle = handle.read(cx).clone();
    let (tick, stage) = crate::autoplay::autoplay(1.5, window, cx);
    if tick {
        handle.press(window, cx);
    }
    stage
        .child(
            DownloadButton::new("download")
                .sound()
                .handle(&handle)
                .on_download(pretend),
        )
        .into_any_element()
}

/// What beUI's button does when it has nothing to download.
fn pretend(progress: DownloadProgress, _: &mut Window, cx: &mut App) -> Task<gpui::Result<()>> {
    let start = motion::now(cx);
    cx.spawn(async move |cx| {
        let mut now = start;
        while now - start < DEMO_SECONDS - 1e-6 {
            // On every frame of a 16ms clock, as `requestAnimationFrame` would.
            let clock = cx
                .update(|cx| beui::env::now(cx))
                .timestamp()
                .as_millisecond();
            let frame = Duration::from_millis(FRAME - clock.rem_euclid(FRAME as i64) as u64);
            cx.background_executor().timer(frame).await;
            now = cx.update(|cx| motion::now(cx));
            let t = ((now - start) / DEMO_SECONDS) as f32;
            progress.report(Ease::IN_OUT.at(t), cx);
        }
        Ok(())
    })
}
