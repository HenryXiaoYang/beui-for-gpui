use super::{Match, MatchSide, Round, Team, Winner, fill};
use crate::{
    interaction::focus_visible,
    prelude::*,
    tooltip::Tooltip,
    vector::{Placement, Stroke, SvgPath, SvgPathBuilder, drawing},
};
use beui_enhance::shader;
use gpui::{Bounds, FocusHandle, ObjectFit, Role, relative};
use std::{collections::HashSet, rc::Rc};

/// The wheel's own units, which it is laid out in: this many across.
const SIZE: f32 = 760.;
const CENTER: f32 = SIZE / 2.;
const OUTER_R: f32 = 318.;
const HUB_R: f32 = 34.;
const TROPHY_SIZE: f32 = 24.;
const TROPHY_GAP: f32 = 6.;
const TROPHY: &str = "M5 1h12v3h3a2 2 0 0 1 2 2c0 3.3-2.2 5.6-5.2 6A6 6 0 0 1 12 15a6 6 0 0 1-4.8-2.9C4.2 11.6 2 9.3 2 6a2 2 0 0 1 2-2h1V1Zm0 5H4c0 1.9 1.1 3.2 2.6 3.7A12 12 0 0 1 5 6Zm14 0h-1a12 12 0 0 1-1.6 3.7C17.9 9.2 19 7.9 19 6ZM9 16.5h6V19h2.5v2h-11v-2H9v-2.5Z";
/// The smallest that initials can be read at.
const INITIALS_MIN: f32 = 15.;
/// How much of its place a pair fills, which leaves lanes between the pairs.
const SIBLING_GAP: f32 = 0.9;
/// Puts the two finalists on the horizontal.
const HUB_ANGLE: f32 = 90.;
const MIN_WIDTH: f32 = 512.;
const MAX_WIDTH: f32 = 544.;

const DIM: Transition = Transition::tween(0.18, Ease::CSS_OUT);

const GLOW: &str = "
fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let color = uniforms[0];
    let at = length(p / size * 2.0 - 1.0);
    let inner = mix(0.14, 0.04, clamp(at / 0.45, 0.0, 1.0));
    let alpha = mix(inner, 0.0, clamp((at - 0.45) / 0.55, 0.0, 1.0)) * color.a;
    return vec4(color.rgb * alpha, alpha);
}";

/// The wheel's texts, for translation. The parts in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct KnockoutWheelLabels {
    /// Name of the wheel for screen readers while there is no champion, "Tournament wheel" by
    /// default.
    pub label: SharedString,
    /// Name of the wheel for screen readers once the final has a winner, "Tournament wheel, won by
    /// {team}" by default.
    pub label_with_champion: SharedString,
    /// Shown in place of a team that isn't known, and as the tooltip of a match without a winner.
    /// "TBD" by default.
    pub tbd: SharedString,
    /// Writes the teams of a match, "{home} v {away}" by default.
    pub versus: SharedString,
    /// Writes a match with its score, "{teams} · {home}–{away}" by default. `{teams}` is what
    /// `versus` makes.
    pub result: SharedString,
    /// Writes a match with penalties, "{teams} · {home}–{away} ({homePenalties}–{awayPenalties}
    /// pens)" by default.
    pub result_penalties: SharedString,
    /// Tooltip of a match that has a winner, "{round} · {match}" by default.
    pub caption: SharedString,
}

impl Default for KnockoutWheelLabels {
    fn default() -> Self {
        Self {
            label: "Tournament wheel".into(),
            label_with_champion: "Tournament wheel, won by {team}".into(),
            tbd: "TBD".into(),
            versus: "{home} v {away}".into(),
            result: "{teams} · {home}–{away}".into(),
            result_penalties: "{teams} · {home}–{away} ({homePenalties}–{awayPenalties} pens)"
                .into(),
            caption: "{round} · {match}".into(),
        }
    }
}

/// Names wrap as a whole.
fn unbroken(name: &str) -> String {
    name.replace(' ', "\u{a0}")
}

impl KnockoutWheelLabels {
    fn game(&self, game: &Match) -> String {
        let name = |side: &MatchSide| unbroken(side.name(&self.tbd));
        let (home, away) = (name(&game.home), name(&game.away));
        let teams = fill(&self.versus, &[("home", &home), ("away", &away)]);
        let (Some(home), Some(away)) = (game.home.score, game.away.score) else {
            return teams;
        };
        let (home, away) = (home.to_string(), away.to_string());
        let mut values = vec![("teams", &*teams), ("home", &*home), ("away", &*away)];
        let (Some(home), Some(away)) = (game.home.penalties, game.away.penalties) else {
            return fill(&self.result, &values);
        };
        let (home, away) = (home.to_string(), away.to_string());
        values.extend([("homePenalties", &*home), ("awayPenalties", &*away)]);
        fill(&self.result_penalties, &values)
    }
}

/// A knockout tournament as a wheel: the first round's teams around the rim, a ring for each round
/// inside it, and the champion in the middle, whose way there is lit.
///
/// Pointing at a mark, or moving to it with the arrow keys, lights only that one and tells its
/// match. Up goes towards the middle, down away from it, left and right around the ring. The wheel
/// is 512 to 544 pixels wide, and scrolls sideways where it has less room.
///
/// ```
/// # use beui::{prelude::*, knockout_bracket::{KnockoutWheel, Match, MatchSide, Round, Team, Winner}};
/// let side = |name, score| MatchSide::new(Team::new(name)).score(score);
/// KnockoutWheel::new("cup").rounds([
///     Round::new("Semi-finals", [
///         Match::new("sf-1", side("Cloud9", 2), side("T1", 1)).winner(Winner::Home),
///         Match::new("sf-2", side("G2", 0), side("Fnatic", 2)).winner(Winner::Away),
///     ]),
///     Round::new("Final", [
///         Match::new("f", side("Cloud9", 3), side("Fnatic", 1)).winner(Winner::Home),
///     ]),
/// ]);
/// ```
#[derive(IntoElement)]
pub struct KnockoutWheel {
    id: ElementId,
    rounds: Vec<Round>,
    initial_round: usize,
    labels: KnockoutWheelLabels,
    style: StyleRefinement,
}

impl KnockoutWheel {
    /// `id` is unique among its siblings: which mark has focus is kept under it. The wheel is empty
    /// without [`rounds`](Self::rounds).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            rounds: Vec::new(),
            initial_round: 0,
            labels: KnockoutWheelLabels::default(),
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

    /// The index of the outermost round to draw. The teams that played it are the rim. All rounds
    /// by default.
    pub fn initial_round(mut self, round: usize) -> Self {
        self.initial_round = round;
        self
    }

    /// Replaces the wheel's own texts, which are in English by default.
    pub fn labels(mut self, labels: KnockoutWheelLabels) -> Self {
        self.labels = labels;
        self
    }
}

/// Styles the scrolling container.
impl Styled for KnockoutWheel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// A place on the wheel: a team on the rim, or a match that shows who won it.
struct Node {
    id: SharedString,
    parent: Option<usize>,
    depth: usize,
    angle: f32,
    x: f32,
    y: f32,
    r: f32,
    team: Option<Team>,
    caption: SharedString,
}

#[derive(Default)]
struct Wheel {
    /// The middle first.
    nodes: Vec<Node>,
    /// Lines, each with the depth of the ring it comes from.
    links: Vec<(usize, SvgPath)>,
}

fn polar(radius: f32, degrees: f32) -> [f32; 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [CENTER + radius * cos, CENTER + radius * sin]
}

struct Layout<'a> {
    rounds: &'a [Round],
    labels: &'a KnockoutWheelLabels,
    wheel: Wheel,
}

impl Layout<'_> {
    fn build(rounds: &[Round], labels: &KnockoutWheelLabels) -> Wheel {
        let mut layout = Layout {
            rounds,
            labels,
            wheel: Wheel::default(),
        };
        if let Some((last, before)) = rounds.split_last()
            && let Some(game) = last.matches.first()
        {
            layout.wheel.nodes.push(Node {
                id: game.id.clone(),
                parent: None,
                depth: 0,
                angle: HUB_ANGLE,
                x: CENTER,
                y: CENTER,
                r: HUB_R,
                team: game.winning_team().cloned(),
                caption: layout.caption(last, game),
            });
            layout.feeders(game, before.len(), 0, 0, 360.);
        }
        layout.wheel
    }

    fn ring(&self, depth: usize) -> f32 {
        depth as f32 / self.rounds.len() as f32 * OUTER_R
    }

    fn caption(&self, round: &Round, game: &Match) -> SharedString {
        if game.winning_team().is_none() {
            return self.labels.tbd.clone();
        }
        let (round, game) = (unbroken(&round.name), self.labels.game(game));
        fill(&self.labels.caption, &[("round", &round), ("match", &game)]).into()
    }

    /// Puts what leads to `game`, the `index`th of its round, which is at the node `parent`, on
    /// the next ring, within `wedge` degrees.
    fn feeders(&mut self, game: &Match, round: usize, index: usize, parent: usize, wedge: f32) {
        let (up, angle) = {
            let parent = &self.wheel.nodes[parent];
            (parent.depth, parent.angle)
        };
        let depth = up + 1;
        let radius = self.ring(depth);
        let offset = wedge / 4. * if up == 0 { 1. } else { SIBLING_GAP };
        let rounds = self.rounds;
        let sides = [(Winner::Home, -offset), (Winner::Away, offset)];
        let children = sides.map(|(side, offset)| {
            let angle = angle + offset;
            let [x, y] = polar(radius, angle);
            let which = 2 * index + (side == Winner::Away) as usize;
            let before = round.checked_sub(1).map(|round| &rounds[round]);
            let feeder = before.and_then(|round| Some((round, round.matches.get(which)?)));
            let (id, team, caption) = match feeder {
                Some((round, feeder)) => (
                    feeder.id.clone(),
                    feeder.winning_team().cloned(),
                    self.caption(round, feeder),
                ),
                None => {
                    let team = game.side(side).team.clone();
                    let name = team.as_ref().map(|team| team.name.clone());
                    let caption = name.unwrap_or_else(|| self.labels.tbd.clone());
                    (rim_id(game, side), team, caption)
                }
            };
            self.wheel.nodes.push(Node {
                id,
                parent: Some(parent),
                depth,
                angle,
                x,
                y,
                r: 14.2 + up as f32 * 2.2,
                team,
                caption,
            });
            let node = self.wheel.nodes.len() - 1;
            (node, angle, which, feeder.map(|(_, feeder)| feeder))
        });

        let path = |points: &[[f32; 2]]| {
            let start = SvgPathBuilder::default().move_to(points[0][0], points[0][1]);
            points[1..]
                .iter()
                .fold(start, |path, [x, y]| path.line_to(*x, *y))
        };
        let [from, to] = [children[0].1, children[1].1];
        let mut link = |path: SvgPathBuilder| self.wheel.links.push((depth, path.build()));
        if up == 0 {
            link(path(&[polar(radius, from), [CENTER, CENTER]]));
            link(path(&[polar(radius, to), [CENTER, CENTER]]));
        } else {
            let inner = up as f32 / rounds.len() as f32 * OUTER_R;
            let middle = (inner + radius) / 2.;
            let [x, y] = polar(radius, to);
            link(
                path(&[polar(radius, from), polar(middle, from)])
                    .arc_to(middle, middle, false, true, polar(middle, to))
                    .line_to(x, y),
            );
            link(path(&[polar(middle, angle), polar(inner, angle)]));
        }
        for (node, _, which, feeder) in children {
            if let Some(feeder) = feeder {
                self.feeders(feeder, round - 1, which, node, wedge / 2.);
            }
        }
    }
}

fn rim_id(game: &Match, side: Winner) -> SharedString {
    let side = match side {
        Winner::Home => "home",
        Winner::Away => "away",
    };
    format!("{}-{side}", game.id).into()
}

/// The ids of the champion's places, from the middle out.
fn champion_path(rounds: &[Round]) -> HashSet<SharedString> {
    let mut path = HashSet::new();
    let mut index = 0;
    for (at, round) in rounds.iter().enumerate().rev() {
        let Some((game, winner)) =
            (round.matches.get(index)).and_then(|game| Some((game, game.winner?)))
        else {
            break;
        };
        path.insert(game.id.clone());
        if at == 0 {
            path.insert(rim_id(game, winner));
        }
        index = 2 * index + (winner == Winner::Away) as usize;
    }
    path
}

/// Where an arrow key goes from the node `from`.
fn step(nodes: &[Node], from: usize, key: &str) -> Option<usize> {
    let around = |by: usize| {
        let depth = nodes[from].depth;
        let mut peers: Vec<_> = (0..nodes.len())
            .filter(|at| nodes[*at].depth == depth)
            .collect();
        peers.sort_by(|a, b| nodes[*a].angle.total_cmp(&nodes[*b].angle));
        let at = peers.iter().position(|peer| *peer == from)?;
        Some(peers[(at + peers.len() + by - 1) % peers.len()])
    };
    match key {
        "up" => nodes[from].parent,
        "down" => nodes.iter().position(|node| node.parent == Some(from)),
        "left" => around(0),
        "right" => around(2),
        _ => None,
    }
}

/// How a node is drawn right now.
#[derive(Clone, Copy)]
struct Mark {
    x: f32,
    y: f32,
    r: f32,
    scale: f32,
    opacity: f32,
    lit: bool,
}

fn circle(mark: &Mark) -> SvgPath {
    let Mark { x, y, r, .. } = *mark;
    SvgPathBuilder::default()
        .move_to(x + r, y)
        .arc_to(r, r, false, true, [x - r, y])
        .arc_to(r, r, false, true, [x + r, y])
        .close()
        .build()
}

/// Draws in the wheel's units.
fn canvas(paint: impl FnOnce(Placement, &mut Window) + 'static) -> impl IntoElement {
    drawing(move |bounds: Bounds<Pixels>, window, _| {
        let scale = f32::from(bounds.size.width) / SIZE;
        paint(Placement::at(bounds.origin, scale), window)
    })
    .cover()
}

/// A box in the wheel's units, by its middle.
fn boxed<E: Styled>(element: E, x: f32, y: f32, width: f32, height: f32) -> E {
    element
        .absolute()
        .left(relative((x - width / 2.) / SIZE))
        .top(relative((y - height / 2.) / SIZE))
        .w(relative(width / SIZE))
        .h(relative(height / SIZE))
}

impl RenderOnce for KnockoutWheel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = div()
            .id(self.id.clone())
            .w_full()
            .overflow_x_scroll()
            .restrict_scroll_to_axis();
        root.style().refine(&self.style);
        let from = self.initial_round.min(self.rounds.len().saturating_sub(1));
        let rounds = &self.rounds[from..];
        let wheel = Layout::build(rounds, &self.labels);
        let nodes = Rc::new(wheel.nodes);
        let stage = window.with_id(self.id, |window| {
            let theme = *cx.theme();
            let reduce = motion::reduced_motion(cx);
            let champion = nodes.first().and_then(|node| node.team.as_ref());

            let anchors: Vec<_> = nodes
                .iter()
                .map(|node| {
                    window.with_id(node.id.clone(), |window| {
                        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
                        (focus.read(cx).clone(), pointer("pointer", window, cx))
                    })
                })
                .collect();
            let hovered = anchors.iter().position(|(_, pointer)| pointer.hovered);
            let focused = || {
                anchors
                    .iter()
                    .position(|(focus, _)| focus.is_focused(window))
            };
            let active = hovered.or_else(focused);
            let winners = champion_path(rounds);
            let lit = |at: usize| match active {
                Some(active) => active == at,
                None => winners.contains(&nodes[at].id),
            };
            let resting = active.is_none() && winners.is_empty();

            let depths = nodes.iter().map(|node| node.depth + 1).max().unwrap_or(0);
            let mut enter = |id: ElementId, from: f32, way: Transition| {
                let from = if reduce { 1. } else { from };
                animated_from(id, from, 1., way, window, cx)
            };
            let faded = enter("faded".into(), 0., Transition::tween(0.24, Ease::CSS_OUT));
            let entered: Vec<_> = (0..depths)
                .map(|depth| {
                    let delay = depth as f32 * 0.06;
                    let fade = Transition::tween(0.3, Ease::CSS_OUT).delay(delay);
                    let scale = motion::SPRING_PANEL.delay(delay);
                    [
                        enter(("scale", depth).into(), 0.6, scale),
                        enter(("link", depth).into(), 0., fade),
                    ]
                })
                .collect();

            let dim = if reduce { Transition::NONE } else { DIM };
            let marks: Vec<_> = nodes
                .iter()
                .enumerate()
                .map(|(at, node)| {
                    let lit = lit(at);
                    let opacity = if resting || lit { 1. } else { 0.38 };
                    let id = (node.id.clone(), "dim");
                    let opacity =
                        window.with_id(id.0, |window| animated(id.1, opacity, dim, window, cx));
                    let mark = Mark {
                        x: node.x,
                        y: node.y,
                        r: node.r * entered[node.depth][0],
                        scale: entered[node.depth][0],
                        opacity,
                        lit,
                    };
                    (node, mark)
                })
                .collect();
            let bounds = bounds_tracker("stage", window, cx);
            let width = bounds
                .get(cx)
                .map_or(MAX_WIDTH, |bounds| bounds.size.width.into());
            let marks = draw(&marks, champion.is_some(), width / SIZE, cx);
            let marks = effect(marks).opacity(faded);

            let links = wheel.links;
            let color = theme.border_strong;
            let links = canvas(move |at, window| {
                for (depth, path) in links {
                    let color = alpha(color, entered[depth][1]);
                    path.stroke(Stroke::new(1.), at, color, window);
                }
            });
            let glow = champion.map(|_| {
                let gpui::Rgba { r, g, b, a } = theme.warning.into();
                let across = OUTER_R * 0.62 * 2.;
                boxed(div(), CENTER, CENTER, across, across)
                    .child(shader(GLOW).uniforms([[r, g, b, a]]).size_full())
            });

            let handles: Rc<[FocusHandle]> =
                anchors.iter().map(|(focus, _)| focus.clone()).collect();
            let anchors: Vec<_> = anchors
                .into_iter()
                .enumerate()
                .map(|(at, (focus, pointer))| {
                    let node = &nodes[at];
                    let id = node.id.clone();
                    window.with_id(id.clone(), |window| {
                        let ringed = focus_visible("ring", &focus, window, cx);
                        let (nodes, handles) = (nodes.clone(), handles.clone());
                        let button = pointer
                            .track(div().id(id))
                            .track_focus(&focus.tab_stop(at == active.unwrap_or(0)))
                            .role(Role::Button)
                            .aria_label(node.caption.clone())
                            .on_key_down(move |event, window, cx| {
                                if let Some(to) = step(&nodes, at, &event.keystroke.key) {
                                    handles[to].focus(window, cx);
                                    cx.stop_propagation();
                                }
                            })
                            .relative()
                            .cursor_pointer()
                            .size_full()
                            .rounded_full()
                            .when(ringed, |this| {
                                let rings =
                                    [ring(2., theme.background), ring(4., theme.foreground)];
                                this.child(box_shadow(px(9999.), rings))
                            });
                        let caption = text(node.caption.clone())
                            .balance()
                            .break_words()
                            .id("caption");
                        let tip = Tooltip::new(node.id.clone())
                            .content(div().text_center().child(caption))
                            .child(button);
                        boxed(div(), node.x, node.y, node.r * 2., node.r * 2.).child(tip)
                    })
                })
                .collect();

            let label = match champion {
                Some(team) => {
                    let label = fill(&self.labels.label_with_champion, &[("team", &team.name)]);
                    label.into()
                }
                None => self.labels.label.clone(),
            };
            div()
                .id("stage")
                .role(Role::Group)
                .aria_label(label)
                .relative()
                .mx_auto()
                .w_full()
                .min_w(px(MIN_WIDTH))
                .max_w(px(MAX_WIDTH))
                .aspect_square()
                .child(bounds.probe())
                .children(glow)
                .child(links)
                .child(marks)
                .children(anchors)
        });
        // Every result for assistive technology, from the last round to the first.
        let results = rounds.iter().enumerate().rev().map(|(at, round)| {
            let games = round.matches.iter().map(|game| {
                div()
                    .id(game.id.clone())
                    .role(Role::ListItem)
                    .aria_label(self.labels.game(game))
            });
            div()
                .id(("results", at))
                .absolute()
                .role(Role::List)
                .aria_label(round.name.clone())
                .children(games)
        });
        root.child(stage).children(results)
    }
}

/// The marks, the middle one first and with a `trophy` if there is a champion. `unit` is the pixels
/// in one of the wheel's units. In draws of up to 32 they don't touch, so it doesn't show that they are drawn in layers.
fn draw(nodes: &[(&Node, Mark)], trophy: bool, unit: f32, cx: &App) -> gpui::Div {
    let theme = *cx.theme();
    let marks: Vec<_> = nodes.iter().map(|(_, mark)| *mark).collect();
    let discs = canvas({
        let marks = marks.clone();
        move |at, window| {
            if trophy && let Some(Mark { scale, .. }) = marks.first() {
                let up = (HUB_R + TROPHY_GAP + TROPHY_SIZE) * scale;
                let left = TROPHY_SIZE / 2. * scale;
                let corner = point(px(CENTER - left), px(CENTER - up)) * at.scale;
                let at = Placement::at(at.origin + corner, at.scale * scale);
                SvgPath::parse(TROPHY).fill(at, theme.warning, window);
            }
            for mark in &marks {
                circle(mark).fill(at, theme.card, window);
            }
        }
    });
    let rings = canvas({
        let marks = marks.clone();
        move |at, window| {
            for mark in &marks {
                let (width, color) = if mark.lit {
                    (2., theme.foreground)
                } else {
                    (1., theme.border)
                };
                let stroke = Stroke::new(width * mark.scale);
                circle(mark).stroke(stroke, at, color, window);
            }
        }
    });

    let mut pictures = Vec::new();
    let mut initials = Vec::new();
    let mut unknown = Vec::new();
    for (node, mark) in nodes {
        let Some(team) = &node.team else {
            unknown.push(*mark);
            continue;
        };
        let letters = {
            let letters = SharedString::from(team.initials());
            let size = (node.r * 0.8).max(INITIALS_MIN) * mark.scale * unit;
            move || {
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .type_px(size, size)
                    .medium()
                    .text_color(theme.muted_foreground)
                    .child(text(letters.clone()).nowrap())
            }
        };
        let Some(source) = team.picture() else {
            let place = boxed(div(), mark.x, mark.y, mark.r * 2., mark.r * 2.);
            initials.push(place.opacity(mark.opacity).child(letters()));
            continue;
        };
        let (width, height, fit) = if team.logo.is_some() {
            (0.72, 0.72, ObjectFit::Contain)
        } else {
            (1.34, 1., ObjectFit::Cover)
        };
        let picture = gpui::img(source)
            .absolute()
            .left(relative((1. - width) / 2.))
            .top(relative((1. - height) / 2.))
            .w(relative(width))
            .h(relative(height))
            .object_fit(fit)
            // Or it takes on the picture's own.
            .aspect_ratio(width / height)
            .with_fallback(move || letters().into_any_element());
        // The square keeps it out of its neighbours' circles, which are in the same mask.
        pictures.push(
            boxed(div(), mark.x, mark.y, mark.r * 2., mark.r * 2.)
                .overflow_hidden()
                .opacity(mark.opacity)
                .child(picture),
        );
    }
    // One mask for all of them.
    let holes = canvas(move |at, window| {
        for mark in &marks {
            circle(mark).fill(at, gpui::black(), window);
        }
    });
    let pictures = (!pictures.is_empty())
        .then(|| effect(div().cover().children(pictures)).mask(div().size_full().child(holes)));

    // Mostly one or two layers, as most of them are as dim as each other.
    unknown.sort_by(|a: &Mark, b| a.opacity.total_cmp(&b.opacity));
    let color = alpha(theme.muted_foreground, 0.5);
    let shields: Vec<_> = unknown
        .chunk_by(|a, b| a.opacity == b.opacity)
        .map(|marks| {
            let (opacity, marks) = (marks[0].opacity, marks.to_vec());
            let shields = canvas(move |at, window| {
                for mark in marks {
                    let half = mark.r * 0.7;
                    let corner = point(px(mark.x - half), px(mark.y - half)) * at.scale;
                    let at = Placement::at(at.origin + corner, at.scale * half / 12.);
                    for path in lucide::SHIELD.paths() {
                        let path = SvgPath::parse(path);
                        path.fill(at, color, window);
                        path.stroke(Stroke::round(2.), at, color, window);
                    }
                }
            });
            effect(div().cover().child(shields)).opacity(opacity)
        })
        .collect();
    div()
        .cover()
        .child(discs)
        .children(pictures)
        .children(initials)
        .children(shields)
        .child(rings)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn side(name: &'static str, score: u32) -> MatchSide {
        MatchSide::new(Team::new(name)).score(score)
    }

    fn cup() -> Vec<Round> {
        let game = |id, home, away| Match::new(id, side(home, 0), side(away, 1));
        vec![
            Round::new(
                "Semi-finals",
                [
                    game("a", "A one", "B").winner(Winner::Home),
                    game("b", "C", "D"),
                ],
            ),
            Round::new("The final", [game("f", "A one", "?").winner(Winner::Home)]),
        ]
    }

    #[test]
    fn lays_out_a_ring_per_round() {
        let wheel = Layout::build(&cup(), &KnockoutWheelLabels::default());
        let ids: Vec<_> = wheel.nodes.iter().map(|node| &*node.id).collect();
        assert_eq!(ids, ["f", "a", "b", "a-home", "a-away", "b-home", "b-away"]);
        assert_eq!(wheel.links.len(), 6);
        let at = |id: usize| {
            let node = &wheel.nodes[id];
            (node.x.round(), node.y.round(), node.depth)
        };
        assert_eq!(at(0), (380., 380., 0));
        // From the angle 0, clockwise.
        assert_eq!(at(1), (539., 380., 1));
        assert_eq!(at(2), (221., 380., 1));
        assert_eq!(wheel.nodes[3].angle, -40.5);
        let captions: Vec<_> = wheel.nodes.iter().map(|node| &*node.caption).collect();
        assert_eq!(
            captions[..4],
            [
                "The\u{a0}final · A\u{a0}one v ? · 0–1",
                "Semi-finals · A\u{a0}one v B · 0–1",
                "TBD",
                "A one"
            ]
        );
    }

    #[test]
    fn malformed_draws_are_drawn_as_far_as_they_go() {
        let labels = KnockoutWheelLabels::default();
        assert!(Layout::build(&[], &labels).nodes.is_empty());
        let mut rounds = cup();
        rounds[0].matches.pop();
        let nodes = Layout::build(&rounds, &labels).nodes;
        let ids: Vec<_> = nodes.iter().map(|node| &*node.id).collect();
        assert_eq!(ids, ["f", "a", "f-away", "a-home", "a-away"]);
        rounds[1].matches.clear();
        assert!(Layout::build(&rounds, &labels).nodes.is_empty());
        assert!(champion_path(&rounds).is_empty());
    }

    #[test]
    fn follows_the_champion_to_the_rim() {
        let path = champion_path(&cup());
        assert_eq!(path.len(), 3);
        assert!(["f", "a", "a-home"].iter().all(|id| path.contains(*id)));
    }

    #[test]
    fn arrows_walk_the_tree() {
        let nodes = Layout::build(&cup(), &KnockoutWheelLabels::default()).nodes;
        let go = |from, key| step(&nodes, from, key);
        assert_eq!(go(0, "up"), None);
        assert_eq!(go(0, "down"), Some(1));
        assert_eq!(go(0, "left"), Some(0));
        assert_eq!(go(1, "right"), Some(2));
        assert_eq!(go(2, "right"), Some(1));
        assert_eq!(go(3, "left"), Some(6));
        assert_eq!(go(3, "up"), Some(1));
        assert_eq!(go(3, "down"), None);
        assert_eq!(go(3, "tab"), None);
    }

    #[test]
    fn penalties_are_told() {
        let labels = KnockoutWheelLabels::default();
        let game = Match::new("m", side("A", 1).penalties(4), side("B", 1).penalties(2));
        assert_eq!(labels.game(&game), "A v B · 1–1 (4–2 pens)");
        let game = Match::new("m", side("A", 1), MatchSide::tbd());
        assert_eq!(labels.game(&game), "A v TBD");
    }
}
