//! Poll vote.

use crate::{
    Transform,
    interaction::focus_visible,
    motion::{SPRING_LAYOUT, SPRING_PRESS},
    prelude::*,
    shared::pill::announcement,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{ContentMask, CursorStyle, FocusHandle, Role, Toggled, fill};
use std::rc::Rc;

type OnChange = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// A poll you answer with one press. Your ring fills with a check, your bar leads a wave of bars
/// to their shares, and the percentages and the total count up. Picking another option moves every
/// bar at once.
///
/// It keeps its own vote unless [`value`](Self::value) is given.
///
/// ```
/// # use beui::{poll_vote::{PollOption, PollVote}, prelude::*};
/// PollVote::new("poll")
///     .options([
///         PollOption::new("springs", "Springs", 42),
///         PollOption::new("curves", "Easing curves", 27),
///     ])
///     .on_change(|id, _, _| println!("voted for {id}"));
/// ```
#[derive(IntoElement)]
pub struct PollVote {
    id: ElementId,
    options: Vec<PollOption>,
    value: Option<Option<SharedString>>,
    default_value: Option<SharedString>,
    on_change: Option<OnChange>,
    labels: PollVoteLabels,
    aria_label: Option<SharedString>,
    sound: bool,
    style: StyleRefinement,
}

/// A choice of a [`PollVote`].
#[derive(Clone, Debug, PartialEq)]
pub struct PollOption {
    id: SharedString,
    label: SharedString,
    votes: u64,
}

impl PollOption {
    /// `id` must be unique in the poll. `votes` are those before the viewer's, whose own is added.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, votes: u64) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            votes,
        }
    }
}

/// The words of a [`PollVote`]. Names in braces are replaced.
#[derive(Clone, Debug, PartialEq)]
pub struct PollVoteLabels {
    /// Names the poll for assistive technology, unless [`PollVote::aria_label`] does. "Poll" by
    /// default.
    pub poll: SharedString,
    /// What assistive technology reads for an option once there is a vote. "{label}, {percent}%" by
    /// default.
    pub percent: SharedString,
    /// Announced by assistive technology after a vote. "You voted for {label}" by default.
    pub voted: SharedString,
    /// The total under the options, also for a single vote. "{count} votes" by default.
    pub votes: SharedString,
}

impl Default for PollVoteLabels {
    fn default() -> Self {
        Self {
            poll: "Poll".into(),
            percent: "{label}, {percent}%".into(),
            voted: "You voted for {label}".into(),
            votes: "{count} votes".into(),
        }
    }
}

impl PollVote {
    /// A poll without options that nobody has answered. `id` is unique among its siblings, and the
    /// viewer's vote is kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            options: Vec::new(),
            value: None,
            default_value: None,
            on_change: None,
            labels: PollVoteLabels::default(),
            aria_label: None,
            sound: false,
            style: StyleRefinement::default(),
        }
    }

    /// Adds one option below those that are there.
    pub fn option(self, option: PollOption) -> Self {
        self.options([option])
    }

    /// Adds options, shown from top to bottom. Their shares show once the viewer has voted.
    pub fn options(mut self, options: impl IntoIterator<Item = PollOption>) -> Self {
        self.options.extend(options);
        self
    }

    /// The id of the viewer's choice, or `None` before they vote, when the caller keeps that.
    pub fn value(mut self, value: Option<impl Into<SharedString>>) -> Self {
        self.value = Some(value.map(Into::into));
        self
    }

    /// The choice it starts with when it keeps its own.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Called with an option's id when the viewer votes for it or moves their vote there.
    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Names the poll for assistive technology. "Poll" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Its words, for translation.
    pub fn labels(mut self, labels: PollVoteLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Plays a crisp select on a vote.
    pub fn sound(mut self, sound: bool) -> Self {
        self.sound = sound;
        self
    }
}

impl Styled for PollVote {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// After a first vote your bar fills first and the rest follow a beat apart.
const STAGGER: f32 = 0.06;
const COUNT: Transition = Transition::tween(0.7, Ease::OUT);
const DRAW: Transition = Transition::tween(0.26, Ease::OUT).delay(0.08);
const FADE: Transition = Transition::tween(0.2, Ease::OUT);
/// Clearing drains the bars quickly.
const DRAIN: Transition = Transition::tween(0.22, Ease::IN);
const LEAVE: Transition = Transition::tween(0.14, Ease::IN);

/// Each option's percentage of all votes with the viewer's, and the total.
fn shares(options: &[PollOption], value: Option<&SharedString>) -> (Vec<f32>, u64) {
    let total = options.iter().map(|option| option.votes).sum::<u64>() + u64::from(value.is_some());
    let share = |option: &PollOption| {
        let votes = option.votes + u64::from(value == Some(&option.id));
        if total == 0 {
            0.
        } else {
            (votes as f64 / total as f64 * 100.) as f32
        }
    };
    (options.iter().map(share).collect(), total)
}

/// Its place in the wave: the chosen one leads, the others follow in order.
fn order(index: usize, chosen: Option<usize>) -> usize {
    match chosen {
        Some(chosen) if index == chosen => 0,
        Some(chosen) if index < chosen => index + 1,
        _ => index,
    }
}

struct State {
    /// Its own vote, when the caller doesn't keep it.
    own: Option<SharedString>,
    /// The vote in the last frame, and the one before it.
    last: Option<SharedString>,
    from: Option<SharedString>,
}

impl RenderOnce for PollVote {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let controlled = self.value.is_some();
            let start = self.value.clone().unwrap_or(self.default_value);
            let state = window.use_keyed_state("state", cx, |_, _| State {
                own: start.clone(),
                last: start.clone(),
                from: start,
            });
            let (value, from) = state.update(cx, |state, _| {
                let value = self.value.unwrap_or_else(|| state.own.clone());
                if state.last != value {
                    state.from = std::mem::replace(&mut state.last, value.clone());
                }
                (value, state.from.clone())
            });
            let voted = value.is_some();
            // A first vote fills in a wave, a moved one shifts every bar together.
            let moved = from.is_some() && voted;
            let (shares, total) = shares(&self.options, value.as_ref());
            let chosen = self
                .options
                .iter()
                .position(|option| value.as_ref() == Some(&option.id));
            // A vote that was there from the start is no news.
            let news = chosen.filter(|_| from != value).map(|chosen| {
                let label = &self.options[chosen].label;
                self.labels.voted.replace("{label}", label).into()
            });

            let sound = self.sound;
            let on_change = self.on_change;
            let vote: OnChange = Rc::new(move |id, window, cx| {
                if sound {
                    crate::sounds::SELECT.play(cx);
                }
                if !controlled {
                    state.update(cx, |state, cx| {
                        state.own = Some(id.clone());
                        cx.notify();
                    });
                }
                if let Some(on_change) = &on_change {
                    on_change(id, window, cx);
                }
            });
            let rows: Vec<_> = self
                .options
                .into_iter()
                .zip(shares)
                .enumerate()
                .map(|(index, (option, share))| {
                    let wait = if reduce || moved || !voted {
                        0.
                    } else {
                        order(index, chosen) as f32 * STAGGER
                    };
                    let row = Row {
                        mine: chosen == Some(index),
                        voted,
                        percent: if voted { share } else { 0. },
                        wait,
                        reduce,
                    };
                    row.render(option, &self.labels.percent, &vote, window, cx)
                })
                .collect();
            let count = if reduce { Transition::NONE } else { COUNT };
            let count = animated("total", total as f32, count, window, cx);
            // An `f32` is only exact up to 16 million.
            let count = if count == total as f32 {
                total
            } else {
                count.round() as u64
            };
            let votes = self.labels.votes.replace("{count}", &count.to_string());
            let mut poll = div()
                .id(id)
                .w_full()
                .max_w(px(320.))
                .min_w_0()
                .flex()
                .flex_col()
                .gap_2()
                .role(Role::Group)
                .aria_label(self.aria_label.unwrap_or(self.labels.poll))
                .children(rows)
                .child(
                    div()
                        .px_1()
                        .type_xs()
                        .text_color(theme.muted_foreground)
                        .child(text(votes).id("votes").tabular()),
                )
                .child(announcement(news.unwrap_or_default()));
            poll.style().refine(&self.style);
            poll
        })
    }
}

/// How an option looks.
struct Row {
    /// It is the viewer's choice.
    mine: bool,
    voted: bool,
    percent: f32,
    wait: f32,
    reduce: bool,
}

impl Row {
    fn render(
        &self,
        option: PollOption,
        percent_label: &str,
        vote: &OnChange,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let id = ElementId::from(option.id.clone());
        window.with_id(id.clone(), |window| {
            let theme = *cx.theme();
            let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
            let focus: FocusHandle = focus.read(cx).clone();
            let ringed = focus_visible("ringed", &focus, window, cx);
            let pointer = pointer("pointer", window, cx);
            let fade = Transition::css(0.2, Ease::TAILWIND);
            let background = if pointer.hovered && !self.voted {
                alpha(theme.muted, 0.6)
            } else {
                gpui::transparent_black()
            };
            let border = if self.mine {
                alpha(theme.primary, 0.4)
            } else {
                theme.border
            };
            let bar_color = if self.mine {
                alpha(theme.primary, 0.15)
            } else {
                theme.muted
            };
            let background = animated("background", background, fade, window, cx);
            let border = animated("border", border, fade, window, cx);
            let bar_color = animated("bar-color", bar_color, fade, window, cx);
            let pressed = pointer.pressed && !self.reduce && !self.mine;
            let scale = if pressed { 0.98 } else { 1. };
            let scale = animated("scale", scale, SPRING_PRESS, window, cx);
            let bar = match self.voted {
                _ if self.reduce => Transition::NONE,
                true => SPRING_LAYOUT.delay(self.wait),
                false => DRAIN,
            };
            let bar = animated("bar", self.percent / 100., bar, window, cx);

            let label = if self.voted {
                percent_label
                    .replace("{percent}", &self.percent.round().to_string())
                    .replace("{label}", &option.label)
            } else {
                option.label.to_string()
            };
            let mark = self.mark(window, cx);
            let percent = self.percent(window, cx);
            let row = div()
                .id(id)
                .relative()
                .h_10()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .px_3()
                .rounded_full()
                .border_1()
                .border_color(border)
                .bg(background)
                .type_sm()
                .text_color(theme.foreground)
                .when(self.mine, |this| this.medium())
                .role(Role::Button)
                .aria_label(label)
                .aria_toggled(Toggled::from(self.mine))
                .when(ringed, |this| {
                    let ring = ring(2., alpha(theme.ring, 0.5));
                    this.child(box_shadow(px(20.), [ring]).border(1.))
                })
                .child(
                    // The bar has the row's round ends, and is cut off where its share ends.
                    drawing(move |bounds, window, _| {
                        let mut shown = bounds;
                        shown.size.width *= bar.max(0.);
                        window.with_content_mask(Some(ContentMask { bounds: shown }), |window| {
                            let radius = bounds.size.height / 2.;
                            window.paint_quad(fill(bounds, bar_color).corner_radii(radius));
                        });
                    })
                    .cover(),
                )
                .child(
                    div()
                        .relative()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap_2p5()
                        .child(mark)
                        .child(div().min_w_0().child(text(option.label).truncate())),
                )
                .child(percent);
            let (mine, id, vote) = (self.mine, option.id, vote.clone());
            let row = pointer
                .track(row)
                .track_focus(&focus.tab_stop(true))
                .cursor(CursorStyle::PointingHand)
                .on_click(move |_, window, cx| {
                    if !mine {
                        vote(&id, window, cx);
                    }
                });
            effect(row)
                .transform(Transform::new().scale(scale))
                .into_any_element()
        })
    }

    /// The ring, which fills with a pop and draws a check when it is the viewer's choice.
    fn mark(&self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let border = if self.mine {
            theme.primary
        } else {
            alpha(theme.muted_foreground, 0.4)
        };
        let fade = Transition::css(0.2, Ease::TAILWIND);
        let border = animated("mark-border", border, fade, window, cx);
        let on = if self.mine { 1. } else { 0. };
        let (pop, fade, draw) = if self.mine {
            (SPRING_PRESS, FADE, DRAW)
        } else {
            (LEAVE, LEAVE, Transition::tween(0.1, Ease::CSS_OUT))
        };
        let draw = if self.reduce { Transition::NONE } else { draw };
        let size = if self.reduce { 1. } else { on };
        let size = animated("mark-size", size, pop, window, cx);
        let opacity = animated("mark-opacity", on, fade, window, cx);
        let drawn = animated("check", on, draw, window, cx);
        let mark = drawing(move |bounds, window, _| {
            if opacity > 0. && size > 0. {
                SvgPath::parse("M-1 0a1 1 0 1 0 2 0a1 1 0 1 0-2 0Z").fill(
                    Placement::at(bounds.center(), 8. * size),
                    alpha(theme.primary, opacity),
                    window,
                );
            }
            if drawn > 0. {
                let scale = 10. / 24.;
                let corner = bounds.center() - point(px(5.), px(5.));
                SvgPath::parse("M5 12.5l4.5 4.5L19 7.5").stroke(
                    Stroke::round(3.5).trim(0., drawn),
                    Placement::at(corner, scale),
                    alpha(theme.primary_foreground, drawn),
                    window,
                );
            }
        });
        div()
            .relative()
            .flex_none()
            .size_4()
            .rounded_full()
            .border_1()
            .border_color(border)
            .child(mark.cover())
    }

    /// The share, which slides in from the right as it starts to count.
    fn percent(&self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let color = if self.mine {
            theme.primary
        } else {
            theme.muted_foreground
        };
        let slide = if self.voted {
            FADE.delay(self.wait)
        } else {
            LEAVE
        };
        let count = if self.reduce {
            Transition::NONE
        } else {
            COUNT.delay(self.wait)
        };
        let on = if self.voted { 1. } else { 0. };
        let shown = animated("percent-shown", on, slide, window, cx);
        let away = if self.voted || self.reduce { 0. } else { 6. };
        let away = animated("percent-away", away, slide, window, cx);
        let percent = animated("percent", self.percent, count, window, cx);
        let percent = div()
            .flex_none()
            .text_color(color)
            .child(text(format!("{}%", percent.round())).tabular().nowrap());
        div().relative().flex_none().child(
            effect(percent)
                .opacity(shown)
                .transform(Transform::new().translate(away, 0.)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Modifiers, Render, TestAppContext, VisualTestContext};

    struct Stage {
        /// What the app says the vote is, if it keeps it.
        value: Option<Option<SharedString>>,
        default: Option<SharedString>,
        heard: Vec<SharedString>,
    }

    impl Render for Stage {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let this = cx.entity();
            let mut poll = PollVote::new("poll")
                .options([
                    PollOption::new("a", "First", 20_000_000),
                    PollOption::new("b", "Second", 1),
                ])
                .on_change(move |id, _, cx| this.update(cx, |this, _| this.heard.push(id.clone())));
            poll.value = self.value.clone();
            poll.default_value = self.default.clone();
            div().size_full().child(poll)
        }
    }

    fn stage(
        value: Option<Option<SharedString>>,
        default: Option<SharedString>,
        cx: &mut TestAppContext,
    ) -> (gpui::Entity<Stage>, &mut VisualTestContext) {
        cx.update(crate::init);
        cx.update(|cx| cx.set_reduce_motion(true));
        let (stage, cx) = cx.add_window_view(|_, _| Stage {
            value,
            default,
            heard: Vec::new(),
        });
        cx.simulate_accessibility_activation();
        (stage, cx)
    }

    /// Presses the option in row `at`.
    fn press(at: usize, cx: &mut VisualTestContext) {
        let row = point(px(100.), px(20. + 48. * at as f32));
        cx.simulate_click(row, Modifiers::default());
        cx.run_until_parked();
    }

    /// What assistive technology sees.
    fn seen(cx: &mut VisualTestContext) -> String {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        cx.update(|window, _| window.debug_a11y_tree_json())
            .unwrap()
    }

    #[gpui::test]
    fn it_keeps_its_own_vote(cx: &mut TestAppContext) {
        let (stage, cx) = stage(None, Some("a".into()), cx);
        let tree = seen(cx);
        assert!(!tree.contains("You voted"), "an old vote is no news");
        assert!(tree.contains("20000002 votes"), "{tree}");
        press(0, cx);
        press(1, cx);
        press(1, cx);
        stage.read_with(cx, |stage, _| assert_eq!(stage.heard, ["b"]));
        assert!(seen(cx).contains("You voted for Second"));
    }

    #[gpui::test]
    fn the_app_decides_when_it_keeps_the_vote(cx: &mut TestAppContext) {
        let (stage, cx) = stage(Some(None), None, cx);
        press(0, cx);
        assert!(!seen(cx).contains("You voted"));
        stage.update(cx, |stage, cx| {
            assert_eq!(stage.heard, ["a"]);
            stage.value = Some(Some("b".into()));
            cx.notify();
        });
        assert!(seen(cx).contains("You voted for Second"));
    }

    fn options(votes: &[u64]) -> Vec<PollOption> {
        let option = |(id, votes): (usize, &u64)| PollOption::new(id.to_string(), "", *votes);
        votes.iter().enumerate().map(option).collect()
    }

    #[test]
    fn the_viewers_vote_counts() {
        let options = options(&[1, 2]);
        assert_eq!(shares(&options, None).1, 3);
        assert_eq!(shares(&options, Some(&"0".into())), (vec![50., 50.], 4));
    }

    #[test]
    fn an_empty_poll_has_no_shares() {
        assert_eq!(shares(&options(&[0, 0]), None), (vec![0., 0.], 0));
        assert_eq!(shares(&[], None), (vec![], 0));
    }

    #[test]
    fn the_choice_leads_the_wave() {
        assert_eq!(
            [0, 1, 2, 3].map(|index| order(index, Some(2))),
            [1, 2, 0, 3]
        );
    }
}
