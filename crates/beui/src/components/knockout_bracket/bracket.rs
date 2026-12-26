use super::{Match, MatchSide, Round, Team, Winner, fill};
use crate::{
    aria::announcement,
    interaction::focus_visible,
    overlay::Side,
    prelude::*,
    tooltip::Tooltip,
    vector::{Placement, Stroke, SvgPath, SvgPathBuilder, drawing},
};
use gpui::{FocusHandle, ObjectFit, Role};
use std::{cell::Cell, rc::Rc};

const CARD_W: f32 = 250.;
const CARD_H: f32 = 124.;
const GAP_X: f32 = 40.;
/// From the top of a card to the top of the next one.
const ROW: f32 = CARD_H + 20.;
const VISIBLE_COLS: usize = 3;
/// The bend of a connector. Its stem takes the other half of the gap.
const POCKET: f32 = 20.;
const HEADER_H: f32 = 44.;
const PAD_X: f32 = 8.;
const PAD_Y: f32 = 12.;

const REFLOW: Transition = Transition::spring(260., 32., 0.9);
const REFLOW_OPACITY: Transition = Transition::tween(0.28, Ease::OUT);

/// The bracket's texts, for translation. The parts in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct KnockoutBracketLabels {
    /// Name of the bracket for screen readers, "Tournament bracket" by default.
    pub label: SharedString,
    /// Tooltip and name of the button that pages back, "Previous round" by default.
    pub previous_round: SharedString,
    /// Tooltip and name of the button that pages on, "Next round" by default.
    pub next_round: SharedString,
    /// Read out by screen readers after paging, "Showing {rounds}" by default. `{rounds}` is a list
    /// with an English "and".
    pub showing: SharedString,
    /// Heading of the match for third place, "Third place play-off" by default.
    pub third_place: SharedString,
    /// Shown in place of a team that isn't known yet, "TBD" by default.
    pub tbd: SharedString,
    /// Badge of a finished match that has none of its own, "FT" by default.
    pub full_time: SharedString,
    /// Badge of a finished match that went to penalties, "FT (P)" by default.
    pub full_time_penalties: SharedString,
    /// How a screen reader reads out one side of a match, "{team} {score}" by default.
    pub side_score: SharedString,
    /// How a screen reader reads out a side with penalties, "{team} {score} ({penalties} on
    /// penalties)" by default.
    pub side_score_penalties: SharedString,
    /// How a screen reader reads out a finished match, "{round}: {home}, {away}" by default.
    pub match_result: SharedString,
    /// How a screen reader reads out a match that isn't over, "{round}: {home} versus {away}" by
    /// default.
    pub match_versus: SharedString,
    /// Ends what a screen reader reads out for a match with a winner, "{team} won" by default.
    pub winner: SharedString,
}

impl Default for KnockoutBracketLabels {
    fn default() -> Self {
        Self {
            label: "Tournament bracket".into(),
            previous_round: "Previous round".into(),
            next_round: "Next round".into(),
            showing: "Showing {rounds}".into(),
            third_place: "Third place play-off".into(),
            tbd: "TBD".into(),
            full_time: "FT".into(),
            full_time_penalties: "FT (P)".into(),
            side_score: "{team} {score}".into(),
            side_score_penalties: "{team} {score} ({penalties} on penalties)".into(),
            match_result: "{round}: {home}, {away}".into(),
            match_versus: "{round}: {home} versus {away}".into(),
            winner: "{team} won".into(),
        }
    }
}

impl KnockoutBracketLabels {
    fn side(&self, side: &MatchSide) -> String {
        let team = side.name(&self.tbd);
        let Some(score) = side.score else {
            return team.to_string();
        };
        let score = score.to_string();
        match side.penalties {
            Some(penalties) => fill(
                &self.side_score_penalties,
                &[
                    ("team", team),
                    ("score", &score),
                    ("penalties", &penalties.to_string()),
                ],
            ),
            None => fill(&self.side_score, &[("team", team), ("score", &score)]),
        }
    }

    /// A whole card in words, for screen readers.
    fn game(&self, round: &str, game: &Match) -> String {
        let finished = game.finished();
        let template = if finished {
            &self.match_result
        } else {
            &self.match_versus
        };
        let (home, away) = (self.side(&game.home), self.side(&game.away));
        let mut label = fill(
            template,
            &[("round", round), ("home", &home), ("away", &away)],
        );
        let schedule = [&game.date, &game.time];
        for part in schedule.into_iter().flatten().filter(|_| !finished) {
            label += &format!(", {part}");
        }
        if let Some(team) = game.winning_team() {
            label += &format!(", {}", fill(&self.winner, &[("team", &team.name)]));
        }
        label
    }
}

/// A knockout tournament as columns of cards, three rounds at a time. Paging on moves the cards
/// closer together around the rounds that are left. It scrolls sideways where it has no room for
/// its 846 pixels.
///
/// ```
/// # use beui::{prelude::*, knockout_bracket::{KnockoutBracket, Match, MatchSide, Round, Team, Winner}};
/// let side = |name, score| MatchSide::new(Team::new(name)).score(score);
/// KnockoutBracket::new("cup").rounds([
///     Round::new("Semi-finals", [
///         Match::new("sf-1", side("Cloud9", 2), side("T1", 1)).winner(Winner::Home).badge("BO3"),
///         Match::new("sf-2", side("G2", 0), side("Fnatic", 2)).winner(Winner::Away).badge("BO3"),
///     ]),
///     Round::new("Final", [Match::new("f", MatchSide::tbd(), MatchSide::tbd()).date("Sat, 14 Mar")]),
/// ]);
/// ```
#[derive(IntoElement)]
pub struct KnockoutBracket {
    id: ElementId,
    rounds: Vec<Round>,
    initial_round: usize,
    third_place: Option<Match>,
    third_place_label: Option<SharedString>,
    labels: KnockoutBracketLabels,
    style: StyleRefinement,
}

impl KnockoutBracket {
    /// `id` is unique among its siblings: the round it is paged to is kept under it. Draws nothing
    /// without [`rounds`](Self::rounds).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            rounds: Vec::new(),
            initial_round: 1,
            third_place: None,
            third_place_label: None,
            labels: KnockoutBracketLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Adds one round, after those there are. Start with the widest.
    pub fn round(self, round: Round) -> Self {
        self.rounds([round])
    }

    /// The whole draw, the widest round first. Each round has half the matches of the one before
    /// it, and the winners of a round's matches `2k` and `2k + 1` meet in match `k` of the next.
    pub fn rounds(mut self, rounds: impl IntoIterator<Item = Round>) -> Self {
        self.rounds.extend(rounds);
        self
    }

    /// The index of the round in the first column at first: 1 by default, or the last one that
    /// has a round after it.
    pub fn initial_round(mut self, round: usize) -> Self {
        self.initial_round = round;
        self
    }

    /// The play-off between the losers of the semi-finals, which goes below the bracket.
    pub fn third_place(mut self, game: Match) -> Self {
        self.third_place = Some(game);
        self
    }

    /// The heading of the [`third_place`](Self::third_place) match, in place of the one in
    /// [`labels`](Self::labels).
    pub fn third_place_label(mut self, label: impl Into<SharedString>) -> Self {
        self.third_place_label = Some(label.into());
        self
    }

    /// Replaces the bracket's own texts, which are in English by default.
    pub fn labels(mut self, labels: KnockoutBracketLabels) -> Self {
        self.labels = labels;
        self
    }
}

/// Styles the scrolling container.
impl Styled for KnockoutBracket {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn col_x(round: usize, page: usize) -> f32 {
    PAD_X + (round as f32 - page as f32) * (CARD_W + GAP_X)
}

/// Where the middle of each card is, by round, when `counts` matches are shown from `page` on.
fn centers(counts: &[usize], page: usize) -> Vec<Vec<f32>> {
    let mut centers = vec![Vec::new(); counts.len()];
    let first = PAD_Y + CARD_H / 2.;
    let Some(&base) = counts.get(page) else {
        return centers;
    };
    centers[page] = (0..base).map(|at| first + at as f32 * ROW).collect();
    for round in page + 1..counts.len() {
        let mut row = Vec::with_capacity(counts[round]);
        for at in 0..counts[round] {
            let feeder = |at: usize| centers[round - 1].get(at).copied();
            row.push(match feeder(2 * at) {
                Some(top) => (top + feeder(2 * at + 1).unwrap_or(top)) / 2.,
                // More matches than the last round leads to are stacked below.
                None => row.last().map_or(first, |last| last + ROW),
            });
        }
        centers[round] = row;
    }
    // Earlier rounds keep the spread they are paged back to with.
    for round in (0..page).rev() {
        let half = ROW / 2f32.powi((page - round + 1) as i32);
        centers[round] = (0..counts[round])
            .map(|at| {
                let parent = centers[round + 1].get(at / 2).copied().unwrap_or(PAD_Y);
                parent + if at % 2 == 0 { -half } else { half }
            })
            .collect();
    }
    centers
}

/// "A", "A and B" or "A, B, and C".
fn listed(names: &[SharedString]) -> String {
    match names {
        [] => String::new(),
        [one] => one.to_string(),
        [one, two] => format!("{one} and {two}"),
        [first @ .., last] => format!("{}, and {last}", first.join(", ")),
    }
}

impl RenderOnce for KnockoutBracket {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = div()
            .id(self.id.clone())
            .w_full()
            .overflow_x_scroll()
            .restrict_scroll_to_axis();
        root.style().refine(&self.style);
        if self.rounds.is_empty() {
            return root;
        }
        let theme = *cx.theme();
        let (rounds, labels) = (&self.rounds, &self.labels);
        let cols = VISIBLE_COLS.min(rounds.len());
        let max_page = rounds.len() - rounds.len().min(2);
        let reduce = motion::reduced_motion(cx);
        let ways = if reduce {
            (Transition::NONE, Transition::NONE)
        } else {
            (REFLOW, REFLOW_OPACITY)
        };
        let width = cols as f32 * CARD_W + (cols - 1) as f32 * GAP_X + 2. * PAD_X;

        let section = window.with_id(self.id, |window| {
            let state = window.use_keyed_state("page", cx, |_, _| self.initial_round);
            let page = (*state.read(cx)).min(max_page);
            let shown = page..(page + cols).min(rounds.len());
            let counts: Vec<_> = rounds.iter().map(|round| round.matches.len()).collect();
            let centers = centers(&counts, page);

            let mut titles = Vec::new();
            let mut wires = Vec::new();
            let mut columns = Vec::new();
            for (at, round) in rounds.iter().enumerate() {
                let visible = shown.contains(&at);
                window.with_id(("round", at), |window| {
                    let x = animated("x", col_x(at, page), ways.0, window, cx);
                    let opacity = if visible { 1. } else { 0. };
                    let opacity = animated("opacity", opacity, ways.1, window, cx);
                    titles.push(
                        effect(
                            div()
                                .absolute()
                                .left(px(x))
                                .top_0()
                                .w(px(CARD_W))
                                .h_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(text(round.name.clone())),
                        )
                        .opacity(opacity),
                    );
                    if at > 0 {
                        let linked = visible && shown.contains(&(at - 1));
                        let x = col_x(at - 1, page) + CARD_W;
                        let (rows, feeders) = (&centers[at], &centers[at - 1]);
                        wires.push(connectors(x, linked, rows, feeders, ways, window, cx));
                    }
                    let cards = round.matches.iter().zip(&centers[at]);
                    let cards: Vec<_> = cards
                        .map(|(game, center)| {
                            let id = game.id.clone();
                            let top = center - CARD_H / 2.;
                            let y = animated(id.clone(), top, ways.0, window, cx);
                            card(game, labels, cx)
                                .id(id)
                                .absolute()
                                .left(px(x))
                                .top(px(y))
                                .when(visible, |this| {
                                    this.role(Role::ListItem)
                                        .aria_label(labels.game(&round.name, game))
                                })
                        })
                        .collect();
                    let column = div()
                        .id(("round", at))
                        .cover()
                        .when(visible, |this| {
                            this.role(Role::List).aria_label(round.name.clone())
                        })
                        // Laid out all the same, so its flags are loaded when it comes in.
                        .when(opacity == 0., |this| this.invisible())
                        .children(cards);
                    columns.push(effect(column).opacity(opacity));
                });
            }

            let lowest = centers[shown.clone()].iter().flatten().copied();
            let lowest = lowest.fold(PAD_Y + CARD_H / 2., f32::max);
            let height = lowest + CARD_H / 2. + PAD_Y;
            let height = animated("height", height, ways.0, window, cx);

            // Also of the one that isn't shown.
            let focus = ["back-focus", "next-focus"].map(|id| {
                let focus = window.use_keyed_state(id, cx, |_, cx| cx.focus_handle());
                focus.read(cx).clone().tab_stop(true)
            });
            let mut pager = |back: bool| {
                let (id, icon, label, to) = if back {
                    let to = page.checked_sub(1)?;
                    ("back", lucide::CHEVRON_LEFT, &labels.previous_round, to)
                } else {
                    let to = (page < max_page).then_some(page + 1)?;
                    ("next", lucide::CHEVRON_RIGHT, &labels.next_round, to)
                };
                let state = state.clone();
                let [own, other] = if back { [0, 1] } else { [1, 0] }.map(|at| focus[at].clone());
                let last = to == 0 || to == max_page;
                let button = chevron(id, &own, icon, label, window, cx);
                let button = button.on_click(move |_, window, cx| {
                    state.update(cx, |page, cx| {
                        *page = to;
                        cx.notify();
                    });
                    // This button goes away. In beUI that loses the focus.
                    if last && own.is_focused(window) {
                        let other = other.clone();
                        window.on_next_frame(move |window, cx| other.focus(window, cx));
                    }
                });
                let side = if back { Side::Right } else { Side::Left };
                let tip = Tooltip::new((id, 0usize)).label(label.clone()).side(side);
                let place = div().absolute().top_0().map(|this| {
                    if back {
                        this.left(px(PAD_X))
                    } else {
                        this.right(px(PAD_X))
                    }
                });
                Some(place.child(tip.child(button)))
            };
            let (back, next) = (pager(true), pager(false));

            let names: Vec<_> = rounds[shown]
                .iter()
                .map(|round| round.name.clone())
                .collect();
            let status = fill(&labels.showing, &[("rounds", &listed(&names))]);
            let header = div()
                .relative()
                .h(px(HEADER_H))
                .child(
                    div()
                        .cover()
                        .overflow_hidden()
                        .type_sm()
                        .medium()
                        .text_color(theme.foreground)
                        .children(titles),
                )
                .children(back)
                .children(next);
            let stage = div()
                .relative()
                .w(px(width))
                .h(px(height))
                .overflow_hidden()
                .children(wires)
                .children(columns);
            let third = self.third_place.as_ref().map(|game| {
                let label = self.third_place_label.as_ref();
                let label = label.unwrap_or(&labels.third_place).clone();
                div()
                    .id("third")
                    .role(Role::List)
                    .aria_label(label.clone())
                    .mt_8()
                    .border_t_1()
                    .border_color(theme.border)
                    .pt_6()
                    .pl(px(PAD_X))
                    .child(
                        div()
                            .mb_2()
                            .type_sm()
                            .text_color(alpha(theme.muted_foreground, 0.7))
                            .child(text(label.clone())),
                    )
                    .child(
                        card(game, labels, cx)
                            .id("third-place")
                            .role(Role::ListItem)
                            .aria_label(labels.game(&label, game)),
                    )
            });
            div()
                .id("section")
                .role(Role::Section)
                .aria_label(labels.label.clone())
                .relative()
                .mx_auto()
                .w(px(width))
                .child(announcement("status", status))
                .child(header)
                .child(stage)
                .children(third)
        });
        root.child(section)
    }
}

/// The lines into the round whose cards are at `rows` from the one with `feeders`, which ends at
/// `x`. Those that are leaving fade where they will be next.
fn connectors(
    x: f32,
    visible: bool,
    rows: &[f32],
    feeders: &[f32],
    (glide, fade): (Transition, Transition),
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let border = cx.theme().border;
    let glide = if visible { glide } else { Transition::NONE };
    let opacity = if visible { 1. } else { 0. };
    let opacity = animated("wires", opacity, fade, window, cx);
    let x = animated("wires-x", x, glide, window, cx);
    let wires: Vec<_> = rows
        .iter()
        .enumerate()
        .map(|(at, row)| {
            let top = feeders.get(2 * at).copied().unwrap_or(*row);
            let bottom = feeders.get(2 * at + 1).copied().unwrap_or(top);
            // Two lines at least.
            let target = [top, (bottom - top).max(2.)];
            let [y, height] = animated(("wire", at), target, glide, window, cx);
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .child(
                    drawing(move |bounds, window, _| {
                        let at = Placement::at(bounds.origin, 1.);
                        pocket(height).stroke(Stroke::new(1.), at, border, window);
                    })
                    .size_0(),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(POCKET - 1.))
                        .top(px(height / 2.))
                        .w(px(GAP_X - POCKET))
                        .h(px(1.))
                        .bg(border),
                )
        })
        .collect();
    effect(div().cover().children(wires)).opacity(opacity)
}

/// The middle of a border on the top, the right and the bottom of a box. GPUI's own would have
/// smaller corners, as it allows no more than half of the box's width.
fn pocket(height: f32) -> SvgPath {
    let radius = 12f32.min(height / 2.) - 0.5;
    let (right, bottom) = (POCKET - 0.5, height - 0.5);
    SvgPathBuilder::default()
        .move_to(0., 0.5)
        .line_to(right - radius, 0.5)
        .arc_to(radius, radius, false, true, [right, 0.5 + radius])
        .line_to(right, bottom - radius)
        .arc_to(radius, radius, false, true, [right - radius, bottom])
        .line_to(0., bottom)
        .build()
}

fn chevron(
    id: &'static str,
    focus: &FocusHandle,
    icon: Icon,
    label: &SharedString,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Stateful<gpui::Div> {
    let theme = *cx.theme();
    window.with_id(id, |window| {
        let pointer = pointer("pointer", window, cx);
        let ringed = focus_visible("ring", focus, window, cx);
        let (background, color) = if pointer.hovered {
            (alpha(theme.foreground, 0.1), theme.foreground)
        } else {
            (alpha(theme.foreground, 0.), theme.muted_foreground)
        };
        let background = animated("background", background, Transition::CSS, window, cx);
        let color = animated("color", color, Transition::CSS, window, cx);
        pointer
            .track(div().id(id))
            .track_focus(focus)
            .role(Role::Button)
            .aria_label(label.clone())
            .cursor_pointer()
            .size_11()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .relative()
                    .size_9()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(background)
                    .text_color(color)
                    .when(ringed, |this| {
                        this.child(box_shadow(px(18.), [ring(2., theme.ring)]))
                    })
                    .child(icon.size_5()),
            )
    })
}

fn card(game: &Match, labels: &KnockoutBracketLabels, cx: &App) -> gpui::Div {
    let theme = *cx.theme();
    let shootout = game.home.penalties.is_some() || game.away.penalties.is_some();
    let badge = game.badge.clone().or_else(|| {
        game.finished().then(|| {
            if shootout {
                labels.full_time_penalties.clone()
            } else {
                labels.full_time.clone()
            }
        })
    });
    let schedule: Vec<_> = [&game.date, &game.time].into_iter().flatten().collect();
    let schedule: Vec<&str> = schedule.iter().map(|part| part.as_ref()).collect();
    let winner = game.winner.filter(|_| game.finished());
    let row = |side: Winner| {
        let dim = winner.is_some_and(|winner| winner != side);
        team_row(game.side(side), winner == Some(side), dim, labels, cx)
    };
    div()
        .w(px(CARD_W))
        .h(px(CARD_H))
        .rounded(px(16.))
        .border_1()
        .border_color(theme.border)
        .bg(theme.card)
        .p_4()
        .child(
            div()
                .mb_3()
                .flex()
                .h_5()
                .items_center()
                .justify_between()
                .gap_2()
                .text_color(theme.muted_foreground)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .type_sm()
                        .child(text(schedule.join(", ")).truncate()),
                )
                .children(badge.filter(|badge| !badge.is_empty()).map(|badge| {
                    div()
                        .flex_none()
                        .rounded_full()
                        .bg(theme.background)
                        .px_2p5()
                        .type_px(12., 20.)
                        .medium()
                        .child(text(badge).nowrap())
                })),
        )
        .child(row(Winner::Home).mb_2p5())
        .child(row(Winner::Away))
}

fn team_row(
    side: &MatchSide,
    won: bool,
    dim: bool,
    labels: &KnockoutBracketLabels,
    cx: &App,
) -> gpui::Div {
    let theme = *cx.theme();
    let color = if dim {
        theme.muted_foreground
    } else {
        theme.foreground
    };
    let score = side.score.map(|score| match side.penalties {
        Some(penalties) => format!("{score} ({penalties})"),
        None => score.to_string(),
    });
    let marker = drawing(move |bounds, window, _| {
        let triangle = SvgPath::parse("M6 0 0 4 6 8Z");
        triangle.fill(Placement::at(bounds.origin, 1.), theme.foreground, window);
    });
    div()
        .flex()
        .items_center()
        .gap_3()
        .type_base()
        .medium()
        .text_color(color)
        .child(crest(side.team.as_ref(), cx))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(text(side.name(&labels.tbd).clone()).truncate()),
        )
        .children(score.map(|score| div().flex_none().child(text(score).tabular().nowrap())))
        .child(
            div()
                .flex_none()
                .w_1p5()
                .h_2()
                .when(won, |this| this.child(marker.size_full())),
        )
}

fn crest(team: Option<&Team>, cx: &App) -> gpui::Div {
    let theme = *cx.theme();
    let slot = div()
        .flex_none()
        .h_5()
        .w_7()
        .flex()
        .items_center()
        .justify_center();
    let Some(team) = team else {
        let color = alpha(theme.muted_foreground, 0.5);
        return slot.child(lucide::SHIELD.size_5().filled(color).text_color(color));
    };
    let initials = team.initials();
    let initials = move || {
        div()
            .flex_none()
            .size_5()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(alpha(theme.foreground, 0.1))
            .type_px(11., 11.)
            .medium()
            .text_color(theme.foreground)
            .child(text(initials.clone()).nowrap())
    };
    let Some(picture) = team.picture() else {
        return slot.child(initials());
    };
    // A picture that fails has no frame either, which is only known once it has been laid out.
    let failed = Rc::new(Cell::new(false));
    let fails = failed.clone();
    let flag = team.logo.is_none();
    let picture = gpui::img(picture)
        .object_fit(if flag {
            ObjectFit::Cover
        } else {
            ObjectFit::Contain
        })
        .size_full()
        // Or it takes on the picture's own.
        .aspect_ratio(if flag { 26. / 18. } else { 1. })
        .rounded(px(3.))
        .with_fallback(move || {
            fails.set(true);
            let place = div().size_full().flex().items_center().justify_center();
            place.child(initials()).into_any_element()
        });
    let frame = drawing(move |bounds, window, _| {
        if !failed.get() {
            let (none, border) = (gpui::transparent_black(), alpha(theme.border, 0.4));
            let style = gpui::BorderStyle::Solid;
            window.paint_quad(gpui::quad(bounds, px(4.), none, px(1.), border, style));
        }
    });
    slot.child(
        div()
            .relative()
            .flex_none()
            .h_full()
            .map(|this| if flag { this.w_full() } else { this.w_5() })
            .p(px(1.))
            .child(picture)
            .when(flag, |this| this.child(frame.cover())),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_sit_between_their_feeders() {
        let counts = [8, 4, 2, 1];
        let base = centers(&counts, 1);
        assert_eq!(base[1], [74., 218., 362., 506.]);
        assert_eq!(base[2], [146., 434.]);
        assert_eq!(base[3], [290.]);
        // A round that has been paged past straddles its parents.
        assert_eq!(base[0][..4], [38., 110., 182., 254.]);
        let paged = centers(&counts, 2);
        assert_eq!(paged[2], [74., 218.]);
        assert_eq!(paged[1], [38., 110., 182., 254.]);
        assert_eq!(paged[0][..2], [20., 56.]);
    }

    #[test]
    fn odd_draws_dont_overlap() {
        // The third match has one feeder, the fourth and fifth none.
        assert_eq!(centers(&[5, 5], 0)[1], [146., 434., 650., 794., 938.]);
        assert_eq!(centers(&[0, 2], 0)[1], [74., 218.]);
        assert_eq!(centers(&[0, 2], 1)[0], [] as [f32; 0]);
        assert!(centers(&[], 0).is_empty());
    }

    #[test]
    fn lists_like_intl() {
        let names = ["A", "B", "C", "D"].map(SharedString::from);
        let lists = [0, 1, 2, 3, 4].map(|count| listed(&names[..count]));
        assert_eq!(lists, ["", "A", "A and B", "A, B, and C", "A, B, C, and D"]);
    }

    #[test]
    fn reads_cards_out() {
        let labels = KnockoutBracketLabels::default();
        let side = |name: &'static str| MatchSide::new(Team::new(name));
        let game = Match::new("m", side("A").score(1).penalties(3), side("B").score(2.5))
            .date("Today")
            .winner(Winner::Home);
        assert_eq!(
            labels.game("Final", &game),
            "Final: A 1 (3 on penalties), B 2.5, A won"
        );
        let game = Match::new("m", side("A"), MatchSide::tbd())
            .date("Sat")
            .time("4 am");
        assert_eq!(
            labels.game("Final", &game),
            "Final: A versus TBD, Sat, 4 am"
        );
    }
}
