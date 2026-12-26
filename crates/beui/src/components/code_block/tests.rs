use super::*;
use crate::shared::agent::stage::{change, frames, stage};

#[derive(Clone)]
struct Page(usize, CodeBlockStatus, bool);

impl gpui::Global for Page {}

fn page(page: &Page, _: &mut Window, _: &mut App) -> AnyElement {
    let code = "const wide = 'a line that takes more than one row';\n".repeat(page.0);
    let block = CodeBlock::new("block", code)
        .status(page.1)
        .max_height(100.);
    let block = if page.2 { block.wrap() } else { block };
    div()
        .w(px(300.))
        .child(block)
        .child(div().h(px(10.)).debug_selector(|| "below".into()))
        .into_any_element()
}

#[gpui::test]
fn long_code_streams_and_wraps(cx: &mut gpui::TestAppContext) {
    let cx = stage(Page(0, CodeBlockStatus::Streaming, true), page, cx);
    let top = |cx: &mut gpui::VisualTestContext| {
        cx.debug_bounds("below")
            .map(|bounds| f32::from(bounds.top()))
    };
    // The header, a border, padding and one empty line.
    assert_eq!(top(cx), Some(40. + 1. + 16. + 20.));
    cx.update(|_, cx| change(cx, |page: &mut Page| page.0 = 2000));
    frames(cx, 200);
    assert_eq!(top(cx), Some(140.));
    cx.update(|_, cx| {
        change(cx, |page: &mut Page| {
            *page = Page(1, CodeBlockStatus::Complete, false)
        })
    });
    frames(cx, 2);
    assert_eq!(top(cx), Some(40. + 1. + 16. + 40.));
}

#[gpui::test]
fn a_screen_reader_finds_what_is_seen(cx: &mut gpui::TestAppContext) {
    let draw = |_: &Page, _: &mut Window, _: &mut App| {
        let block = CodeBlock::new("block", "let a = 1;").filename("a.ts");
        block.status(CodeBlockStatus::Streaming).into_any_element()
    };
    let cx = stage(Page(1, CodeBlockStatus::Streaming, false), draw, cx);
    let expected = r#"Label ="a.ts"
Label ="TYPESCRIPT"
Label ="Writing"
Button "Copy code"
Log busy polite
  Code ="let a = 1;"
"#;
    assert_eq!(crate::aria::testing::tree(cx), expected);
}
