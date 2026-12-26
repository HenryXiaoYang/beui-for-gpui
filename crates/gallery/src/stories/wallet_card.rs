use beui::{
    button::{Button, ButtonSize, ButtonVariant},
    env::random,
    prelude::*,
    wallet_card::{WalletAccount, WalletCard},
};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let balance = window.use_keyed_state("balance", cx, |_, _| 12_480.32);
    let accounts = [
        (
            "main",
            "Main Wallet",
            "0x8f3Cb1a29e4D7c6F1B2a3E9d0C4b5A6f7D8e9C0b",
        ),
        (
            "trading",
            "Trading",
            "0x1a2B3c4D5e6F7a8B9c0D1e2F3a4B5c6D7e8F9a0B",
        ),
        (
            "cold",
            "Cold Storage",
            "0x9F8e7D6c5B4a3E2d1C0b9A8f7E6d5C4b3A2e1F0d",
        ),
    ];
    let accounts = accounts.map(|(id, name, address)| {
        // beUI's own. The card draws a picture itself when it gets none.
        let picture = format!("https://api.dicebear.com/9.x/glass/svg?seed={id}");
        let muted = cx.theme().muted;
        WalletAccount::new(id, name, address)
            .avatar(move || gpui::img(picture.clone()).size_7().rounded_full().bg(muted))
    });
    let card = WalletCard::new("wallet", *balance.read(cx))
        .accounts(accounts)
        .default_change(124.5)
        .search_recent(["vitalik.eth", "0xA0b8…6EB4", "Uniswap", "Send to Trading"])
        .has_notifications(true);
    let simulate = Button::new("simulate")
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::Sm)
        .label("Simulate balance change")
        .on_click(move |_, _, cx| {
            let sign = if random(cx) > 0.5 { 1. } else { -1. };
            let change = sign * (50. + random(cx) as f64 * 400.);
            balance.update(cx, |balance, cx| {
                *balance += change;
                cx.notify();
            })
        });
    div()
        .flex()
        .w_full()
        .flex_col()
        .items_center()
        .gap_4()
        .p_6()
        .child(card)
        .child(simulate)
        .into_any_element()
}
