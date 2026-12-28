//! Watches the memory of the graphics card, which all tests of a process share, so there is one.
#![cfg(all(
    any(target_os = "macos", target_os = "windows", target_os = "linux"),
    feature = "test-support"
))]

use beui_enhance::{effect, graphics_memory};
use gpui::{Context, IntoElement, Render, Styled as _, Window, black, div, prelude::*, px, size};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

/// A panel in this many blurs around each other.
struct Blurred(usize);

impl Render for Blurred {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let panel = div().size_full().bg(black()).into_any_element();
        let blurred = (0..self.0).fold(panel, |inner, _| {
            effect(div().size_full().child(inner))
                .blur(4.)
                .into_any_element()
        });
        div().size_full().children((self.0 > 0).then_some(blurred))
    }
}

#[test]
fn effects_that_ended_hold_no_textures() {
    let mut cx = beui_enhance::headless_app(Arc::new(()));
    let window = cx
        .open_window(size(px(1000.), px(1000.)), |_, cx| cx.new(|_| Blurred(0)))
        .unwrap();
    let mut draw = |blurred| {
        window
            .update(&mut cx, |view, _, cx| {
                view.0 = blurred;
                cx.notify();
            })
            .unwrap();
        cx.run_until_parked();
        cx.capture_screenshot(window.into()).unwrap();
        graphics_memory().unwrap() as i64 / 1_000_000
    };
    draw(0);
    let without = draw(0);
    if without == 0 {
        // Windows doesn't count what it draws without a graphics card.
        return;
    }
    draw(1);
    // A window of 1000 by 1000 needs two textures of 4 MB or more for its blur.
    let began = Instant::now();
    // Direct3D and wgpu make a texture for the depth once each of them is drawn to.
    let during = (0..6).map(|_| draw(1)).last().unwrap();
    // They are kept for a second, and a computer that is slower than that has let go of them.
    let is_slow = began.elapsed() >= Duration::from_secs(1);
    assert!(
        is_slow || during >= without + 8,
        "{during} MB, {without} before"
    );
    // Those of more effects go while the window still draws one.
    draw(6);
    let began = Instant::now();
    let mut one = 0;
    while began.elapsed() < Duration::from_millis(2500) {
        one = draw(1);
    }
    assert!(one <= during + 1, "{one} MB instead of {during}");
    std::thread::sleep(Duration::from_millis(2500));
    let after = draw(0);
    assert!(after <= without + 1, "{after} MB instead of {without}");
}
