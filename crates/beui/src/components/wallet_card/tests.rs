use super::*;
use gpui::{Context, Global, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext};
use std::time::Duration;

#[test]
fn addresses_are_shortened() {
    let address = "0x8f3Cb1a29e4D7c6F1B2a3E9d0C4b5A6f7D8e9C0b";
    assert_eq!(shortened(address), "0x8f3C…9C0b");
    assert_eq!(shortened("vitalik.eth1"), "vitalik.eth1");
    assert_eq!(shortened("vitalik.eth12"), "vitali…th12");
    assert_eq!(shortened("ééééééééééééé"), "éééééé…éééé");
    assert_eq!(shortened(""), "");
}

#[test]
fn pictures_stay_the_same_and_have_two_colors() {
    assert_eq!(tints("main").map(f32::round), [291., 5., 158.]);
    for id in 0..1000 {
        let [_, from, to] = tints(&id.to_string());
        let apart = (from - to).rem_euclid(360.);
        assert!((59.9..300.1).contains(&apart), "{id}: {from} and {to}");
    }
}

struct Demo {
    balance: f64,
    shown: bool,
    accounts: usize,
    name: &'static str,
    log: Vec<String>,
}

impl Global for Demo {}

fn heard(cx: &mut App, what: String) {
    cx.global_mut::<Demo>().log.push(what);
}

struct Stage;

impl Render for Stage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let app = cx.global::<Demo>();
        let accounts = (0..app.accounts).map(|at| {
            let name = if at == 0 {
                app.name.to_owned()
            } else {
                format!("Account {at}")
            };
            WalletAccount::new(at.to_string(), name, format!("0x{at:040}"))
        });
        let card = WalletCard::new("wallet", app.balance)
            .accounts(accounts.collect::<Vec<_>>())
            .search_recent(["Uniswap", "vitalik.eth", "Uniswap"])
            .on_account_change(|id, _, cx| heard(cx, format!("account {id}")))
            .on_search_change(|text, _, cx| heard(cx, format!("typed {text}")))
            .on_search_submit(|text, _, cx| heard(cx, format!("search {text}")))
            .on_notifications(|_, cx| heard(cx, "bell".into()));
        div().size_full().children(app.shown.then_some(card))
    }
}

fn stage<'a>(
    accounts: usize,
    name: &'static str,
    cx: &'a mut TestAppContext,
) -> &'a mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Demo {
            balance: 100.,
            shown: true,
            accounts,
            name,
            log: Vec::new(),
        });
    });
    let (_, cx) = cx.add_window_view(|_, _| Stage);
    cx.simulate_accessibility_activation();
    pass(cx, 800);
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
    pass(cx, 16);
}

fn set(cx: &mut VisualTestContext, change: impl FnOnce(&mut Demo)) {
    cx.update(|_, cx| change(cx.global_mut::<Demo>()));
    pass(cx, 16);
}

fn log(cx: &mut VisualTestContext) -> Vec<String> {
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Demo>().log))
}

fn reads(cx: &mut VisualTestContext, what: &str) -> bool {
    let tree = cx.update(|window, _| window.debug_a11y_tree_json());
    tree.unwrap().contains(what)
}

fn enter(cx: &mut VisualTestContext) {
    let keystroke = gpui::Keystroke::parse("enter").unwrap();
    cx.simulate_keystrokes("enter");
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
    pass(cx, 700);
}

const SWITCHER: (f32, f32) = (45., 45.);
const SEARCH: (f32, f32) = (244., 45.);
const BELL: (f32, f32) = (280., 45.);
/// The second row of the accounts, and the button in it that copies.
const ROW: (f32, f32) = (120., 151.);
const COPY: (f32, f32) = (277., 151.);
const EYE: (f32, f32) = (185., 105.);

#[gpui::test]
fn picks_and_copies_accounts(cx: &mut TestAppContext) {
    let cx = stage(3, "Main", cx);
    press(cx, SWITCHER);
    pass(cx, 700);
    press(cx, COPY);
    let copied = cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
    assert_eq!(copied, Some(format!("0x{:040}", 1)));
    assert!(log(cx).is_empty() && reads(cx, "Copied"));
    pass(cx, 1500);
    assert!(!reads(cx, "Copied"));
    press(cx, ROW);
    assert_eq!(log(cx), ["account 1"]);
    // It takes no more presses on its way out.
    press(cx, (120., 203.));
    assert!(log(cx).is_empty());
    pass(cx, 700);
    // Focus is back on the button, which shows the one that was picked.
    enter(cx);
    assert!(reads(cx, "Copy address"));
    cx.simulate_keystrokes("escape");
    pass(cx, 700);
    assert!(!reads(cx, "Copy address"));
}

#[gpui::test]
fn searches(cx: &mut TestAppContext) {
    let cx = stage(3, "Main", cx);
    press(cx, SEARCH);
    pass(cx, 700);
    // Nothing to search for.
    cx.simulate_keystrokes("space enter");
    assert_eq!(log(cx), ["typed  "]);
    cx.simulate_keystrokes("a b enter");
    pass(cx, 700);
    assert_eq!(log(cx), ["typed  a", "typed  ab", "search ab"]);
    // The text is still there. Without it all recent ones are, each once.
    enter(cx);
    assert!(!reads(cx, "vitalik.eth"));
    cx.simulate_keystrokes("cmd-a backspace");
    pass(cx, 700);
    log(cx);
    press(cx, (120., 130.));
    assert_eq!(log(cx), ["typed vitalik.eth", "search vitalik.eth"]);
    pass(cx, 700);
    assert!(!reads(cx, "Uniswap"));
    enter(cx);
    assert!(reads(cx, "vitalik.eth"));
}

#[gpui::test]
fn a_long_name_leaves_the_buttons_free(cx: &mut TestAppContext) {
    let name = "The account that I keep for the things I never want to spend";
    let cx = stage(2, name, cx);
    press(cx, BELL);
    assert_eq!(log(cx), ["bell"]);
    press(cx, SEARCH);
    pass(cx, 700);
    cx.simulate_keystrokes("a");
    assert_eq!(log(cx), ["typed a"]);
}

#[gpui::test]
fn the_last_change_stays_until_the_next(cx: &mut TestAppContext) {
    let cx = stage(1, "Main", cx);
    assert!(!reads(cx, "$0.00"));
    set(cx, |app| app.balance = 100.000_000_1);
    pass(cx, 500);
    assert!(!reads(cx, "$0.00"));
    set(cx, |app| app.balance = 150.);
    // Two more while the first one comes in.
    set(cx, |app| app.balance = 130.);
    set(cx, |app| app.balance = 120.);
    pass(cx, 500);
    assert!(reads(cx, "-$10.00"));
    press(cx, EYE);
    pass(cx, 700);
    assert!(!reads(cx, "120.00") && !reads(cx, "$10.00"));
    press(cx, EYE);
    pass(cx, 700);
    assert!(reads(cx, "$120.00") && reads(cx, "-$10.00"));
}

#[gpui::test]
fn can_go_away_and_lose_its_accounts_at_any_time(cx: &mut TestAppContext) {
    let cx = stage(300, "Main", cx);
    press(cx, SWITCHER);
    pass(cx, 100);
    set(cx, |app| app.accounts = 1);
    pass(cx, 100);
    set(cx, |app| app.accounts = 0);
    pass(cx, 700);
    set(cx, |app| app.accounts = 3);
    press(cx, SEARCH);
    pass(cx, 100);
    set(cx, |app| app.shown = false);
    pass(cx, 700);
    set(cx, |app| app.shown = true);
    pass(cx, 100);
    // Fast ones.
    for _ in 0..5 {
        press(cx, SWITCHER);
    }
    pass(cx, 700);
}
