//! Multi-chain Swap.

mod amount;
mod data;
mod parts;
mod picker;
mod state;
#[cfg(test)]
mod tests;

use crate::prelude::*;
use parts::{Deal, action, destination, field_card, flip, header, quote_row};
use state::{Side, State, pair};
use std::rc::Rc;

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

    /// The price of one token in US dollars, for the value and the rate. A token without one is
    /// swapped one to one, as in beUI.
    pub fn usd(mut self, price: f64) -> Self {
        self.usd = Some(price);
        self
    }

    /// Lists it first in the picker while nothing is filtered.
    pub fn trending(mut self, trending: bool) -> Self {
        self.trending = trending;
        self
    }

    /// Lists it in the picker's row of popular tokens, which has room for six.
    pub fn popular(mut self, popular: bool) -> Self {
        self.popular = popular;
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

/// What a [`MultiChainSwap`] is set to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwapOrder {
    /// The id of the token to sell.
    pub from: SharedString,
    /// The id of the token to buy.
    pub to: SharedString,
    /// How much to sell, as typed: digits with at most one point.
    pub amount: SharedString,
    /// Where the bought tokens go, if somewhere else. Only an address that looks right gets here,
    /// and the button says so.
    pub address: Option<SharedString>,
}

impl SwapOrder {
    /// The ids of the tokens to sell and to buy, and how much to sell.
    pub fn new(
        from: impl Into<SharedString>,
        to: impl Into<SharedString>,
        amount: impl Into<SharedString>,
    ) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
            amount: amount.into(),
            address: None,
        }
    }

    pub fn address(mut self, address: impl Into<SharedString>) -> Self {
        self.address = Some(address.into());
        self
    }
}

type OnOrder = Rc<dyn Fn(&SwapOrder, &mut Window, &mut App)>;
type OnPress = Rc<dyn Fn(&mut Window, &mut App)>;

/// What the swap costs and how long it takes, as shown.
struct Terms {
    network_fee: SharedString,
    slippage: SharedString,
    eta: SharedString,
}

/// A card for swapping one token for another, on the same network or across two. Its token
/// buttons open a picker inside the card.
///
/// The rate comes from the tokens' prices. The fee, the slippage and the time are those of beUI's demo
/// until you set them. All numbers shown are `f64`s, as beUI's are, so send the text of the
/// [`SwapOrder`] to an exchange and not something computed from them.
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
///     .default_to("usdc")
///     .network_fee("$1.20")
///     .slippage("0.10%")
///     .eta("≈ 12s")
///     .on_swap(|order, _, _| println!("{order:?}"));
/// ```
#[derive(IntoElement)]
pub struct MultiChainSwap {
    id: ElementId,
    chains: Option<Vec<Chain>>,
    tokens: Option<Vec<Token>>,
    from: SharedString,
    to: SharedString,
    terms: Terms,
    on_change: Option<OnOrder>,
    on_swap: Option<OnOrder>,
    on_settings: Option<OnPress>,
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
            terms: Terms {
                network_fee: "$0.42".into(),
                slippage: "0.50%".into(),
                eta: "≈ 24s".into(),
            },
            on_change: None,
            on_swap: None,
            on_settings: None,
            labels: SwapLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// One of the [`chains`](Self::chains).
    pub fn chain(self, chain: Chain) -> Self {
        self.chains([chain])
    }

    /// The networks that the picker filters by. Some well-known ones by default.
    pub fn chains(mut self, chains: impl IntoIterator<Item = Chain>) -> Self {
        self.chains.get_or_insert_default().extend(chains);
        self
    }

    /// One of the [`tokens`](Self::tokens).
    pub fn token(self, token: Token) -> Self {
        self.tokens([token])
    }

    /// The tokens to pick from. A few with made-up balances by default. One whose chain is unknown
    /// is left out, and without any the card stays empty.
    pub fn tokens(mut self, tokens: impl IntoIterator<Item = Token>) -> Self {
        self.tokens.get_or_insert_default().extend(tokens);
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

    /// Already formatted. "$0.42" by default.
    pub fn network_fee(mut self, fee: impl Into<SharedString>) -> Self {
        self.terms.network_fee = fee.into();
        self
    }

    /// Already formatted. "0.50%" by default.
    pub fn slippage(mut self, slippage: impl Into<SharedString>) -> Self {
        self.terms.slippage = slippage.into();
        self
    }

    /// How long it takes, already formatted. "≈ 24s" by default.
    pub fn eta(mut self, eta: impl Into<SharedString>) -> Self {
        self.terms.eta = eta.into();
        self
    }

    /// Called when the pair, the amount or the address has changed, such as to work out the fee.
    pub fn on_change(
        mut self,
        handler: impl Fn(&SwapOrder, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Called when the large button is pressed, which takes an amount that the balance covers.
    pub fn on_swap(
        mut self,
        handler: impl Fn(&SwapOrder, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_swap = Some(Rc::new(handler));
        self
    }

    /// Called when the button with the gear is pressed.
    pub fn on_settings(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_settings = Some(Rc::new(handler));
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
            let order = state.read(cx).order(from, to, cx);
            let last = state.update(cx, |state, _| state.reported.replace(order.clone()));
            if let Some(on_change) = self
                .on_change
                .filter(|_| last.is_some_and(|last| last != order))
            {
                let order = order.clone();
                window.defer(cx, move |window, cx| on_change(&order, window, cx));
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
            root.child(header(self.on_settings, &labels, window, cx))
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
                        .child(quote_row(&deal, &self.terms, &labels, window, cx))
                        .child(destination(&state, &labels, window, cx))
                        .child(action(&deal, order, self.on_swap, &labels, window, cx)),
                )
                .children(picker::picker(
                    &deal, &chains, &known, &state, &labels, window, cx,
                ))
        })
    }
}
