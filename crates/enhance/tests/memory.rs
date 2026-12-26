//! Watches the memory of the graphics card, which all tests of a process share, so there is one.
#![cfg(all(target_os = "macos", feature = "test-support"))]

use beui_enhance::effect;
use gpui::{Context, IntoElement, Render, Styled as _, Window, black, div, prelude::*, px, size};
use objc2_metal::{MTLCreateSystemDefaultDevice, MTLDevice as _};
use std::{sync::Arc, time::Duration};

struct Blurred(bool);

impl Render for Blurred {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let panel = div().size_full().bg(black());
        div()
            .size_full()
            .children(self.0.then(|| effect(panel).blur(4.)))
    }
}

#[test]
fn an_effect_that_ended_holds_no_textures() {
    let device = MTLCreateSystemDefaultDevice().unwrap();
    let mut cx = beui_enhance::headless_app(Arc::new(()));
    let window = cx
        .open_window(size(px(1000.), px(1000.)), |_, cx| {
            cx.new(|_| Blurred(false))
        })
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
        device.currentAllocatedSize() as i64 / 1_000_000
    };
    draw(false);
    let without = draw(false);
    draw(true);
    // A window of 1000 by 1000 needs two textures of 4 MB or more for its blur.
    assert!(draw(true) >= without + 8);
    std::thread::sleep(Duration::from_millis(2500));
    let after = draw(false);
    assert!(after <= without + 1, "{after} MB instead of {without}");
}
