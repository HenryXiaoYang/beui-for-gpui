//! The sheet to pick a token from, over the card.

use super::{
    Chain, SwapLabels, Token,
    amount::format,
    parts::{Deal, Shape, caption, pressed, scaled, tappable, token_dot, tone},
    state::{Side, State, listed},
};
use crate::{
    Filter,
    field::field,
    modal::{cycle_focus, trap_focus},
    overlay::overlay,
    prelude::*,
};
use gpui::{Corners, Entity, ScrollHandle, relative};

const SCRIM: Transition = Transition::tween(0.2, Ease::OUT);
/// The card's corners inside its border.
const RADIUS: f32 = 23.;

pub(super) fn picker(
    deal: &Deal,
    chains: &[Chain],
    known: &[(&Token, &Chain)],
    state: &Entity<State>,
    labels: &SwapLabels,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    let theme = *cx.theme();
    let reduce = motion::reduced_motion(cx);
    let open = state.read(cx).picking;
    let slide = if reduce {
        Transition::tween(0.18, Ease::OUT)
    } else {
        motion::SPRING_PANEL
    };
    // The first thing in it is the search field.
    let focus = window.with_id("picker", |window| trap_focus(open, window, cx));
    let scrim = presence("scrim", open, SCRIM, SCRIM, window, cx);
    let sheet = presence("sheet", open, slide, slide, window, cx);
    let bounds = bounds_tracker("sheet-bounds", window, cx);
    let height = bounds.get(cx).map_or(px(0.), |bounds| bounds.size.height);
    let (Some(sheet), Some(picker)) = (sheet, state.read(cx).picker.clone()) else {
        return Vec::new();
    };
    let close = {
        let state = state.clone();
        move |_: &mut Window, cx: &mut App| state.update(cx, |state, cx| state.close_picker(cx))
    };

    let backdrop = {
        let close = close.clone();
        effect(
            div()
                .id("scrim")
                .cover()
                .rounded(px(RADIUS))
                .bg(alpha(theme.background, 0.4))
                .occlude()
                .role(gpui::Role::Button)
                .aria_label(labels.close.clone())
                .on_click(move |_, window, cx| close(window, cx)),
        )
        .rounded(px(RADIUS))
        .backdrop(Filter::Blur(8.))
        .opacity(scrim.map_or(0., |scrim| scrim.progress))
    };

    let round = px(16.);
    let corners = Corners {
        top_left: round,
        top_right: round,
        ..Default::default()
    };
    let title = match picker.side {
        Side::From => &labels.select_from_token,
        Side::To => &labels.select_to_token,
    };
    let panel = div()
        .id("sheet")
        .track_focus(&focus)
        .on_key_down({
            let focus = focus.clone();
            move |event, window, cx| cycle_focus(event, &focus, window, cx)
        })
        .role(gpui::Role::Dialog)
        .aria(|node| node.set_modal())
        .aria_label(title.clone())
        .occlude()
        .absolute()
        .left_0()
        .right_0()
        .bottom(if reduce {
            px(0.)
        } else {
            height * (sheet.progress - 1.)
        })
        .max_h(relative(0.92))
        .flex()
        .flex_col()
        .rounded_t(round)
        .border_t_1()
        .border_color(theme.border)
        .bg(theme.card)
        .child(box_shadow(
            corners,
            [shadow(0., 25., 50., -12., alpha(gpui::black(), 0.25))],
        ))
        .child(bounds.probe())
        .child(
            div()
                .flex()
                .justify_center()
                .pb_1()
                .pt_2p5()
                .child(div().h_1().w_9().rounded_full().bg(theme.muted)),
        )
        .child(search_row(state, labels, close.clone(), window, cx))
        .child(chain_row(chains, state, &picker.chains, labels, window, cx))
        .child(rows(deal, known, state, labels, &picker, window, cx));

    let layer = open.then(|| {
        overlay("layer", gpui::Empty)
            .on_dismiss(move |_, window, cx| close(window, cx))
            .into_any_element()
    });
    let sheet = effect(div().cover().child(effect(panel).opacity(sheet.progress)))
        .rounded(px(RADIUS))
        .clip();
    [backdrop.into_any_element(), sheet.into_any_element()]
        .into_iter()
        .chain(layer)
        .collect()
}

fn search_row(
    state: &Entity<State>,
    labels: &SwapLabels,
    close: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let theme = *cx.theme();
    let search = state.read(cx).search.clone();
    search.update(cx, |field, cx| {
        field.set_placeholder(labels.search_placeholder.clone(), cx)
    });
    let label = labels.close.clone();
    let (pointer, button) = tappable("close", label, Shape::PILL, window, cx);
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .border_b_1()
        .border_color(theme.border)
        .px_4()
        .pb_3()
        .child(lucide::SEARCH.size_4().text_color(theme.muted_foreground))
        .child(
            div()
                .w_full()
                .min_w_0()
                .type_sm()
                .text_color(theme.foreground)
                .child(
                    field(&search)
                        .aria_label(labels.search_placeholder.clone())
                        .placeholder_color(alpha(theme.muted_foreground, 0.7)),
                ),
        )
        .child(
            button
                .h_7()
                .w_7()
                .justify_center()
                .text_color(theme.muted_foreground)
                .when(pointer.hovered, |this| {
                    this.bg(alpha(theme.muted, 0.6))
                        .text_color(theme.foreground)
                })
                .child(lucide::X.size_3p5())
                .on_click(move |_, window, cx| close(window, cx)),
        )
}

fn chain_row(
    chains: &[Chain],
    state: &Entity<State>,
    scroll: &ScrollHandle,
    labels: &SwapLabels,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let chosen = state.read(cx).chain.clone();
    let mut chip = |chain: Option<&Chain>| {
        let id = chain.map(|chain| chain.id.clone());
        let active = id == chosen;
        let name = chain
            .map_or(&labels.all_chains, |chain| &chain.name)
            .clone();
        window.with_id(("chip", id.is_some() as usize), |window| {
            let key = id.clone().unwrap_or_default();
            let (pointer, button) = tappable(key.clone(), name.clone(), Shape::PILL, window, cx);
            let (background, border) = if active {
                (alpha(theme.muted, 0.6), alpha(theme.primary, 0.2))
            } else {
                let border = if pointer.hovered {
                    theme.border
                } else {
                    alpha(theme.border, 0.6)
                };
                (alpha(theme.background, 0.4), border)
            };
            let (background, border) = window.with_id(key, |window| {
                (
                    animated("background", background, Transition::CSS, window, cx),
                    animated("border", border, Transition::CSS, window, cx),
                )
            });
            let mark = match chain {
                Some(chain) => {
                    let (background, color) = tone(chain, cx);
                    div()
                        .size_5()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .type_ratio(11.)
                        .semibold()
                        .bg(background)
                        .text_color(color)
                        .child(text(chain.symbol.clone()).nowrap())
                }
                None => div().type_xs().medium().child(text(name).nowrap()),
            };
            let state = state.clone();
            let button = button
                .h_9()
                .justify_center()
                .border_1()
                .border_color(border)
                .bg(background)
                .text_color(theme.foreground)
                .map(|this| {
                    if chain.is_some() {
                        this.w_9()
                    } else {
                        this.px_3()
                    }
                })
                .aria_toggled(if active {
                    gpui::Toggled::True
                } else {
                    gpui::Toggled::False
                })
                .child(mark)
                .children(pointer.show_in(scroll))
                .on_click(move |_, _, cx| {
                    state.update(cx, |state, cx| {
                        state.chain = id.clone();
                        cx.notify();
                    })
                });
            div().flex_none().child(scaled(button, pressed(&pointer)))
        })
    };
    let all = chip(None);
    let chips: Vec<_> = chains.iter().map(|chain| chip(Some(chain))).collect();
    div()
        .id("chains")
        // It gives way to the list in a full sheet, as anything that scrolls does in CSS.
        .min_h_0()
        .flex()
        .items_center()
        .gap_1p5()
        .overflow_x_scroll()
        .restrict_scroll_to_axis()
        .track_scroll(scroll)
        .border_b_1()
        .border_color(theme.border)
        .px_3()
        .py_5()
        .child(all)
        .children(chips)
}

/// The height of a token's row with the gap to the next one.
const ROW: f32 = 54.5;

/// The first and the last but one of `count` rows to draw, for a view of `height` that has been
/// scrolled by `scrolled`. What is above the rows takes up to three of them.
fn drawn(count: usize, scrolled: f32, height: f32) -> (usize, usize) {
    let shown = (height / ROW).ceil() as usize + 14;
    let first = ((scrolled / ROW) as usize).saturating_sub(7);
    let first = first.min(count.saturating_sub(shown));
    (first, (first + shown).min(count))
}

fn rows(
    deal: &Deal,
    known: &[(&Token, &Chain)],
    state: &Entity<State>,
    labels: &SwapLabels,
    picker: &super::state::Picker,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let (query, chain) = {
        let state = state.read(cx);
        (state.search.read(cx).text().to_owned(), state.chain.clone())
    };
    let pick = |id: &SharedString| {
        let (state, id) = (state.clone(), id.clone());
        let (from, to) = (deal.from.id.clone(), deal.to.id.clone());
        move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
            let (id, from, to) = (id.clone(), from.clone(), to.clone());
            state.update(cx, |state, cx| state.pick(id, from, to, cx));
        }
    };
    let muted = |label| caption(label).px_1().text_color(theme.muted_foreground);

    let whole = query.is_empty() && chain.is_none();
    let popular = whole.then(|| {
        let popular = known.iter().filter(|(token, _)| token.popular).take(6);
        let buttons: Vec<_> = window.with_id("popular", |window| {
            popular
                .map(|(token, chain)| {
                    window.with_id(token.id.clone(), |window| {
                        let label = token.symbol.clone();
                        let (pointer, button) = tappable("button", label, Shape::PILL, window, cx);
                        let scale =
                            animated("press", pressed(&pointer), Transition::CSS, window, cx);
                        let button = button
                            .gap_2()
                            .border_1()
                            .border_color(theme.border)
                            .bg(alpha(theme.background, 0.5))
                            .py_1()
                            .pl_1()
                            .pr_3()
                            .type_sm()
                            .medium()
                            .text_color(theme.foreground)
                            .child(token_dot(token, chain, 22., cx))
                            .child(text(token.symbol.clone()).nowrap())
                            .children(pointer.show_in(&picker.popular))
                            .children(pointer.show_in(&picker.rows))
                            .on_click(pick(&token.id));
                        div()
                            .id(token.id.clone())
                            .flex_none()
                            .child(scaled(button, scale))
                    })
                })
                .collect()
        });
        div().child(muted(&labels.popular).pb_2()).child(
            div()
                .id("popular")
                .flex()
                .items_center()
                .gap_1p5()
                .overflow_x_scroll()
                .restrict_scroll_to_axis()
                .track_scroll(&picker.popular)
                .pb_3()
                .children(buttons),
        )
    });

    let heading = match &chain {
        _ if !query.is_empty() => &labels.results,
        None => &labels.trending,
        Some(_) => &labels.tokens,
    };
    let list = listed(known, chain.as_deref(), &query);
    let empty = list.is_empty().then(|| {
        div()
            .py_8()
            .flex()
            .justify_center()
            .type_xs()
            .text_color(theme.muted_foreground)
            .child(text(labels.empty.clone()).id("empty").live())
    });
    let count = list.len();
    let view = picker.rows.bounds().size.height.max(px(400.));
    let (first, last) = drawn(count, -f32::from(picker.rows.offset().y), view.into());
    let space = |rows: usize| (rows > 0).then(|| div().flex_none().h(px(rows as f32 * ROW - 2.)));
    let list: Vec<_> = window.with_id("rows", |window| {
        list[first..last]
            .iter()
            .copied()
            .map(|(token, chain)| {
                window.with_id(token.id.clone(), |window| {
                    let detail = match (&token.address, token.balance) {
                        (Some(address), _) => address.clone(),
                        (None, Some(balance)) if balance != 0. && !balance.is_nan() => {
                            format(balance, 6).into()
                        }
                        _ => SharedString::default(),
                    };
                    let place = format!("{} · {}", token.symbol, chain.name);
                    let label = format!("{} {place} {detail}", token.name);
                    let (pointer, button) = tappable("button", label, Shape::PILL, window, cx);
                    let active = token.id == picker.selected;
                    let lit = if active || pointer.hovered { 0.6 } else { 0. };
                    let background = alpha(theme.muted, lit);
                    let background =
                        animated("background", background, Transition::CSS, window, cx);
                    let small = || div().type_ratio(11.).text_color(theme.muted_foreground);
                    let button = button
                        .w_full()
                        .justify_between()
                        .bg(background)
                        .px_3()
                        .py_2()
                        .aria_selected(active)
                        .child(
                            div()
                                .flex()
                                .min_w_0()
                                .items_center()
                                .gap_2p5()
                                .child(token_dot(token, chain, 32., cx))
                                .child(
                                    div()
                                        .flex()
                                        .min_w_0()
                                        .flex_col()
                                        .child(
                                            div()
                                                .type_sm()
                                                .medium()
                                                .text_color(theme.foreground)
                                                .child(text(token.name.clone()).truncate()),
                                        )
                                        .child(small().child(text(place).truncate())),
                                ),
                        )
                        .child(small().flex_none().child(text(detail).tabular().nowrap()))
                        .children(pointer.show_in(&picker.rows))
                        .on_click(pick(&token.id));
                    div()
                        .id(token.id.clone())
                        .child(scaled(button, pressed(&pointer)))
                })
            })
            .collect()
    });
    div()
        .id("tokens")
        .flex_auto()
        .min_h_0()
        .overflow_y_scroll()
        .track_scroll(&picker.rows)
        .px_3()
        .pb_4()
        .pt_3()
        .children(popular)
        .child(muted(heading).pb(px(6.)))
        .child(
            div()
                .id("rows")
                .flex()
                .flex_col()
                .gap_0p5()
                .children(empty)
                .children(space(first))
                .children(list)
                .children(space(count - last)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_the_rows_in_view() {
        assert_eq!(drawn(0, 0., 400.), (0, 0));
        assert_eq!(drawn(20, 300., 400.), (0, 20));
        assert_eq!(drawn(5000, 0., 400.), (0, 22));
        assert_eq!(drawn(5000, 54.5 * 100., 400.), (93, 115));
        // Before the list knows that it has become shorter.
        assert_eq!(drawn(30, 54.5 * 1000., 400.), (8, 30));
    }
}
