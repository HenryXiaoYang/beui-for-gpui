//! Message Scroller.

mod preview;
mod rows;
mod scroll;

pub use preview::{MessageFrom, TranscriptEntry};
#[cfg(any(feature = "message", feature = "message-bubble"))]
pub(crate) use rows::settled;

use crate::{
    Transform,
    interaction::focus_visible,
    prelude::*,
    preview_rail::{PreviewRail, PreviewSide},
    tooltip::Tooltip,
};
use gpui::{CursorStyle, Entity, KeyDownEvent, Role};
use rows::{OnFollowChange, RenderRow, Rows, report};
use scroll::{Goal, Scroll};
use std::rc::Rc;

type Transcript = Rc<dyn Fn(usize) -> TranscriptEntry>;

/// The jump button rises in from the bottom edge and drops back out, faster.
const JUMP_IN: Transition = Transition::tween(0.2, Ease::OUT);
const JUMP_OUT: Transition = Transition::tween(0.14, Ease::OUT);
/// The slot of a message in the rail.
const RAIL_SLOT: f32 = 14.;
/// The room beside the messages that a scrollbar would take: `scrollbar-gutter: stable`.
const GUTTER: f32 = 15.;
/// The room for the rail beside the messages.
const RAIL_WIDTH: f32 = 40.;

/// A conversation that scrolls. It stays at the end while messages stream in, stops following when
/// the reader scrolls up, and offers a button back to the latest message then.
///
/// It draws only the messages in view, so it takes thousands of them. A message that is scrolled
/// far away therefore loses the state its components keep themselves, such as whether a disclosure
/// is open; control what has to last. Entrances don't play again.
///
/// It fills its parent, or takes the size it is given.
///
/// ```
/// # use beui::{message_scroller::MessageScroller, prelude::*};
/// # struct ChatMessage { id: usize, text: SharedString }
/// # fn conversation(messages: std::rc::Rc<Vec<ChatMessage>>) -> impl IntoElement {
/// let ids: Vec<_> = messages.iter().map(|message| message.id).collect();
/// MessageScroller::new("conversation")
///     .messages(ids, move |index, _, _| {
///         let message = &messages[index];
///         div().child(text(message.text.clone()))
///     })
///     .gap(px(16.))
///     .padding(px(12.), px(16.))
/// # }
/// ```
#[derive(IntoElement)]
pub struct MessageScroller {
    id: ElementId,
    keys: Vec<ElementId>,
    render: Option<RenderRow>,
    gap: Pixels,
    padding: [Pixels; 2],
    follow_output: bool,
    follow_threshold: Pixels,
    smooth: bool,
    on_follow_change: Option<OnFollowChange>,
    label: SharedString,
    busy: bool,
    transcript: Option<Transcript>,
    navigation_label: SharedString,
    jump_button: bool,
    jump_label: SharedString,
    style: StyleRefinement,
}

impl MessageScroller {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            keys: Vec::new(),
            render: None,
            gap: px(0.),
            padding: [px(0.); 2],
            follow_output: true,
            follow_threshold: px(56.),
            smooth: true,
            on_follow_change: None,
            label: "Conversation".into(),
            busy: false,
            transcript: None,
            navigation_label: "Message navigation".into(),
            jump_button: true,
            jump_label: "Jump to latest".into(),
            style: StyleRefinement::default(),
        }
    }

    /// The messages, as an id for each and a function that draws the one at an index. Ids must be
    /// unique and stay with their message, also when older ones are loaded in front.
    pub fn messages<E: IntoElement>(
        mut self,
        ids: impl IntoIterator<Item = impl Into<ElementId>>,
        render: impl Fn(usize, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.keys = ids.into_iter().map(Into::into).collect();
        self.render = Some(Rc::new(move |index, window, cx| {
            render(index, window, cx).into_any_element()
        }));
        self
    }

    /// The space between messages.
    pub fn gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.gap = gap.into();
        self
    }

    /// The space around the messages, which scrolls along: left and right, and over and under.
    pub fn padding(mut self, x: impl Into<Pixels>, y: impl Into<Pixels>) -> Self {
        self.padding = [x.into(), y.into()];
        self
    }

    /// Keeps streamed output in view while the reader is near the end. On by default.
    pub fn follow_output(mut self, follow: bool) -> Self {
        self.follow_output = follow;
        self
    }

    /// The distance from the end that still counts as following. 56px by default.
    pub fn follow_threshold(mut self, distance: impl Into<Pixels>) -> Self {
        self.follow_threshold = distance.into();
        self
    }

    /// Whether to scroll to growing content smoothly rather than at once. On by default.
    pub fn smooth(mut self, smooth: bool) -> Self {
        self.smooth = smooth;
        self
    }

    /// Called when the reader leaves the live edge or comes back to it.
    pub fn on_follow_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_follow_change = Some(Rc::new(handler));
        self
    }

    /// Names the conversation for assistive technology. "Conversation" by default.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Tells assistive technology that more of a message is on its way.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Adds a rail with a tick for each message, to preview it and to go there. `transcript` says
    /// who sent the message at an index, and what it says.
    pub fn rail(mut self, transcript: impl Fn(usize) -> TranscriptEntry + 'static) -> Self {
        self.transcript = Some(Rc::new(transcript));
        self
    }

    /// Names the rail for assistive technology. "Message navigation" by default.
    pub fn navigation_label(mut self, label: impl Into<SharedString>) -> Self {
        self.navigation_label = label.into();
        self
    }

    /// Whether to show a button back to the latest message once the reader has scrolled up. On by
    /// default.
    pub fn jump_button(mut self, show: bool) -> Self {
        self.jump_button = show;
        self
    }

    /// The tooltip and name of that button. "Jump to latest" by default.
    pub fn jump_label(mut self, label: impl Into<SharedString>) -> Self {
        self.jump_label = label.into();
        self
    }
}

impl Styled for MessageScroller {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

struct State {
    scroll: Entity<Scroll>,
    follow_output: bool,
}

/// The messages the rail has room for. It is centred, so these are the middle ones.
fn rail_range(count: usize, height: f32) -> std::ops::Range<usize> {
    let fit = (height / RAIL_SLOT).max(0.).ceil() as usize + 2;
    // An even number is left out, or the ones that stay would not be in the middle.
    let hidden = count.saturating_sub(fit) / 2;
    hidden..count - hidden
}

/// How far a key scrolls, given the height of the view.
fn key_distance(event: &KeyDownEvent, view: f32) -> Option<f32> {
    const LINE: f32 = 40.;
    const PAGE: f32 = 0.875;
    let modifiers = event.keystroke.modifiers;
    if modifiers.control || modifiers.alt || modifiers.platform {
        return None;
    }
    Some(match event.keystroke.key.as_str() {
        "up" => -LINE,
        "down" => LINE,
        "pageup" => -PAGE * view,
        "pagedown" => PAGE * view,
        "space" if modifiers.shift => -PAGE * view,
        "space" => PAGE * view,
        "home" => f32::NEG_INFINITY,
        "end" => f32::INFINITY,
        _ => return None,
    })
}

impl RenderOnce for MessageScroller {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let now = motion::now(cx);
            let follow = self.follow_output;
            let smooth = self.smooth && !motion::reduced_motion(cx);
            let state = window.use_keyed_state("state", cx, |_, cx| State {
                scroll: cx.new(|_| Scroll::new(follow)),
                follow_output: follow,
            });
            let scroll = state.read(cx).scroll.clone();
            let turned = state.update(cx, |state, _| {
                std::mem::replace(&mut state.follow_output, follow) != follow
            });
            let (changed, following, overflowing, view) = scroll.update(cx, |scroll, _| {
                scroll.gap = self.gap.into();
                scroll.threshold = self.follow_threshold.into();
                let changed = scroll.sync(&self.keys, now);
                if turned {
                    scroll.set_following(follow);
                    if follow {
                        scroll.go(Goal::End, false, false, now);
                    }
                }
                let overflowing =
                    scroll.view > 0. && scroll.max_offset() > 1. && scroll.rows.len() > 1;
                (changed, scroll.following, overflowing, scroll.view)
            });

            let theme = *cx.theme();
            let focus = window
                .use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
                .read(cx)
                .clone();
            let ringed = focus_visible("ring", &focus, window, cx);
            let railed = self.transcript.is_some() && overflowing;
            let [x, y] = self.padding;
            let mut padding = StyleRefinement::default().px(x).py(y);
            if railed {
                padding = padding.pr(px(RAIL_WIDTH));
            } else if self.transcript.is_none() {
                padding = padding.pr(x + px(GUTTER));
            }
            let rows = self.render.map(|render| Rows {
                scroll: scroll.clone(),
                render,
                smooth,
                follow,
                on_follow_change: self.on_follow_change.clone(),
                style: padding,
                changed,
            });
            let viewport = div()
                .id("viewport")
                .track_focus(&focus)
                .role(Role::Log)
                .aria_label(self.label)
                .aria({
                    let busy = self.busy;
                    move |node| {
                        node.set_live(gpui::accesskit::Live::Polite);
                        if busy {
                            node.set_busy();
                        }
                    }
                })
                .relative()
                .size_full()
                .on_key_down({
                    let scroll = scroll.clone();
                    move |event, window, cx| {
                        let focused = window.focused(cx);
                        scroll.update(cx, |scroll, cx| {
                            // Keys that are for something in a message are not for scrolling.
                            let own = focused.as_ref() == Some(&focus)
                                || scroll
                                    .rows
                                    .iter()
                                    .any(|row| row.focus.is_some() && row.focus == focused);
                            let distance = key_distance(event, scroll.view).filter(|_| own);
                            if let Some(distance) = distance {
                                let goal = scroll.key_goal(distance);
                                scroll.go(goal, smooth, true, motion::now(cx));
                                cx.stop_propagation();
                                cx.notify();
                            }
                        });
                    }
                })
                .when(ringed, |this| {
                    this.child(box_shadow(px(0.), [ring(2., theme.ring).inset()]))
                })
                .children(rows);

            let go = {
                let (scroll, on_follow_change) = (scroll.clone(), self.on_follow_change);
                move |goal: Goal, window: &mut Window, cx: &mut App| {
                    let following = goal == Goal::End;
                    let turned = scroll.update(cx, |scroll, cx| {
                        cx.notify();
                        scroll.go(goal, smooth, false, motion::now(cx));
                        scroll.set_following(following)
                    });
                    if turned {
                        report(&on_follow_change, following, window, cx);
                    }
                }
            };

            let content = match self.transcript {
                None => viewport.into_any_element(),
                Some(transcript) => {
                    let count = self.keys.len();
                    let range = if railed {
                        rail_range(count, view)
                    } else {
                        0..0
                    };
                    let names: Vec<_> = self.keys[range.clone()]
                        .iter()
                        .map(|key| SharedString::from(key.to_string()))
                        .collect();
                    let items = range.clone().zip(&names).map(|(index, name)| {
                        preview::rail_item(name.clone(), index, count, &*transcript)
                    });
                    let active = scroll.read(cx).active.clone();
                    let active = self.keys[range.clone()]
                        .iter()
                        .position(|key| Some(key) == active.as_ref());
                    let rail = PreviewRail::new("rail")
                        .compact()
                        .label(self.navigation_label)
                        .items(items)
                        .item_size(px(RAIL_SLOT))
                        .preview_side(PreviewSide::Before)
                        .render_preview(preview::card)
                        .h_full()
                        .min_h_0()
                        .overflow_hidden()
                        .child(viewport);
                    let rail = match active {
                        Some(active) => rail.highlight_active().active_id(names[active].clone()),
                        None => rail,
                    };
                    let (go, scroll) = (go.clone(), scroll.clone());
                    rail.on_item_select(move |item, window, cx| {
                        let Some(index) = names.iter().position(|name| name == item.id()) else {
                            return;
                        };
                        let index = range.start + index;
                        scroll.update(cx, |scroll, _| {
                            scroll.active = scroll.rows.get(index).map(|row| row.key.clone());
                        });
                        let last = index + 1 == count;
                        go(if last { Goal::End } else { Goal::Row(index) }, window, cx);
                    })
                    .into_any_element()
                }
            };

            let shown = self.jump_button && follow && !following;
            let jump = presence("jump", shown, JUMP_IN, JUMP_OUT, window, cx).map(|presence| {
                let rise = if motion::reduced_motion(cx) {
                    0.
                } else {
                    1. - presence.progress
                };
                let button = jump_button(
                    self.jump_label,
                    move |window, cx| {
                        go(Goal::End, window, cx);
                    },
                    window,
                    cx,
                );
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_3()
                    .flex()
                    .justify_center()
                    .child(
                        effect(button).opacity(presence.progress).transform(
                            Transform::new()
                                .translate(0., 8. * rise)
                                .scale(1. - 0.05 * rise),
                        ),
                    )
            });
            let mut root = div().id(id).relative().size_full().min_h_0();
            root.style().refine(&self.style);
            root.child(content).children(jump)
        })
    }
}

fn jump_button(
    label: SharedString,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let theme = *cx.theme();
    let pointer = pointer("jump-pointer", window, cx);
    let color = if pointer.hovered {
        theme.foreground
    } else {
        theme.muted_foreground
    };
    let color = animated("jump-color", color, Transition::CSS, window, cx);
    let focus = window
        .use_keyed_state("jump-focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone();
    let ringed = focus_visible("jump-ring", &focus, window, cx);
    let mut shadows = vec![shadow(0., 8., 24., -8., gpui::black().opacity(0.16))];
    if ringed {
        shadows.insert(0, ring(2., theme.ring));
    }
    let pressed = pointer.pressed && pointer.hovered;
    let button = pointer
        .track(div().id("jump"))
        .track_focus(&focus)
        .role(Role::Button)
        .aria_label(label.clone())
        .cursor(CursorStyle::PointingHand)
        .occlude()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .size_8()
        .rounded_full()
        .border_1()
        .border_color(theme.border_strong)
        .bg(theme.card)
        .text_color(color)
        .child(box_shadow(px(16.), shadows).border(1.))
        .child(lucide::ARROW_DOWN.size_4())
        .on_click(move |_, window, cx| on_click(window, cx));
    let scale = if pressed { 0.97 } else { 1. };
    Tooltip::new("jump-tip")
        .label(label)
        .child(effect(button).transform(Transform::new().scale(scale)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rail_shows_the_middle_messages() {
        assert_eq!(rail_range(10, 440.), 0..10);
        assert_eq!(rail_range(0, 440.), 0..0);
        let range = rail_range(5_000, 440.);
        assert!(range.len() < 40 && range.len() as f32 * RAIL_SLOT > 440.);
        assert_eq!(range.start, 5_000 - range.end);
        let odd = rail_range(5_001, 440.);
        assert_eq!(odd.start, 5_001 - odd.end);
    }
}
