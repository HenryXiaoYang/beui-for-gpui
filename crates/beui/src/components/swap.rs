//! Multi-chain Swap.

mod amount;
mod data;
mod parts;
mod picker;
mod state;

use crate::prelude::*;
use parts::{Deal, action, destination, field_card, flip, header, quote_row};
use state::{Side, State, pair};

/// A network that tokens live on.
#[derive(Clone, Debug, PartialEq)]
pub struct Chain {
    id: SharedString,
    name: SharedString,
    symbol: SharedString,
    tone: Option<(Hsla, Hsla)>,
}

impl Chain {
    /// `id` is what tokens refer to. `symbol` is the short glyph inside its dot.
    pub fn new(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        symbol: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            symbol: symbol.into(),
            tone: None,
        }
    }

    /// The colors of its dot and of the glyph inside. The primary ones by default.
    pub fn tone(mut self, background: impl Into<Hsla>, foreground: impl Into<Hsla>) -> Self {
        self.tone = Some((background.into(), foreground.into()));
        self
    }
}

/// A token to swap.
#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    id: SharedString,
    symbol: SharedString,
    name: SharedString,
    chain: SharedString,
    address: Option<SharedString>,
    balance: Option<f64>,
    usd: Option<f64>,
    trending: bool,
    popular: bool,
}

impl Token {
    /// `id` has to be unique among the tokens. `chain` is the id of the [`Chain`] it lives on.
    pub fn new(
        id: impl Into<SharedString>,
        symbol: impl Into<SharedString>,
        name: impl Into<SharedString>,
        chain: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            symbol: symbol.into(),
            name: name.into(),
            chain: chain.into(),
            address: None,
            balance: None,
            usd: None,
            trending: false,
            popular: false,
        }
    }

    /// Its contract, which the picker shows instead of the balance and searches.
    pub fn address(mut self, address: impl Into<SharedString>) -> Self {
        self.address = Some(address.into());
        self
    }

    /// What the wallet holds. The Max button takes it, and a larger amount can't be swapped.
    pub fn balance(mut self, balance: f64) -> Self {
        self.balance = Some(balance);
        self
    }

    /// The price of one token in US dollars, for the value and the rate.
    pub fn usd(mut self, price: f64) -> Self {
        self.usd = Some(price);
        self
    }

    /// Lists it first in the picker while nothing is filtered.
    pub fn trending(mut self) -> Self {
        self.trending = true;
        self
    }

    /// Lists it in the picker's row of popular tokens, which has room for six.
    pub fn popular(mut self) -> Self {
        self.popular = true;
        self
    }
}

/// The card's texts, for translation. The parts in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct SwapLabels {
    pub title: SharedString,
    pub settings: SharedString,
    pub reverse: SharedString,
    pub enter_amount: SharedString,
    /// With `{symbol}`.
    pub insufficient: SharedString,
    /// With `{address}`.
    pub swap_and_send: SharedString,
    /// With `{from}` and `{to}`.
    pub swap_tokens: SharedString,
    pub send_to_other: SharedString,
    /// With `{address}`.
    pub send_to: SharedString,
    pub address_placeholder: SharedString,
    pub clear_address: SharedString,
    pub close: SharedString,
    pub select_from_token: SharedString,
    pub select_to_token: SharedString,
    pub search_placeholder: SharedString,
    pub all_chains: SharedString,
    pub popular: SharedString,
    pub results: SharedString,
    pub trending: SharedString,
    pub tokens: SharedString,
    pub empty: SharedString,
    pub you_pay: SharedString,
    pub you_get: SharedString,
    pub rate: SharedString,
    pub network_fee: SharedString,
    pub slippage: SharedString,
    pub eta: SharedString,
    pub max: SharedString,
}

impl Default for SwapLabels {
    fn default() -> Self {
        Self {
            title: "Swap".into(),
            settings: "Settings".into(),
            reverse: "Reverse direction".into(),
            enter_amount: "Enter an amount".into(),
            insufficient: "Insufficient {symbol}".into(),
            swap_and_send: "Swap + Send to {address}".into(),
            swap_tokens: "Swap {from} → {to}".into(),
            send_to_other: "Send to different address".into(),
            send_to: "To: {address}".into(),
            address_placeholder: "0x... or name.eth".into(),
            clear_address: "Clear address".into(),
            close: "Close".into(),
            select_from_token: "Select from token".into(),
            select_to_token: "Select to token".into(),
            search_placeholder: "Search name or paste address".into(),
            all_chains: "All".into(),
            popular: "Most popular".into(),
            results: "Results".into(),
            trending: "Trending".into(),
            tokens: "Tokens".into(),
            empty: "No tokens found".into(),
            you_pay: "You pay".into(),
            you_get: "You get".into(),
            rate: "Rate".into(),
            network_fee: "Network fee".into(),
            slippage: "Slippage".into(),
            eta: "ETA".into(),
            max: "Max".into(),
        }
    }
}

/// A card for swapping one token for another, on the same network or across two. Its token
/// buttons open a picker inside the card.
///
/// It is a demo of the interaction, as in beUI: the fee, the slippage and the time are fixed, the
/// rate comes from the tokens' prices, and nothing is sent or reported. Amounts are `f64`s, as
/// beUI's are numbers, so take them for display and never for a transaction.
///
/// ```
/// # use beui::{prelude::*, swap::{Chain, MultiChainSwap, Token}};
/// MultiChainSwap::new("swap")
///     .chains([Chain::new("eth", "Ethereum", "Ξ").tone(rgb(0x627eea), gpui::white())])
///     .tokens([
///         Token::new("eth", "ETH", "Ether", "eth").balance(1.245).usd(3142.),
///         Token::new("usdc", "USDC", "USD Coin", "eth").balance(4521.).usd(1.),
///     ])
///     .default_from("eth")
///     .default_to("usdc");
/// ```
#[derive(IntoElement)]
pub struct MultiChainSwap {
    id: ElementId,
    chains: Option<Vec<Chain>>,
    tokens: Option<Vec<Token>>,
    from: SharedString,
    to: SharedString,
    labels: SwapLabels,
    style: StyleRefinement,
}

impl MultiChainSwap {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            chains: None,
            tokens: None,
            from: "eth-eth".into(),
            to: "sol-sol".into(),
            labels: SwapLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// The networks that the picker filters by. Some well-known ones by default.
    pub fn chains(mut self, chains: impl IntoIterator<Item = Chain>) -> Self {
        self.chains = Some(chains.into_iter().collect());
        self
    }

    /// The tokens to pick from. A few with made-up balances by default. One whose chain is unknown
    /// is left out, and without any the card stays empty.
    pub fn tokens(mut self, tokens: impl IntoIterator<Item = Token>) -> Self {
        self.tokens = Some(tokens.into_iter().collect());
        self
    }

    /// The id of the token to sell at first. "eth-eth" by default. The first token that is free
    /// stands in for an id that isn't among the tokens.
    pub fn default_from(mut self, id: impl Into<SharedString>) -> Self {
        self.from = id.into();
        self
    }

    /// The id of the token to buy at first. "sol-sol" by default.
    pub fn default_to(mut self, id: impl Into<SharedString>) -> Self {
        self.to = id.into();
        self
    }

    pub fn labels(mut self, labels: SwapLabels) -> Self {
        self.labels = labels;
        self
    }
}

/// Styles the card.
impl Styled for MultiChainSwap {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for MultiChainSwap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let chains = self.chains.unwrap_or_else(|| data::chains(&theme));
        let tokens = self.tokens.unwrap_or_else(data::tokens);
        let labels = self.labels;
        let known: Vec<_> = tokens
            .iter()
            .filter_map(|token| Some((token, chains.iter().find(|chain| chain.id == token.chain)?)))
            .collect();
        let id = self.id.clone();
        let mut root = div()
            .id(self.id)
            .relative()
            .w_full()
            .max_w(px(420.))
            .rounded(px(24.))
            .border_1()
            .border_color(alpha(theme.border, 0.2))
            .bg(theme.card);
        root.style().refine(&self.style);
        window.with_id(id, |window| {
            let state = window.use_keyed_state("state", cx, |window, cx| {
                State::new(self.from, self.to, window, cx)
            });
            let ids = (state.read(cx).from.clone(), state.read(cx).to.clone());
            let shown: Vec<_> = known.iter().map(|(token, _)| *token).collect();
            let Some((from, to)) = pair(&shown, &ids.0, &ids.1) else {
                return root;
            };
            let on = |token: &Token| {
                let place = known.iter().find(|(known, _)| known.id == token.id);
                place.map_or_else(SharedString::default, |(_, chain)| chain.name.clone())
            };

            let amount = amount::parse(state.read(cx).amount.read(cx).text());
            let now = motion::now(cx);
            let quoting = state.update(cx, |state, _| state.quoting(amount, from, to, now));
            if quoting {
                window.request_animation_frame();
            }
            let deal = Deal {
                from,
                to,
                chains: (on(from), on(to)),
                amount,
                quoting,
            };
            let from_card = field_card(Side::From, &deal, &known, &state, &labels, window, cx);
            let to_card = field_card(Side::To, &deal, &known, &state, &labels, window, cx);
            let [flip_button, flip_face] = flip(&deal, &state, &labels, window, cx);
            root.child(header(&labels, window, cx))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .p_4()
                        .child(from_card)
                        .child(
                            div()
                                .relative()
                                .mt_4()
                                .child(flip_button)
                                .child(to_card)
                                .child(flip_face),
                        )
                        .child(quote_row(&deal, &labels, window, cx))
                        .child(destination(&state, &labels, window, cx))
                        .child(action(&deal, &state, &labels, window, cx)),
                )
                .children(picker::picker(
                    &deal, &chains, &known, &state, &labels, window, cx,
                ))
        })
    }
}
