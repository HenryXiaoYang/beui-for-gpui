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

/// A text shows the font it asks for as soon as that is there.
#[test]
fn a_font_that_is_added_later_is_used() {
    use beui::prelude::*;
    use std::{cell::Cell, rc::Rc};

    let mut cx = beui_enhance::headless_app(Arc::new(()));
    let width = Rc::new(Cell::new(0.));
    struct Page(Rc<Cell<f32>>);
    impl gpui::Render for Page {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            let width = self.0.clone();
            let probe = gpui::canvas(
                move |bounds, _, _| width.set(f32::from(bounds.size.width)),
                |_, _, _, _| {},
            );
            let word = div()
                .relative()
                .font_family(beui::font::MONO)
                .text_size(px(16.))
                .child(text("illicit"))
                .child(probe.absolute().size_full());
            div().flex().items_start().child(word)
        }
    }
    let page = width.clone();
    let window = cx
        .open_window(size(px(200.), px(100.)), |_, cx| cx.new(|_| Page(page)))
        .unwrap();
    let draw = |cx: &mut gpui::HeadlessAppContext| {
        cx.update_window(window.into(), |_, window, _| window.refresh())
            .unwrap();
        cx.run_until_parked();
        width.get()
    };
    let before = draw(&mut cx);
    cx.update(beui::init);
    // Every letter of it is 0.6 em wide.
    let after = draw(&mut cx);
    assert!(
        (after - 7. * 9.6).abs() < 0.6 && before != after,
        "{before} {after}"
    );
}

/// macOS and Windows have the fonts that beUI names, and Linux may have none of them.
#[cfg(target_os = "linux")]
#[test]
fn a_missing_font_is_replaced_by_its_first_fallback() {
    let mut cx = beui_enhance::headless_app(Arc::new(()));
    cx.update(beui::init);
    let mut missing = font("Nowhere To Be Found");
    let fallbacks = ["Nor This", beui::font::MONO].map(String::from);
    missing.fallbacks = Some(gpui::FontFallbacks::from_fonts(fallbacks.into()));
    let [found, wanted] = cx.update(|cx| {
        [&missing, &font(beui::font::MONO)].map(|font| {
            let text = cx.text_system();
            let id = text.resolve_font(font);
            text.advance(id, px(100.), 'i').unwrap().width
        })
    });
    assert_eq!(found, wanted);
}
