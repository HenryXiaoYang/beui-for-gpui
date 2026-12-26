use super::*;
use crate::shared::agent::stage::{change, click, frames, press, stage};
use std::cell::RefCell;

#[derive(Clone, Default)]
struct Page {
    status: StreamingResponseStatus,
    paragraphs: usize,
    ratings: Rc<RefCell<Vec<Option<ResponseFeedback>>>>,
}

impl gpui::Global for Page {}

fn page(page: &Page, _: &mut Window, _: &mut App) -> AnyElement {
    let ratings = page.ratings.clone();
    let mut answer = StreamingResponse::new("answer")
        .status(page.status)
        .on_feedback_change(move |rating, _, _| ratings.borrow_mut().push(rating))
        .paragraph(ResponseText::new().link("A link", "https://beui.dev"));
    for _ in 1..page.paragraphs {
        answer = answer.paragraph("Another paragraph of the same answer.");
    }
    div()
        .w(px(400.))
        .child(answer)
        .child(div().h(px(10.)).debug_selector(|| "below".into()))
        .into_any_element()
}

#[gpui::test]
fn links_open_and_ratings_toggle(cx: &mut gpui::TestAppContext) {
    let start = Page::default();
    let ratings = start.ratings.clone();
    let cx = stage(start, page, cx);
    let height = |cx: &mut gpui::VisualTestContext| {
        let below = cx.debug_bounds("below");
        below.map(|bounds| f32::from(bounds.top()))
    };
    assert_eq!(height(cx), Some(24.));
    click(cx, 10., 12.);
    assert_eq!(cx.opened_url().as_deref(), Some("https://beui.dev"));

    let status = |cx: &mut gpui::VisualTestContext, status| {
        cx.update(|_, cx| change(cx, |page: &mut Page| page.status = status));
        frames(cx, 20);
    };
    status(cx, StreamingResponseStatus::Complete);
    assert_eq!(height(cx), Some(24. + 12. + 28.));
    // Helpful, not helpful, and that again.
    click(cx, 14., 50.);
    click(cx, 44., 50.);
    press(cx, "enter");
    let expected = [
        Some(ResponseFeedback::Up),
        Some(ResponseFeedback::Down),
        None,
    ];
    assert_eq!(*ratings.borrow(), expected);
    // An answer that failed can't be rated, and has nothing else here.
    status(cx, StreamingResponseStatus::Error);
    assert_eq!(height(cx), Some(24.));
}

#[gpui::test]
fn a_long_answer_streams(cx: &mut gpui::TestAppContext) {
    let cx = stage(Page::default(), page, cx);
    for paragraphs in [500, 1000, 1500] {
        cx.update(|_, cx| change(cx, |page: &mut Page| page.paragraphs = paragraphs));
        frames(cx, 1);
        let below = cx.debug_bounds("below").map(|bounds| bounds.top());
        assert_eq!(below, Some(px(36. * paragraphs as f32 - 12.)));
    }
}
