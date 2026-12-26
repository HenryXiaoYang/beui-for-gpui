use super::*;
use gpui::{
    ClipboardItem, Context, Global, Modifiers, MouseButton, Render, TestAppContext,
    VisualTestContext,
};
use std::time::Duration;

struct Demo {
    tokens: Vec<Token>,
    shown: bool,
    swaps: Vec<SwapOrder>,
    changes: Vec<SwapOrder>,
}

impl Global for Demo {}

struct Stage;

impl Render for Stage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let demo = cx.global::<Demo>();
        let card = MultiChainSwap::new("swap")
            .chains([Chain::new("x", "X", "X")])
            .tokens(demo.tokens.clone())
            .on_change(|order, _, cx| cx.global_mut::<Demo>().changes.push(order.clone()))
            .on_swap(|order, _, cx| cx.global_mut::<Demo>().swaps.push(order.clone()));
        div().size_full().children(demo.shown.then_some(card))
    }
}

fn token(id: impl Into<SharedString>, balance: f64) -> Token {
    let id = id.into();
    Token::new(id.clone(), id.clone(), id, "x")
        .balance(balance)
        .usd(2.)
}

fn stage(tokens: Vec<Token>, cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Demo {
            tokens,
            shown: true,
            swaps: Vec::new(),
            changes: Vec::new(),
        });
    });
    let (_, cx) = cx.add_window_view(|_, _| Stage);
    cx.simulate_accessibility_activation();
    pass(cx, 600);
    cx
}

/// Lets time go by in frames of 16ms.
fn pass(cx: &mut VisualTestContext, milliseconds: u64) {
    for _ in 0..milliseconds.div_ceil(16) {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| {
            window.refresh();
            window.simulate_next_frame(cx);
        });
        cx.run_until_parked();
    }
}

fn press(cx: &mut VisualTestContext, (x, y): (f32, f32)) {
    let at = point(px(x), px(y));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    pass(cx, 32);
}

fn paste(cx: &mut VisualTestContext, text: &str) {
    cx.update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_string(text.into())));
    press(cx, FIELD);
    cx.simulate_keystrokes("cmd-a cmd-v");
    pass(cx, 32);
}

fn set(cx: &mut VisualTestContext, change: impl FnOnce(&mut Demo)) {
    cx.update(|_, cx| change(cx.global_mut::<Demo>()));
    pass(cx, 16);
}

fn take(cx: &mut VisualTestContext) -> (Vec<SwapOrder>, Vec<SwapOrder>) {
    cx.update(|_, cx| {
        let demo = cx.global_mut::<Demo>();
        (
            std::mem::take(&mut demo.swaps),
            std::mem::take(&mut demo.changes),
        )
    })
}

fn reads(cx: &mut VisualTestContext, what: &str) -> bool {
    let tree = cx.update(|window, _| window.debug_a11y_tree_json());
    tree.unwrap().contains(what)
}

const FIELD: (f32, f32) = (60., 121.);
const TOKEN: (f32, f32) = (360., 130.);
const MAX: (f32, f32) = (365., 175.);
const FLIP: (f32, f32) = (210., 208.);
const SEND: (f32, f32) = (110., 505.);

const SWAP: (f32, f32) = (210., 566.);

#[gpui::test]
fn tells_what_to_swap(cx: &mut TestAppContext) {
    let cx = stage(
        vec![token("eth-eth", 5.), token("sol-sol", 9.), token("c", 1.)],
        cx,
    );
    assert!(take(cx).1.is_empty());
    paste(cx, "1,5");
    press(cx, FLIP);
    pass(cx, 700);
    let order = SwapOrder {
        from: "sol-sol".into(),
        to: "eth-eth".into(),
        amount: "1.5".into(),
        address: None,
    };
    press(cx, SWAP);
    let (swaps, changes) = take(cx);
    assert_eq!(swaps, std::slice::from_ref(&order));
    assert_eq!(changes.last(), Some(&order));
    // More than there is.
    paste(cx, "1.000,25");
    assert_eq!(
        take(cx).1.last().map(|order| order.amount.clone()),
        Some("1000.25".into())
    );
    press(cx, SWAP);
    assert!(take(cx).0.is_empty() && reads(cx, "Insufficient"));
}

#[gpui::test]
fn small_and_huge_amounts_are_typed_in_full(cx: &mut TestAppContext) {
    let cx = stage(vec![token("eth-eth", 1.5e-10), token("sol-sol", 1e25)], cx);
    press(cx, MAX);
    let last = |cx: &mut VisualTestContext| take(cx).1.last().map(|order| order.amount.to_string());
    assert_eq!(last(cx).as_deref(), Some("0.00000000015"));
    press(cx, FLIP);
    pass(cx, 700);
    press(cx, MAX);
    assert_eq!(last(cx), Some(format!("1{}", "0".repeat(25))));
    paste(cx, &"9".repeat(400));
    pass(cx, 700);
    press(cx, SWAP);
    assert!(take(cx).0.is_empty());
}

#[gpui::test]
fn the_wallet_changes_while_the_user_types(cx: &mut TestAppContext) {
    let cx = stage(vec![token("eth-eth", 5.), token("sol-sol", 9.)], cx);
    press(cx, FIELD);
    cx.simulate_keystrokes("cmd-a 4");
    set(cx, |demo| {
        demo.tokens = vec![token("eth-eth", 3.), token("sol-sol", 9.)]
    });
    cx.simulate_keystrokes(", 2 3 left left 9");
    pass(cx, 500);
    assert_eq!(
        take(cx).1.last().map(|order| order.amount.clone()),
        Some("4.923".into())
    );
    assert!(reads(cx, "Insufficient eth-eth"));
    // The pair is gone, and later everything.
    set(cx, |demo| {
        demo.tokens = vec![token("a", 50.), token("b", 9.)]
    });
    assert!(reads(cx, "Swap a"));
    press(cx, TOKEN);
    set(cx, |demo| demo.tokens.clear());
    pass(cx, 100);
    set(cx, |demo| demo.shown = false);
    pass(cx, 700);
}

#[gpui::test]
fn the_picker_keeps_and_returns_focus(cx: &mut TestAppContext) {
    let cx = stage(
        (0..3000).map(|at| token(format!("t{at}"), 5.)).collect(),
        cx,
    );
    press(cx, TOKEN);
    pass(cx, 700);
    let scroll = |cx: &mut VisualTestContext, by: f32| {
        cx.simulate_event(gpui::ScrollEvent {
            position: point(px(210.), px(400.)),
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(by))),
            ..Default::default()
        });
        pass(cx, 32);
    };
    assert!(reads(cx, "t3 t3") && !reads(cx, "t1000 t1000"));
    scroll(cx, -54.5 * 1000.);
    assert!(!reads(cx, "t3 t3") && reads(cx, "t1000 t1000"));
    scroll(cx, -1e6);
    assert!(reads(cx, "t2999 t2999"));
    // Straight into the search field.
    cx.simulate_keystrokes("t 1 9 9");
    pass(cx, 100);
    assert!(reads(cx, "t199 t199") && !reads(cx, "t198 t198"));
    let key = |cx: &mut VisualTestContext, key: &'static str| {
        cx.simulate_keystrokes(key);
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse(key).unwrap(),
        });
        pass(cx, 32);
    };
    // Past the button for closing, both chips, to the row, and round again.
    for _ in 0..4 {
        key(cx, "tab");
    }
    key(cx, "enter");
    pass(cx, 700);
    assert_eq!(
        take(cx).1.last().map(|order| order.from.clone()),
        Some("t199".into())
    );
    // Back on the button that opened it.
    key(cx, "enter");
    pass(cx, 700);
    assert!(reads(cx, "Select from token"));
    key(cx, "escape");
    pass(cx, 700);
    assert!(!reads(cx, "Select from token"));
}

#[gpui::test]
fn sends_to_an_address_that_looks_right(cx: &mut TestAppContext) {
    let cx = stage(vec![token("eth-eth", 5.), token("sol-sol", 9.)], cx);
    press(cx, SEND);
    pass(cx, 700);
    cx.simulate_keystrokes("a b c . e t");
    pass(cx, 300);
    assert!(take(cx).1.is_empty());
    cx.simulate_keystrokes("h");
    pass(cx, 300);
    assert_eq!(
        take(cx).1.last().and_then(|order| order.address.clone()),
        Some("abc.eth".into())
    );
    assert!(reads(cx, "Swap + Send to abc.eth"));
    press(cx, SEND);
    pass(cx, 700);
    assert_eq!(
        take(cx).1.last().map(|order| order.address.clone()),
        Some(None)
    );
}
