//! Measures text with the system's own text engine, which other tests replace.

use gpui::{Empty, TextRun, black, font, prelude::*, px, size};
use std::sync::Arc;

/// Pairs such as "Yo" and "Fr" are closer together than their letters are wide.
#[test]
fn a_line_is_as_wide_on_every_system() {
    let mut cx = beui_enhance::headless_app(Arc::new(()));
    cx.update(beui::init);
    let window = cx
        .open_window(size(px(100.), px(100.)), |_, cx| cx.new(|_| Empty))
        .unwrap();
    let line = "You're getting close to your storage limit. Free up";
    let run = TextRun {
        len: line.len(),
        font: font(beui::font::SANS),
        color: black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let width = window
        .update(&mut cx, |_, window, _| {
            let shaped = window
                .text_system()
                .shape_line(line.into(), px(14.), &[run], None);
            f32::from(shaped.width)
        })
        .unwrap();
    assert!((width - 325.).abs() < 0.5, "{width}");
}
