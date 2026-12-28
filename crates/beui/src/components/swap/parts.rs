//! The card's rows.

use super::{
    Chain, OnOrder, OnPress, SwapLabels, SwapOrder, Terms, Token,
    amount::{format, is_address, parse, truncate},
    state::{Side, State},
};
use crate::prelude::*;
use crate::{
    Transform,
    field::field,
    in_sight::in_sight,
    interaction::{PointerTracker, focus_visible},
    overlay,
    reveal::reveal,
    shadow::browser_ring,
    text::tracking,
    tooltip::Tooltip,
};
use gpui::{Bounds, CursorStyle, Div, Entity, ScrollHandle, Stateful};

/// What is being swapped.
pub(super) struct Deal<'a> {
    pub from: &'a Token,
    pub to: &'a Token,
    /// The names of their chains.
    pub chains: (SharedString, SharedString),
    pub amount: f64,
    pub quoting: bool,
}

impl Deal<'_> {
    /// How many of `to` one of `from` buys. One without a price counts as equal.
    fn rate(&self) -> f64 {
        match (self.from.usd, self.to.usd) {
            (Some(from), Some(to)) if from != 0. && to != 0. => from / to,
            _ => 1.,
        }
    }
}

/// A fade of this length is what most of the card's changes are.
const FADE: Transition = Transition::tween(0.14, Ease::OUT);
const OPEN: Transition = Transition::tween(0.22, Ease::OUT);

/// What [`tappable`] has to know about a button.
pub(super) struct Shape {
    pub radius: f32,
    /// It is drawn somewhere else, and so is its focus ring.
    pub unseen: bool,
    pub disabled: bool,
}

impl Shape {
    pub const PILL: Self = Self {
        radius: 9999.,
        unseen: false,
        disabled: false,
    };
    const SQUARE: Self = Self {
        radius: 2.,
        ..Self::PILL
    };
}

/// What the pointer and the keyboard do to a [`tappable`].
pub(super) struct Tap {
    pointer: PointerTracker,
    ringed: bool,
    /// The ring came in this frame.
    arrived: bool,
}

impl Tap {
    /// Scrolls `area` to the button that has just been focused, as a browser does.
    pub fn show_in(&self, area: &ScrollHandle) -> Option<impl IntoElement + use<>> {
        let area = area.clone();
        self.arrived.then(|| {
            let scroll = move |button: Bounds<Pixels>, window: &mut Window, _: &mut App| {
                let view = area.bounds();
                let by = point(
                    scroll_by((button.left(), button.right()), (view.left(), view.right())),
                    scroll_by((button.top(), button.bottom()), (view.top(), view.bottom())),
                );
                if by != point(px(0.), px(0.)) {
                    let max = area.max_offset();
                    let to = area.offset() - by;
                    area.set_offset(point(
                        to.x.clamp(-max.x.max(px(0.)), px(0.)),
                        to.y.clamp(-max.y.max(px(0.)), px(0.)),
                    ));
                    window.request_animation_frame();
                }
            };
            gpui::canvas(scroll, |_, _, _, _| {}).cover()
        })
    }
}

/// How far to scroll for `item` to be in `view`: to its middle if none of it is, and otherwise only
/// until all of it is.
fn scroll_by(item: (Pixels, Pixels), view: (Pixels, Pixels)) -> Pixels {
    let (before, after) = (item.0 - view.0, item.1 - view.1);
    if item.1 <= view.0 || item.0 >= view.1 {
        (before + after) / 2.
    } else if before >= px(0.) && after <= px(0.) {
        px(0.)
    } else if before.abs() < after.abs() {
        before
    } else {
        after
    }
}

impl std::ops::Deref for Tap {
    type Target = PointerTracker;

    fn deref(&self) -> &PointerTracker {
        &self.pointer
    }
}

/// A button without a look of its own, which `label` is read out for.
pub(super) fn tappable(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    shape: Shape,
    window: &mut Window,
    cx: &mut App,
) -> (Tap, Stateful<Div>) {
    let id = id.into();
    let (pointer, focus, ringed, arrived) = window.with_id(id.clone(), |window| {
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx).clone();
        let ringed = focus_visible("ring", &focus, window, cx);
        let last = window.use_keyed_state("was-ringed", cx, |_, _| false);
        let was = last.update(cx, |last, _| std::mem::replace(last, ringed));
        let pointer = pointer("pointer", window, cx);
        (pointer, focus, ringed, ringed && !was)
    });
    let focus = focus.tab_stop(!shape.disabled);
    let button = pointer
        .track(div().id(id))
        .relative()
        .flex()
        .items_center()
        .rounded(px(shape.radius))
        .role(gpui::Role::Button)
        .aria_label(label)
        .when(shape.disabled, |this| this.aria(|node| node.set_disabled()))
        .track_focus(&focus)
        .cursor(if shape.disabled {
            CursorStyle::OperationNotAllowed
        } else {
            CursorStyle::PointingHand
        })
        .when(ringed && !shape.unseen, |this| {
            this.child(browser_ring(px(shape.radius), 0.))
        });
    let tap = Tap {
        pointer,
        ringed,
        arrived,
    };
    (tap, button)
}

/// CSS `active:scale-[0.97]`.
pub(super) fn pressed(pointer: &PointerTracker) -> f32 {
    if pointer.pressed && pointer.hovered {
        0.97
    } else {
        1.
    }
}

pub(super) fn scaled(child: impl IntoElement, scale: f32) -> crate::Effect {
    effect(child).transform(Transform::new().scale(scale))
}

/// Centred in its row, `child` starts a quarter of a pixel off. Chromium rounds that down to the
/// next half and GPUI up, so this moves it onto the half.
fn nudged(child: impl IntoElement) -> Div {
    div().flex_none().mt(px(0.5)).child(child)
}

/// `text-[11px] font-medium uppercase tracking-wider`.
pub(super) fn caption(label: &SharedString) -> Div {
    let label = text(label.to_uppercase()).tracking(tracking::WIDER);
    div().type_ratio(11.).medium().child(label)
}

pub(super) fn tone(chain: &Chain, cx: &App) -> (Hsla, Hsla) {
    let theme = cx.theme();
    chain
        .tone
        .unwrap_or((theme.primary, theme.primary_foreground))
}

/// A token's initials with its chain's color in the corner.
pub(super) fn token_dot(token: &Token, chain: &Chain, size: f32, cx: &App) -> Div {
    let theme = cx.theme();
    let initials: String = token.symbol.chars().take(2).collect();
    div()
        .relative()
        .flex_none()
        .size(px(size))
        .child(
            div()
                .cover()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .border_1()
                .border_color(theme.border)
                .bg(theme.background)
                .type_ratio(11.)
                .semibold()
                .text_color(theme.foreground)
                .child(text(initials).nowrap()),
        )
        .child(
            div()
                .absolute()
                .bottom(px(-2.))
                .right(px(-2.))
                .size(px(size * 0.42))
                .p(px(2.))
                .rounded_full()
                // Not a border, around which the dot's color would show.
                .bg(theme.card)
                .child(div().size_full().rounded_full().bg(tone(chain, cx).0)),
        )
}

/// Turns once a second. It stands still with reduced motion.
fn spinner(size: f32, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let still = motion::reduced_motion(cx);
    let turns = if still {
        0.
    } else {
        motion::elapsed_exact("spinner", (), Some(0.), window, cx).fract() as f32
    };
    let icon = lucide::LOADER_CIRCLE.px(size).rotate(360. * turns);
    in_sight(!still, icon.text_color(cx.theme().muted_foreground))
}

/// `AnimatePresence mode="wait"`: shows `now` once what was there before has faded out. Returns
/// what to show, and how much of it.
fn one_at_a_time<T: Clone + PartialEq + 'static>(
    id: &'static str,
    now: Option<T>,
    window: &mut Window,
    cx: &mut App,
) -> Option<(T, f32)> {
    window.with_id(id, |window| {
        let state = window.use_keyed_state("shown", cx, |_, _| now.clone());
        let shown = state.read(cx).clone();
        let target = |shown: &Option<T>| {
            if shown.is_some() && *shown == now {
                1.
            } else {
                0.
            }
        };
        let progress = animated("progress", target(&shown), FADE, window, cx);
        if progress > 0. || shown == now {
            return shown.map(|shown| (shown, progress));
        }
        state.update(cx, |state, _| *state = now.clone());
        let progress = animated("progress", target(&now), FADE, window, cx);
        now.map(|now| (now, progress))
    })
}

pub(super) fn header(
    on_settings: Option<OnPress>,
    labels: &SwapLabels,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let theme = *cx.theme();
    let (pointer, settings) =
        tappable("settings", labels.settings.clone(), Shape::PILL, window, cx);
    let scale = animated(
        "settings-press",
        pressed(&pointer),
        Transition::CSS,
        window,
        cx,
    );
    div()
        .flex()
        .h_12()
        .items_center()
        .justify_between()
        .border_b_1()
        .border_color(alpha(theme.border, 0.5))
        .px_3()
        .child(
            div()
                .px_2()
                .type_sm()
                .medium()
                .text_color(theme.foreground)
                .child(
                    text(labels.title.clone())
                        .id("title")
                        .tracking(tracking::TIGHT),
                ),
        )
        .child(scaled(
            settings
                .justify_center()
                .size_8()
                .text_color(theme.muted_foreground)
                .when(pointer.hovered, |this| {
                    this.bg(alpha(theme.muted, 0.6))
                        .text_color(theme.foreground)
                })
                .child(lucide::SETTINGS.size_4())
                .when_some(on_settings, |this, on_press| {
                    this.on_click(move |_, window, cx| on_press(window, cx))
                }),
            scale,
        ))
}

/// The box that the fields, the quote and the address are in.
fn panel(cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .rounded(px(16.))
        .border_1()
        .border_color(alpha(theme.border, 0.5))
        .bg(alpha(theme.background, 0.4))
}

pub(super) fn field_card(
    side: Side,
    deal: &Deal,
    known: &[(&Token, &Chain)],
    state: &Entity<State>,
    labels: &SwapLabels,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let pays = side == Side::From;
    let (token, chain_name, label) = if pays {
        (deal.from, &deal.chains.0, &labels.you_pay)
    } else {
        (deal.to, &deal.chains.1, &labels.you_get)
    };
    let id = if pays { "from" } else { "to" };
    let gets = format(deal.amount * deal.rate(), 6);
    // The value is of the amount as shown. beUI trips over its separators, and values 1,000 at $0.
    let shown = if pays {
        deal.amount
    } else {
        parse(&gets.replace(',', ""))
    };
    let value = format(shown * token.usd.unwrap_or(0.), 2);
    window.with_id(id, |window| {
        let figure = div().type_2xl().medium().text_color(theme.foreground);
        let amount = state.read(cx).amount.clone();
        let figure = if pays {
            let digits = std::sync::Arc::new(vec![("tnum".to_owned(), 1)]);
            figure.font_features(gpui::FontFeatures(digits)).child(
                field(&amount)
                    .tracking(tracking::TIGHT)
                    .snug()
                    .aria_label(label.clone())
                    .placeholder_color(alpha(theme.muted_foreground, 0.6)),
            )
        } else {
            let quoting = if deal.quoting { 1. } else { 0. };
            let fade = Transition::tween(0.18, Ease::OUT);
            let dim = animated_from("dim", 0., quoting, fade, window, cx);
            let spinner = presence("quoting", deal.quoting, FADE, FADE, window, cx).map(|here| {
                let from = if motion::reduced_motion(cx) { 1. } else { 0.85 };
                scaled(spinner(16., window, cx), from + (1. - from) * here.progress)
                    .opacity(here.progress)
            });
            figure
                .flex()
                .h_9()
                .items_center()
                .gap_2()
                .child(
                    effect(
                        div().flex_none().child(
                            text(gets)
                                .id("gets")
                                .tracking(tracking::TIGHT)
                                .tabular()
                                .nowrap(),
                        ),
                    )
                    .opacity(1. - 0.45 * dim)
                    .blur(2. * dim),
                )
                .children(spinner)
        };

        let (pointer, button) = tappable("token", token.symbol.clone(), Shape::PILL, window, cx);
        let scale = animated(
            "token-press",
            pressed(&pointer),
            Transition::CSS,
            window,
            cx,
        );
        let chain = known.iter().find(|(known, _)| known.id == token.id);
        let button = button
            .flex_none()
            .h_10()
            .gap_2()
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .pl_1()
            .pr_2p5()
            .type_sm()
            .medium()
            .text_color(theme.foreground)
            .children(chain.map(|(_, chain)| token_dot(token, chain, 28., cx)))
            .child(text(token.symbol.clone()).nowrap())
            .child(
                lucide::CHEVRON_DOWN
                    .size_3p5()
                    .text_color(theme.muted_foreground),
            )
            .on_click({
                let (state, selected) = (state.clone(), token.id.clone());
                move |_, _, cx| {
                    let selected = selected.clone();
                    state.update(cx, |state, cx| state.open_picker(side, selected, cx));
                }
            });

        let balance = token
            .balance
            .filter(|balance| *balance != 0. && !balance.is_nan());
        let max = balance.filter(|balance| pays && *balance > 0. && balance.is_finite());
        let max = max.map(|balance| {
            let (pointer, button) = tappable("max", labels.max.clone(), Shape::PILL, window, cx);
            let color = if pointer.hovered {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let amount = amount.clone();
            button
                .px_2()
                .py_0p5()
                .text_color(color)
                .when(pointer.hovered, |this| this.bg(alpha(theme.muted, 0.6)))
                .child(caption(&labels.max))
                .on_click(move |_, _, cx| {
                    amount.update(cx, |field, cx| {
                        // All its digits. JavaScript would write a small one as 1e-7, which becomes 17
                        // with the next key.
                        field.set_text(balance.to_string(), cx);
                        cx.notify();
                    })
                })
        });
        let focus = gpui::Focusable::focus_handle(amount.read(cx), cx);
        panel(cx)
            .id(id)
            .relative()
            .p_3p5()
            .child(
                caption(label)
                    .id("label")
                    .mb_2()
                    .text_color(theme.muted_foreground)
                    .when(pays, |this| {
                        this.on_click(move |_, window, cx| focus.focus(window, cx))
                    }),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        div().min_w_0().flex_1().child(figure).child(
                            div()
                                .mt_1()
                                .type_ratio(11.)
                                .text_color(theme.muted_foreground)
                                .child(text(format!("≈ ${value}")).id("value").tabular()),
                        ),
                    )
                    .child(nudged(scaled(button, scale))),
            )
            .child(
                div()
                    .mt_2()
                    .flex()
                    .items_center()
                    .justify_between()
                    .type_ratio(11.)
                    .text_color(theme.muted_foreground)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(nudged(lucide::WALLET.size_3()))
                            .child(
                                text(balance.map_or("0.00".into(), |balance| format(balance, 6)))
                                    .id("balance")
                                    .tabular()
                                    .nowrap(),
                            )
                            .child(text(format!("· {chain_name}")).id("chain")),
                    )
                    .children(max),
            )
    })
}

/// The button between the fields, which lies over both but comes between them for Tab. So this gives
/// what can be pressed and what is seen separately, to be put before and after the second field.
pub(super) fn flip(
    deal: &Deal,
    state: &Entity<State>,
    labels: &SwapLabels,
    window: &mut Window,
    cx: &mut App,
) -> [Div; 2] {
    let theme = *cx.theme();
    let shape = Shape {
        unseen: true,
        ..Shape::PILL
    };
    let (pointer, button) = tappable("flip", labels.reverse.clone(), shape, window, cx);
    let (scale, turned) = if motion::reduced_motion(cx) {
        (1., 0.)
    } else {
        let scale = if pointer.pressed { 0.9 } else { 1. };
        (scale, state.read(cx).turned)
    };
    let scale = animated("flip-press", scale, motion::SPRING_LAYOUT, window, cx);
    let turned = animated("flip-turn", turned, motion::SPRING_LAYOUT, window, cx);
    let state = state.clone();
    let (from, to) = (deal.from.id.clone(), deal.to.id.clone());
    let button = button.size_9().on_click(move |_, _, cx| {
        let (from, to) = (from.clone(), to.clone());
        state.update(cx, |state, cx| state.flip(from, to, cx));
    });
    let button = Tooltip::new("flip-tip")
        .label(labels.reverse.clone())
        .side(overlay::Side::Right)
        .child(button);
    let face = div()
        .relative()
        .size_9()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_3()
        .border_color(theme.card)
        .bg(theme.muted)
        .text_color(theme.foreground)
        .child(lucide::ARROW_DOWN_UP.size_3p5());
    let face = div().relative().child(face).when(pointer.ringed, |this| {
        // Its border is thicker than the ring.
        this.child(browser_ring(px(18.), -1.))
    });
    let face = effect(face).transform(Transform::new().scale(scale).rotate(turned));
    [button.into_any_element(), face.into_any_element()].map(|part| {
        div()
            .absolute()
            .top(px(-26.))
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .child(part)
    })
}

pub(super) fn quote_row(
    deal: &Deal,
    terms: &Terms,
    labels: &SwapLabels,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let rate = if deal.quoting {
        div()
            .h(px(16.5))
            .pt(px(3.))
            .child(spinner(12., window, cx))
            .into_any_element()
    } else {
        let (from, to) = (&deal.from.symbol, &deal.to.symbol);
        text(format!("1 {from} ≈ {} {to}", format(deal.rate(), 6)))
            .id("rate")
            .tabular()
            .into_any_element()
    };
    let term = |id: &'static str, value: &SharedString| {
        let value = text(value.clone()).id(id);
        value.tabular().into_any_element()
    };
    let row = |id: &'static str, label: &SharedString, value: AnyElement| {
        let cell = || div().flex_1().min_w_0();
        div()
            .flex()
            .gap_4()
            .child(
                cell()
                    .text_color(theme.muted_foreground)
                    .child(text(label.clone()).id(id)),
            )
            .child(cell().flex().justify_end().text_right().child(value))
    };
    panel(cx)
        .mt(px(18.))
        .flex()
        .flex_col()
        .gap_1p5()
        .px_3p5()
        .py_2p5()
        .type_ratio(11.)
        .text_color(theme.foreground)
        .child(row("rate-name", &labels.rate, rate))
        .child(row(
            "fee-name",
            &labels.network_fee,
            term("fee", &terms.network_fee),
        ))
        .child(row(
            "slippage-name",
            &labels.slippage,
            term("slippage", &terms.slippage),
        ))
        .child(row("eta-name", &labels.eta, term("eta", &terms.eta)))
}

pub(super) fn destination(
    state: &Entity<State>,
    labels: &SwapLabels,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let reduce = motion::reduced_motion(cx);
    let (sending, input) = (state.read(cx).sending, state.read(cx).address.clone());
    let address = input.read(cx).text().to_owned();
    let valid = is_address(&address);

    let turn = if sending && !reduce { 180. } else { 0. };
    let turn = animated(
        "send-turn",
        turn,
        Transition::tween(0.2, Ease::OUT),
        window,
        cx,
    );
    let title = if sending && valid {
        (labels.send_to)
            .replace("{address}", &truncate(&address))
            .into()
    } else {
        labels.send_to_other.clone()
    };
    let (pointer, toggle) = tappable("send", title.clone(), Shape::SQUARE, window, cx);
    let color = if pointer.hovered {
        theme.foreground
    } else {
        theme.muted_foreground
    };
    let toggle = toggle
        .w_full()
        .justify_between()
        .gap_2()
        .px_3p5()
        .py_2p5()
        .type_xs()
        .text_color(color)
        .aria_expanded(sending)
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(lucide::SEND.size_3p5())
                .child(text(title)),
        )
        .child(lucide::CHEVRON_DOWN.size_3p5().rotate(turn))
        .on_click({
            let state = state.clone();
            move |_, window, cx| state.update(cx, |state, cx| state.toggle_sending(window, cx))
        });

    let wrong = !address.is_empty() && !valid;
    let border = if wrong {
        alpha(theme.destructive, 0.4)
    } else {
        theme.border
    };
    let border = animated("address-border", border, Transition::CSS, window, cx);
    let mark = (!address.is_empty()).then_some(valid);
    let mark = one_at_a_time("address-mark", mark, window, cx).map(|(valid, shown)| {
        let icon = if valid {
            let icon = lucide::CHECK.size_3p5().text_color(theme.primary);
            icon.into_any_element()
        } else {
            let label = labels.clear_address.clone();
            let (pointer, clear) = tappable("clear", label, Shape::SQUARE, window, cx);
            let color = if pointer.hovered {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let input = input.clone();
            clear
                .text_color(color)
                .child(lucide::X.size_3p5())
                .on_click(move |_, _, cx| {
                    input.update(cx, |field, cx| {
                        field.set_text("", cx);
                        cx.notify();
                    })
                })
                .into_any_element()
        };
        scaled(div().flex_none().child(icon), 0.7 + 0.3 * shown).opacity(shown)
    });
    input.update(cx, |field, cx| {
        field.set_placeholder(labels.address_placeholder.clone(), cx)
    });
    let opened = presence("send-open", sending, OPEN, OPEN, window, cx);
    let content = div()
        .border_t_1()
        .border_color(alpha(theme.border, 0.5))
        .px_3p5()
        .pb_3()
        .pt_2p5()
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .rounded_full()
                .border_1()
                .border_color(border)
                .px_3()
                .py_2()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .mono()
                        .type_xs()
                        .text_color(theme.foreground)
                        .child(
                            field(&input)
                                .aria_label(labels.address_placeholder.clone())
                                .placeholder_color(alpha(theme.muted_foreground, 0.6)),
                        ),
                )
                .children(mark),
        );
    let content = effect(content).opacity(opened.map_or(0., |opened| opened.progress));
    let (open, transition) = if reduce {
        (opened.is_some(), Transition::NONE)
    } else {
        (sending, OPEN)
    };
    let content = reveal("send-reveal", open, px(0.), transition, content, window, cx);
    let content = effect(div().child(toggle).child(content));
    panel(cx).mt(px(10.)).child(if pointer.ringed {
        content.rounded(px(15.)).clip()
    } else {
        content
    })
}

pub(super) fn action(
    deal: &Deal,
    order: SwapOrder,
    on_swap: Option<OnOrder>,
    labels: &SwapLabels,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let nothing = deal.amount <= 0. || !deal.amount.is_finite();
    let too_much = deal
        .from
        .balance
        .is_some_and(|balance| deal.amount > balance);
    let disabled = nothing || too_much;
    let address = order.address.as_ref().map(|address| truncate(address));
    let label = match address {
        _ if nothing => labels.enter_amount.clone(),
        _ if too_much => labels
            .insufficient
            .replace("{symbol}", &deal.from.symbol)
            .into(),
        Some(address) => labels.swap_and_send.replace("{address}", &address).into(),
        None => labels
            .swap_tokens
            .replace("{from}", &deal.from.symbol)
            .replace("{to}", &deal.to.symbol)
            .into(),
    };

    let (pointer, button) = tappable(
        "swap",
        label.clone(),
        Shape {
            disabled,
            ..Shape::PILL
        },
        window,
        cx,
    );
    let (background, color) = match (disabled, pointer.hovered) {
        (true, _) => (theme.muted, theme.muted_foreground),
        (_, true) => (alpha(theme.primary, 0.9), theme.primary_foreground),
        _ => (theme.primary, theme.primary_foreground),
    };
    let background = animated("swap-background", background, Transition::CSS, window, cx);
    let color = animated("swap-color", color, Transition::CSS, window, cx);
    let press = pointer.pressed && !disabled && !motion::reduced_motion(cx);
    let scale = if press { 0.97 } else { 1. };
    let scale = animated("swap-press", scale, motion::SPRING_PRESS, window, cx);
    let shown = one_at_a_time("swap-label", Some(label.clone()), window, cx);
    scaled(
        button
            .mt(px(18.))
            .h_12()
            .w_full()
            .justify_center()
            .bg(background)
            .type_sm()
            .medium()
            .text_color(color)
            .when_some(on_swap.filter(|_| !disabled), |this, on_swap| {
                this.on_click(move |_, window, cx| on_swap(&order, window, cx))
            })
            .children(shown.map(|(label, shown): (SharedString, f32)| {
                effect(div().child(text(label).nowrap())).opacity(shown)
            })),
        scale,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrolls_only_as_far_as_needed() {
        let by = |from: f32, to: f32| {
            let view = (px(100.), px(200.));
            f32::from(scroll_by((px(from), px(to)), view))
        };
        assert_eq!(by(120., 150.), 0.);
        assert_eq!(by(90., 120.), -10.);
        assert_eq!(by(180., 230.), 30.);
        assert_eq!(by(400., 420.), 260.);
        assert_eq!(by(0., 20.), -140.);
    }
}
