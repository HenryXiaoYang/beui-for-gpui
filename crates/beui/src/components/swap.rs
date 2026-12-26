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
    /// Heading at the top of the card, "Swap" by default.
    pub title: SharedString,
    /// Name of the gear button for screen readers, "Settings" by default.
    pub settings: SharedString,
    /// Tooltip and name of the button between the fields, "Reverse direction" by default.
    pub reverse: SharedString,
    /// On the large button while the amount is empty or zero, "Enter an amount" by default.
    pub enter_amount: SharedString,
    /// On the large button while the amount is more than the balance, "Insufficient {symbol}" by
    /// default. `{symbol}` is the token to sell.
    pub insufficient: SharedString,
    /// On the large button when the tokens go to another address, "Swap + Send to {address}" by
    /// default.
    pub swap_and_send: SharedString,
    /// On the large button when the swap can go ahead, "Swap {from} → {to}" by default. Both are
    /// symbols.
    pub swap_tokens: SharedString,
    /// On the row that opens the address field, "Send to different address" by default.
    pub send_to_other: SharedString,
    /// Takes the place of [`send_to_other`](Self::send_to_other) once a valid address is typed,
    /// "To: {address}" by default.
    pub send_to: SharedString,
    /// Shown in the empty address field and its name for screen readers, "0x... or name.eth" by
    /// default.
    pub address_placeholder: SharedString,
    /// Name of the button that empties an address field with a wrong address, "Clear address" by
    /// default.
    pub clear_address: SharedString,
    /// Name of what closes the token picker, for screen readers, "Close" by default.
    pub close: SharedString,
    /// Name of the picker for the token to sell, for screen readers, "Select from token" by
    /// default.
    pub select_from_token: SharedString,
    /// Name of the picker for the token to buy, for screen readers, "Select to token" by default.
    pub select_to_token: SharedString,
    /// Shown in the picker's empty search field and its name for screen readers, "Search name or
    /// paste address" by default.
    pub search_placeholder: SharedString,
    /// On the picker's button that shows the tokens of every network, "All" by default.
    pub all_chains: SharedString,
    /// Above the picker's popular tokens, in capitals, "Most popular" by default.
    pub popular: SharedString,
    /// Above the picker's list while something is typed, in capitals, "Results" by default.
    pub results: SharedString,
    /// Above the picker's list while nothing is filtered, in capitals, "Trending" by default.
    pub trending: SharedString,
    /// Above the picker's list while a network is chosen, in capitals, "Tokens" by default.
    pub tokens: SharedString,
    /// Shown and read out when the picker finds nothing, "No tokens found" by default.
    pub empty: SharedString,
    /// Above the amount to sell, in capitals, and the name of its field, "You pay" by default.
    pub you_pay: SharedString,
    /// Above the amount to buy, in capitals, "You get" by default.
    pub you_get: SharedString,
    /// Before the rate below the fields, "Rate" by default.
    pub rate: SharedString,
    /// Before the [`network_fee`](MultiChainSwap::network_fee), "Network fee" by default.
    pub network_fee: SharedString,
    /// Before the [`slippage`](MultiChainSwap::slippage), "Slippage" by default.
    pub slippage: SharedString,
    /// Before the [`eta`](MultiChainSwap::eta), "ETA" by default.
    pub eta: SharedString,
    /// On the button that sells the whole balance, in capitals, "Max" by default.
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

    /// Sets where the bought tokens go, if somewhere else. The address isn't checked here.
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
    /// A card with made-up tokens on well-known networks until it is given others. `id` is unique
    /// among its siblings, as the pair and the amount are kept under it.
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

    /// The fee as shown below the fields, already formatted. "$0.42" by default, which is made up.
    pub fn network_fee(mut self, fee: impl Into<SharedString>) -> Self {
        self.terms.network_fee = fee.into();
        self
    }

    /// The slippage as shown below the fields, already formatted. "0.50%" by default, which is made
    /// up.
    pub fn slippage(mut self, slippage: impl Into<SharedString>) -> Self {
        self.terms.slippage = slippage.into();
        self
    }

    /// How long the swap takes, already formatted. "≈ 24s" by default, which is made up.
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

    /// Called when the large button is pressed, for an amount above zero that a known balance
    /// covers. Without a handler the press does nothing.
    pub fn on_swap(
        mut self,
        handler: impl Fn(&SwapOrder, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_swap = Some(Rc::new(handler));
        self
    }

    /// Called when the button with the gear is pressed. The button is always there, and does
    /// nothing without this.
    pub fn on_settings(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_settings = Some(Rc::new(handler));
        self
    }

    /// Replaces the texts of the card and its picker, which are English by default.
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
