//! The search that grows out of its icon.

use super::{
    OnText, PADDING, WalletCardLabels,
    accounts::Layers,
    morph::{Face, Rect, entering, travel},
    plain,
};
use crate::{
    field::{Field, FieldEvent, field},
    modal::{inert, trap_focus},
    overlay::overlay,
    prelude::*,
};
use gpui::{Context, Entity, Subscription};
use std::{collections::HashSet, rc::Rc};

/// How long after opening the rows take the pointer.
const ARMED: f32 = 0.26;
/// The height of the bar with the field, and of a row.
const BAR: f32 = 40.;
const ROW: f32 = 32.;
/// The most that is shown of the rows, and the space around them.
const LIST: f32 = 224.;
const LIST_PADDING: f32 = 8.;
/// `motion`'s own transition for `layout`.
const SHIFT: Transition = Transition::tween(0.45, Ease(0.4, 0., 0.1, 1.));

pub(super) struct Search {
    pub placeholder: SharedString,
    pub recent: Vec<SharedString>,
    pub on_change: Option<OnText>,
    pub on_submit: Option<OnText>,
}

struct State {
    open: bool,
    field: Entity<Field>,
    on_change: Option<OnText>,
    on_submit: Option<OnText>,
    _typing: Subscription,
}

impl State {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| Field::new(window, cx));
        let typing = cx.subscribe_in(&field, window, |this, field, event, window, cx| {
            let text = SharedString::from(field.read(cx).text().to_owned());
            let (handler, text) = match event {
                FieldEvent::Change => (this.on_change.clone(), text),
                FieldEvent::Submit if !text.trim().is_empty() => {
                    this.open = false;
                    (this.on_submit.clone(), text.trim().to_owned().into())
                }
                _ => return,
            };
            cx.notify();
            if let Some(handler) = handler {
                // It may do anything, also with this card.
                window.defer(cx, move |window, cx| handler(&text, window, cx));
            }
        });
        Self {
            open: false,
            field,
            on_change: None,
            on_submit: None,
            _typing: typing,
        }
    }
}

/// Those of `recent` that have `query` in them, each once.
fn matching<'a>(recent: &'a [SharedString], query: &str) -> Vec<&'a SharedString> {
    let query = query.trim().to_lowercase();
    let mut seen = HashSet::new();
    recent
        .iter()
        .filter(|term| term.to_lowercase().contains(&query))
        .filter(|term| seen.insert(SharedString::clone(term)))
        .collect()
}

impl Search {
    pub fn render(
        self,
        card: f32,
        // How high the row is that it is in the middle of.
        row_height: f32,
        labels: &WalletCardLabels,
        window: &mut Window,
        cx: &mut App,
    ) -> Layers {
        let theme = *cx.theme();
        window.with_id("search", |window| {
            let state = window.use_keyed_state("state", cx, State::new);
            let (open, input) = state.update(cx, |state, cx| {
                state.on_change = self.on_change.clone();
                state.on_submit = self.on_submit.clone();
                state.field.update(cx, |field, cx| {
                    field.set_placeholder(self.placeholder.clone(), cx)
                });
                (state.open, state.field.clone())
            });
            let trap = trap_focus(open, window, cx);
            let set_open = move |open: bool, cx: &mut App| {
                state.update(cx, |state, cx| {
                    state.open = open;
                    cx.notify();
                })
            };

            let query = input.read(cx).text().to_owned();
            let terms = matching(&self.recent, &query);
            let left = PADDING - 8.;
            let list = if terms.is_empty() {
                108.
            } else {
                (terms.len() as f32 * ROW + 2. * LIST_PADDING).min(LIST)
            };
            let height = 2. + BAR + 1. + list;
            let button_rect: Rect = [
                card - PADDING - 68.,
                PADDING + (row_height - 32.) / 2.,
                32.,
                32.,
            ];
            let panel_rect: Rect = [left, PADDING, card - 2. * left, height];
            let surface = travel(
                open,
                (button_rect, 16.),
                (panel_rect, 24.),
                open.then_some(height),
                window,
                cx,
            );
            // Also while it isn't shown, so that focus can come back to it.
            let hit = plain("button", labels.search.clone(), window, cx);
            let button = (surface.button > 0. || !open).then(|| {
                let hover = pointer("hover", window, cx);
                let hovered = hover.hovered && !open;
                let (background, color) = if hovered {
                    (theme.muted, theme.foreground)
                } else {
                    (alpha(theme.muted, 0.), theme.muted_foreground)
                };
                let background = animated("background", background, Transition::CSS, window, cx);
                let color = animated("color", color, Transition::CSS, window, cx);
                let icon = div()
                    .flex()
                    .size_full()
                    .items_center()
                    .justify_center()
                    .text_color(color)
                    .child(lucide::SEARCH.size_4());
                let face = Face {
                    rect: button_rect,
                    opacity: surface.button,
                    background,
                    border: None,
                    stretched: icon.into_any_element(),
                    apart: gpui::Empty.into_any_element(),
                    leaving: open,
                };
                let open_it = set_open.clone();
                let hit = hit
                    .absolute()
                    .left(px(button_rect[0]))
                    .top(px(button_rect[1]))
                    .size_8()
                    .on_click(move |_, _, cx| open_it(true, cx));
                let button = div()
                    .cover()
                    .child(face.draw(&surface))
                    .child(hover.track(hit));
                inert(button, open).into_any_element()
            });

            let panel_shown = open || (!surface.still && surface.panel > 0.);
            let panel = panel_shown.then(|| {
                let bounds = bounds_tracker("bounds", window, cx);
                let armed = motion::elapsed("armed", open, Some(ARMED), window, cx) >= ARMED
                    || motion::reduced_motion(cx);
                let fade = Transition::tween(0.15, Ease::OUT).delay(0.12);
                let from = if motion::reduced_motion(cx) { 1. } else { 0. };
                let shown = animated_from("input", from, 1., fade, window, cx);
                let bar = div()
                    .flex()
                    .h(px(BAR))
                    .items_center()
                    .gap_2p5()
                    .px_4()
                    .child(lucide::SEARCH.size_4().text_color(theme.muted_foreground))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .type_sm()
                            .text_color(theme.foreground)
                            .child(
                                effect(field(&input).aria_label(labels.search.clone()))
                                    .opacity(shown),
                            ),
                    );
                let results = if terms.is_empty() {
                    let label = if query.trim().is_empty() {
                        &labels.no_recent
                    } else {
                        &labels.no_matches
                    };
                    nothing(label, cx)
                } else {
                    let pick: OnText = {
                        let (field, set_open) = (input.clone(), set_open.clone());
                        let (on_change, on_submit) = (self.on_change, self.on_submit);
                        Rc::new(move |term, window, cx| {
                            field.update(cx, |field, cx| field.set_text(term.to_string(), cx));
                            for handler in [&on_change, &on_submit].into_iter().flatten() {
                                handler(term, window, cx);
                            }
                            set_open(false, cx);
                        })
                    };
                    let rows: Vec<_> = terms
                        .iter()
                        .enumerate()
                        .map(|(at, term)| {
                            window.with_id(SharedString::from(*term), |window| {
                                row(term, at, armed, pick.clone(), window, cx)
                            })
                        })
                        .collect();
                    let rows = div()
                        .relative()
                        .h(px(terms.len() as f32 * ROW))
                        .children(rows);
                    div()
                        .id("list")
                        .max_h(px(LIST))
                        // Rows that move up come from outside a list that has become shorter.
                        .when(list == LIST, |this| this.overflow_y_scroll())
                        .p(px(LIST_PADDING))
                        .child(inert(rows, !armed))
                        .into_any_element()
                };
                let rule = div().h(px(1.)).bg(alpha(theme.border, 0.4));
                let content = div()
                    .id("panel")
                    .track_focus(&trap)
                    .occlude()
                    .relative()
                    .size_full()
                    .p(px(1.))
                    .child(bounds.probe())
                    .child(bar)
                    .child(div().h(px(1.)))
                    .child(results);
                let face = Face {
                    rect: panel_rect,
                    opacity: surface.panel,
                    background: theme.background,
                    border: Some(alpha(theme.border, 0.3)),
                    stretched: div()
                        .px(px(1.))
                        .pt(px(1. + BAR))
                        .child(rule)
                        .into_any_element(),
                    apart: content.into_any_element(),
                    leaving: !open,
                };
                let layer = open.then(|| {
                    overlay("layer", gpui::Empty)
                        .panel(&bounds)
                        .on_dismiss(move |_, _, cx| set_open(false, cx))
                });
                let panel = inert(face.draw(&surface), !open);
                div()
                    .cover()
                    .child(panel)
                    .children(layer)
                    .into_any_element()
            });
            Layers { button, panel }
        })
    }
}

fn nothing(label: &SharedString, cx: &App) -> AnyElement {
    let theme = cx.theme();
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_1()
        .px_4()
        .py_8()
        .child(
            lucide::SEARCH
                .size_5()
                .text_color(alpha(theme.muted_foreground, 0.6)),
        )
        .child(
            div()
                .type_sm()
                .text_color(theme.muted_foreground)
                .child(text(label.clone()).id("nothing").live()),
        )
        .into_any_element()
}

fn row(
    term: &SharedString,
    at: usize,
    armed: bool,
    pick: OnText,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let shift = if motion::reduced_motion(cx) {
        Transition::NONE
    } else {
        SHIFT
    };
    let top = animated("top", at as f32 * ROW, shift, window, cx);
    let pointer = pointer("pointer", window, cx);
    let (background, color) = if armed && pointer.hovered {
        (theme.muted, theme.foreground)
    } else {
        (alpha(theme.muted, 0.), theme.muted_foreground)
    };
    let background = animated("background", background, Transition::CSS, window, cx);
    let color = animated("color", color, Transition::CSS, window, cx);
    let term = term.clone();
    let button = pointer
        .track(plain(term.clone(), term.clone(), window, cx))
        .flex()
        .h(px(ROW))
        .w_full()
        .items_center()
        .gap_2p5()
        .rounded_full()
        .bg(background)
        .px_2()
        .type_sm()
        .text_color(color)
        .child(lucide::ROTATE_CCW_CLOCK.size_4())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(text(term.clone()).truncate()),
        )
        .on_click(move |_, window, cx| pick(&term, window, cx));
    div()
        .absolute()
        .top(px(top))
        .left_0()
        .right_0()
        .child(entering(button, at, window, cx))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_recent_searches() {
        let recent =
            ["vitalik.eth", "Uniswap", "Send to Trading", "Uniswap"].map(SharedString::from);
        let of = |query| matching(&recent, query).len();
        assert_eq!(of(""), 3);
        assert_eq!(of("  "), 3);
        assert_eq!(of(" UNI "), 1);
        assert_eq!(of("t"), 2);
        assert_eq!(of("zz"), 0);
    }
}
