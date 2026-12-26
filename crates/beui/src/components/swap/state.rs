//! What a card remembers: the pair, the amount, and what is open.

use super::{SwapOrder, Token, amount};
use crate::{
    field::{Field, FieldEvent},
    prelude::*,
};
use gpui::{Context, Entity, ScrollHandle, Subscription};

/// How long a new quote takes.
const QUOTING: f64 = 0.45;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    From,
    To,
}

/// The picker as it opened. It stays like that while it leaves.
#[derive(Clone)]
pub(super) struct Picker {
    pub side: Side,
    pub selected: SharedString,
    pub chains: ScrollHandle,
    pub popular: ScrollHandle,
    pub rows: ScrollHandle,
}

pub(super) struct State {
    pub from: SharedString,
    pub to: SharedString,
    pub amount: Entity<Field>,
    /// Degrees that the flip button has turned.
    pub turned: f32,
    quote: Option<(f64, SharedString, SharedString)>,
    quoted_at: f64,
    pub picking: bool,
    pub picker: Option<Picker>,
    pub search: Entity<Field>,
    /// The network the picker shows, or all.
    pub chain: Option<SharedString>,
    pub sending: bool,
    pub address: Entity<Field>,
    /// The order that the app knows of.
    pub reported: Option<SwapOrder>,
    _subscriptions: [Subscription; 3],
}

impl State {
    pub fn new(
        from: SharedString,
        to: SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let amount = cx.new(|cx| Field::new(window, cx).placeholder("0").with_text("1"));
        let search = cx.new(|cx| Field::new(window, cx));
        let address = cx.new(|cx| Field::new(window, cx));
        let subscriptions = [
            clean(&amount, amount::sanitize, cx),
            clean(&address, |text| text.trim().into(), cx),
            cx.observe(&search, |_, _, cx| cx.notify()),
        ];
        Self {
            from,
            to,
            amount,
            turned: 0.,
            quote: None,
            quoted_at: 0.,
            picking: false,
            picker: None,
            search,
            chain: None,
            sending: false,
            address,
            reported: None,
            _subscriptions: subscriptions,
        }
    }

    /// Asks for a new quote when what it depends on has changed. Returns whether one is on its way.
    pub fn quoting(&mut self, amount: f64, from: &Token, to: &Token, now: f64) -> bool {
        let quote = Some((amount, from.id.clone(), to.id.clone()));
        if self.quote != quote {
            self.quote = quote;
            self.quoted_at = now;
        }
        amount != 0. && now - self.quoted_at < QUOTING
    }

    /// What the card says now, where the pair shown is `from` and `to`.
    pub fn order(&self, from: &Token, to: &Token, cx: &App) -> SwapOrder {
        let address = self.address.read(cx).text();
        SwapOrder {
            from: from.id.clone(),
            to: to.id.clone(),
            amount: self.amount.read(cx).text().to_owned().into(),
            address: (self.sending && amount::is_address(address))
                .then(|| address.to_owned().into()),
        }
    }

    pub fn flip(&mut self, from: SharedString, to: SharedString, cx: &mut Context<Self>) {
        self.turned += 180.;
        (self.from, self.to) = (to, from);
        cx.notify();
    }

    pub fn open_picker(&mut self, side: Side, selected: SharedString, cx: &mut Context<Self>) {
        self.picking = true;
        self.picker = Some(Picker {
            side,
            selected,
            chains: ScrollHandle::new(),
            popular: ScrollHandle::new(),
            rows: ScrollHandle::new(),
        });
        self.search.update(cx, |search, cx| search.set_text("", cx));
        cx.notify();
    }

    pub fn close_picker(&mut self, cx: &mut Context<Self>) {
        self.picking = false;
        cx.notify();
    }

    /// Takes `id` for the side being picked, where the pair shown is `from` and `to`.
    pub fn pick(
        &mut self,
        id: SharedString,
        from: SharedString,
        to: SharedString,
        cx: &mut Context<Self>,
    ) {
        let Some(side) = self.picker.as_ref().map(|picker| picker.side) else {
            return;
        };
        if self.picking {
            (self.from, self.to) = picked(side, id, from, to);
            self.close_picker(cx);
        }
    }

    pub fn toggle_sending(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sending = !self.sending;
        if self.sending {
            // An address that is still leaving is not taken back.
            self.address.update(cx, |field, cx| field.set_text("", cx));
            focus_soon(&self.address, window, cx);
        }
        cx.notify();
    }
}

/// Keeps `field` as `clean` leaves it.
fn clean(
    field: &Entity<Field>,
    clean: fn(&str) -> String,
    cx: &mut Context<State>,
) -> Subscription {
    cx.subscribe(field, move |_, field, event, cx| {
        if *event == FieldEvent::Change {
            field.update(cx, |field, cx| {
                let cleaned = clean(field.text());
                if cleaned != field.text() {
                    // A comma that became a point leaves the caret where it is.
                    let caret =
                        (cleaned.len() == field.text().len()).then(|| field.selection().end);
                    field.set_text(cleaned, cx);
                    if let Some(caret) = caret {
                        field.move_to(caret, cx);
                    }
                }
            });
        }
        cx.notify();
    })
}

/// Focuses `field` once it has been painted, and after anything else that opens with it.
fn focus_soon(field: &Entity<Field>, window: &mut Window, cx: &App) {
    let focus = gpui::Focusable::focus_handle(field.read(cx), cx);
    window.on_next_frame(move |window, _| {
        window.on_next_frame(move |window, cx| {
            window.defer(cx, move |window, cx| focus.focus(window, cx));
        });
    });
}

/// The pair after picking `id` for `side`. Picking the other side's token swaps the two.
fn picked(
    side: Side,
    id: SharedString,
    from: SharedString,
    to: SharedString,
) -> (SharedString, SharedString) {
    match side {
        Side::From if id == to => (id, from),
        Side::From => (id, to),
        Side::To if id == from => (to, id),
        Side::To => (from, id),
    }
}

/// The pair to show for the ids `from` and `to`. An id that isn't in `tokens` gives way to the
/// first token that is free.
pub(super) fn pair<'a>(
    tokens: &[&'a Token],
    from: &str,
    to: &str,
) -> Option<(&'a Token, &'a Token)> {
    let find = |id: &str| tokens.iter().copied().find(|token| token.id == id);
    let other = |taken: Option<&Token>| {
        let taken = taken.map(|token| &token.id);
        let mut free = tokens.iter().filter(|token| Some(&token.id) != taken);
        free.next().or(tokens.first()).copied()
    };
    let from = find(from).or_else(|| other(find(to)))?;
    let to = find(to).or_else(|| other(Some(from)))?;
    Some((from, to))
}

/// The tokens the picker lists: those of `chain` whose symbol, name, network or address has
/// `query` in it. Without either, the trending ones lead.
pub(super) fn listed<'a>(
    tokens: &[(&'a Token, &'a super::Chain)],
    chain: Option<&str>,
    query: &str,
) -> Vec<(&'a Token, &'a super::Chain)> {
    let needle = query.trim().to_lowercase();
    let has = |text: &str| text.to_lowercase().contains(&needle);
    let mut list: Vec<_> = tokens
        .iter()
        .copied()
        .filter(|(token, on)| {
            chain.is_none_or(|chain| on.id == chain)
                && (has(&token.symbol)
                    || has(&token.name)
                    || has(&on.name)
                    || token.address.as_ref().is_some_and(|address| has(address)))
        })
        .collect();
    if needle.is_empty() && chain.is_none() {
        list.sort_by_key(|(token, _)| !token.trending);
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::swap::Chain;

    fn token(id: &'static str) -> Token {
        Token::new(id, id, format!("Name of {id}"), "x")
    }

    #[test]
    fn picking_the_other_token_swaps_the_pair() {
        let ids = |side, id: &'static str| {
            let (from, to) = picked(side, id.into(), "a".into(), "b".into());
            format!("{from}{to}")
        };
        assert_eq!(ids(Side::From, "c"), "cb");
        assert_eq!(ids(Side::From, "b"), "ba");
        assert_eq!(ids(Side::From, "a"), "ab");
        assert_eq!(ids(Side::To, "c"), "ac");
        assert_eq!(ids(Side::To, "a"), "ba");
    }

    #[test]
    fn unknown_tokens_give_way() {
        let (a, b) = (token("a"), token("b"));
        let ids = |tokens: &[&Token], from, to| {
            pair(tokens, from, to).map(|(from, to)| format!("{}{}", from.id, to.id))
        };
        assert_eq!(ids(&[&a, &b], "b", "a").as_deref(), Some("ba"));
        assert_eq!(ids(&[&a, &b], "?", "a").as_deref(), Some("ba"));
        assert_eq!(ids(&[&a, &b], "a", "?").as_deref(), Some("ab"));
        assert_eq!(ids(&[&a, &b], "?", "?").as_deref(), Some("ab"));
        assert_eq!(ids(&[&a], "?", "?").as_deref(), Some("aa"));
        assert_eq!(ids(&[], "a", "b"), None);
    }

    #[test]
    fn lists_what_matches() {
        let theme = crate::Theme::light();
        let (chains, tokens) = (
            super::super::data::chains(&theme),
            super::super::data::tokens(),
        );
        let chain = |id: &SharedString| chains.iter().find(|chain: &&Chain| chain.id == *id);
        let all: Vec<_> = tokens
            .iter()
            .filter_map(|token| Some((token, chain(&token.chain)?)))
            .collect();
        let ids = |chain, query| {
            let list = listed(&all, chain, query);
            list.iter()
                .map(|(token, _)| token.id.to_string())
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(None, "").len(), 20);
        assert_eq!(
            ids(None, "")[..5],
            ["eth-link", "eth-aztec", "eth-cfg", "eth-ondo", "eth-eth"]
        );
        assert_eq!(ids(Some("eth"), "")[0], "eth-eth");
        assert_eq!(ids(Some("sol"), " USD "), ["sol-usdc"]);
        assert_eq!(ids(None, "0xCC"), ["eth-cfg"]);
        assert_eq!(ids(None, "avalanche"), ["avax-avax"]);
        assert!(ids(None, "nothing").is_empty());
    }
}
