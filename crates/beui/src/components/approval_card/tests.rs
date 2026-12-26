use super::*;
use crate::shared::agent::stage::{change, click, frames, press, stage};
use gpui::{TestAppContext, VisualTestContext};

#[test]
fn white_space_is_no_answer() {
    let mut answer = ApprovalAnswer::default();
    assert!(!answer.given());
    answer.custom = " \t".into();
    assert!(!answer.given());
    answer.custom = " no".into();
    assert!(answer.given());
    assert!(
        ApprovalAnswer {
            selected: vec!["a".into()],
            custom: "".into()
        }
        .given()
    );
    assert_eq!(counted("{current}/{total}", 0, 3), "1/3");
}

#[derive(Clone, Default)]
struct Demo {
    settled: bool,
    controlled: bool,
    heard: Vec<String>,
}

impl gpui::Global for Demo {}

fn hear(cx: &mut App, what: String) {
    change(cx, |demo: &mut Demo| demo.heard.push(what));
}

fn told(answers: &ApprovalAnswers) -> String {
    let answers = answers.iter().map(|(id, answer)| {
        let picked = answer.selected.join("+");
        format!("{id}={picked}{}", answer.custom)
    });
    answers.collect::<Vec<_>>().join(" ")
}

/// Rows of 36px start at 49px, or at 73px under a description.
fn page(demo: &Demo, _: &mut Window, _: &mut App) -> AnyElement {
    let options = || [ApprovalOption::new("a", "A"), ApprovalOption::new("b", "B")];
    let mut card = ApprovalCard::new("card")
        .questions([
            ApprovalQuestion::new("1", "One?").options(options()),
            ApprovalQuestion::new("2", "Two?")
                .options(options())
                .multiple(),
            ApprovalQuestion::new("3", "Three?").allow_custom(),
        ])
        .on_step_change(|step, _, cx| hear(cx, format!("step {step}")))
        .on_submit(|answers, _, cx| hear(cx, told(answers)));
    if demo.settled {
        card = card.status(ApprovalStatus::Answered);
    }
    if demo.controlled {
        card = card.step(0).answers(ApprovalAnswers::new());
    }
    let after = div().h(px(1.)).debug_selector(|| "after".into());
    div()
        .w(px(400.))
        .child(card)
        .child(after)
        .into_any_element()
}

fn heard(cx: &mut VisualTestContext) -> Vec<String> {
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Demo>().heard))
}

/// The bottom of the card.
fn height(cx: &mut VisualTestContext) -> f32 {
    f32::from(cx.debug_bounds("after").unwrap().top())
}

#[gpui::test]
fn questions_are_answered_one_after_the_other(cx: &mut TestAppContext) {
    let cx = stage(Demo::default(), page, cx);
    frames(cx, 2);
    // Two quick picks go on only once, from the last one.
    click(cx, 70., 67.);
    click(cx, 70., 105.);
    assert!(heard(cx).is_empty());
    frames(cx, 60);
    assert_eq!(heard(cx), ["step 1"]);
    // Several can be picked here, so it waits.
    click(cx, 70., 67.);
    click(cx, 70., 105.);
    click(cx, 70., 67.);
    frames(cx, 60);
    assert!(heard(cx).is_empty());
    let next = height(cx) - 33.;
    click(cx, 367., next);
    frames(cx, 60);
    assert_eq!(heard(cx), ["step 2"]);
    let submit = height(cx) - 33.;
    click(cx, 340., submit);
    assert!(heard(cx).is_empty(), "nothing is written yet");
    click(cx, 100., 70.);
    cx.simulate_input("done");
    frames(cx, 1);
    click(cx, 340., submit);
    assert_eq!(heard(cx), ["1=b 2=b 3=done"]);

    let form = height(cx);
    cx.update(|_, cx| change(cx, |demo: &mut Demo| demo.settled = true));
    frames(cx, 30);
    assert!(height(cx) < form, "the form has folded away");
    click(cx, 340., submit);
    press(cx, "tab enter");
    assert!(heard(cx).is_empty());
}

#[gpui::test]
fn a_card_that_settles_does_not_go_on(cx: &mut TestAppContext) {
    let cx = stage(Demo::default(), page, cx);
    frames(cx, 2);
    click(cx, 70., 67.);
    cx.update(|_, cx| change(cx, |demo: &mut Demo| demo.settled = true));
    frames(cx, 60);
    assert!(heard(cx).is_empty());
}

#[gpui::test]
fn a_controlled_card_only_asks(cx: &mut TestAppContext) {
    let demo = Demo {
        controlled: true,
        ..Demo::default()
    };
    let cx = stage(demo, page, cx);
    frames(cx, 2);
    let before = height(cx);
    click(cx, 70., 67.);
    frames(cx, 60);
    assert_eq!(heard(cx), ["step 1"]);
    assert_eq!(height(cx), before, "it stays at the first question");
}
