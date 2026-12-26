use super::clamped::Clamped;
use crate::{
    interaction::focus_visible,
    motion::{SPRING_SWAP, elapsed},
    prelude::*,
    shared::agent::use_lasting_state,
    text::Text,
};
use gpui::{CursorStyle, Entity, Role, canvas, linear_color_stop, linear_gradient};
use std::rc::Rc;

type OnOpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Expanded text is wiped in from top to bottom, quick enough to read straight on.
const REVEAL_SECONDS: f32 = 0.32;
/// Cut text stays solid to here, as a share of its height, and fades out by the bottom.
const CLAMP_SOLID: f32 = 0.68;
/// How soft the moving edge of the wipe is, as a share of the text's height.
const WIPE_EDGE: f32 = 0.12;

/// Long text that is cut after a few lines until it is asked for in full.
///
/// Give it plain text with [`paragraph`](Self::paragraph), which it cuts with an ellipsis. It can
/// have children instead, which it cuts at the same height.
///
/// ```
/// # use beui::{message_bubble::MessageBubbleCollapsible, prelude::*};
/// MessageBubbleCollapsible::new("summary")
///     .collapsed_lines(3)
///     .paragraph(text("The release is ready for a focused rollout."))
///     .paragraph(text("Before publishing, run the accessibility suite once more."));
/// ```
#[derive(IntoElement)]
pub struct MessageBubbleCollapsible {
    id: ElementId,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OnOpenChange>,
    collapsed_lines: usize,
    paragraph_gap: Pixels,
    more_label: SharedString,
    less_label: SharedString,
    paragraphs: Vec<Text>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl MessageBubbleCollapsible {
    /// Shows four lines and a button for the rest, which is there also when the text fits. `id` is
    /// unique among its siblings, and whether it is open is kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: None,
            default_open: false,
            on_open_change: None,
            collapsed_lines: 4,
            paragraph_gap: px(8.),
            more_label: "Show more".into(),
            less_label: "Show less".into(),
            paragraphs: Vec::new(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Makes it controlled: the full text shows exactly while this is `true`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether the full text shows at first.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Called with the new state when the button is pressed.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Lines shown while collapsed. 4 by default.
    pub fn collapsed_lines(mut self, lines: usize) -> Self {
        self.collapsed_lines = lines.max(1);
        self
    }

    /// Adds a paragraph of text. All paragraphs share the lines that show while collapsed.
    pub fn paragraph(mut self, paragraph: Text) -> Self {
        let id = ("paragraph", self.paragraphs.len());
        self.paragraphs.push(paragraph.id(id));
        self
    }

    /// Adds many paragraphs, each as [`paragraph`](Self::paragraph) does.
    pub fn paragraphs(self, paragraphs: impl IntoIterator<Item = Text>) -> Self {
        paragraphs.into_iter().fold(self, Self::paragraph)
    }

    /// The space between paragraphs. 8px by default.
    pub fn paragraph_gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.paragraph_gap = gap.into();
        self
    }

    /// The button's text while collapsed. "Show more" by default.
    pub fn more_label(mut self, label: impl Into<SharedString>) -> Self {
        self.more_label = label.into();
        self
    }

    /// The button's text while expanded. "Show less" by default.
    pub fn less_label(mut self, label: impl Into<SharedString>) -> Self {
        self.less_label = label.into();
        self
    }
}

impl ParentElement for MessageBubbleCollapsible {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for MessageBubbleCollapsible {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

struct State {
    open: bool,
    /// The height of the text while it was last cut.
    clamped: Pixels,
    /// How often it was opened, from where the wipe starts anew.
    opened: usize,
}

/// Where the mask stops being solid and where it is clear, as shares of the text's height.
/// `clamped` is where the cut text ended, so the lines already on screen never blink.
fn wipe(clamped: f32, progress: f32) -> [f32; 2] {
    let start = (clamped - WIPE_EDGE).min(1.);
    let solid = start + (1. - start) * progress;
    [solid, solid + WIPE_EDGE]
}

impl RenderOnce for MessageBubbleCollapsible {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let theme = *cx.theme();
            let default_open = self.open.unwrap_or(self.default_open);
            let own = use_lasting_state("open", window, cx, |_, _| default_open);
            let open = self.open.unwrap_or(*own.read(cx));
            let state = window.use_keyed_state("state", cx, |_, _| State {
                open,
                clamped: px(0.),
                opened: 0,
            });
            let (opened, clamped) = state.update(cx, |state, _| {
                state.opened += usize::from(open && !state.open);
                state.open = open;
                (state.opened, state.clamped)
            });
            let reduce = motion::reduced_motion(cx);
            let run_for = if opened > 0 { REVEAL_SECONDS } else { 0. };
            let wiped = elapsed("wipe", opened, Some(run_for), window, cx);
            let wiped = Ease::OUT.at((wiped / REVEAL_SECONDS).min(1.));
            let moving = open && opened > 0 && !reduce && wiped < 1. && clamped > px(0.);

            let limit = (!open).then_some(self.collapsed_lines);
            let line_height = window.text_style().line_height_in_pixels(window.rem_size());
            let measured = watch_height(open, &state);
            let text = div()
                .relative()
                .w_full()
                .when(!self.children.is_empty(), |this| {
                    this.when_some(limit, |this, lines| {
                        this.max_h(line_height * lines as f32).overflow_hidden()
                    })
                    .children(self.children)
                })
                .when(!self.paragraphs.is_empty(), |this| {
                    this.child(Clamped {
                        paragraphs: self.paragraphs,
                        gap: self.paragraph_gap.into(),
                        limit,
                    })
                })
                .child(measured);
            let mut text = effect(text);
            if !open || moving {
                let mask = canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        let height = f32::from(bounds.size.height).max(1.);
                        let [solid, clear] = match open {
                            false => [CLAMP_SOLID, 1.],
                            true => wipe(f32::from(clamped) / height, wiped),
                        };
                        let gradient = linear_gradient(
                            180.,
                            linear_color_stop(gpui::black(), solid),
                            linear_color_stop(gpui::transparent_black(), clear),
                        );
                        window.paint_quad(gpui::fill(bounds, gradient));
                    },
                );
                text = text.mask(mask.size_full());
            }

            let turn = if open { 180. } else { 0. };
            let spring = if reduce {
                Transition::NONE
            } else {
                SPRING_SWAP
            };
            let turn = animated("chevron", turn, spring, window, cx);
            let pointer = pointer("pointer", window, cx);
            let (color, fill) = if pointer.hovered {
                (theme.foreground, theme.muted)
            } else {
                (theme.muted_foreground, alpha(theme.muted, 0.))
            };
            let color = animated("color", color, Transition::CSS, window, cx);
            let fill = animated("fill", fill, Transition::CSS, window, cx);
            let focus = window
                .use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
                .read(cx)
                .clone();
            let ringed = focus_visible("ring", &focus, window, cx);
            let label = if open {
                self.less_label
            } else {
                self.more_label
            };
            let toggle = {
                let (controlled, on_open_change) = (self.open.is_some(), self.on_open_change);
                move |window: &mut Window, cx: &mut App| {
                    if !controlled {
                        own.write(cx, !open);
                    }
                    if let Some(on_open_change) = &on_open_change {
                        on_open_change(!open, window, cx);
                    }
                }
            };
            let button = pointer
                .track(div().id("toggle"))
                .track_focus(&focus)
                .role(Role::Button)
                .aria_label(label.clone())
                .aria_expanded(open)
                .cursor(CursorStyle::PointingHand)
                .relative()
                .mt_2()
                .h_7()
                .flex()
                .items_center()
                .gap_1()
                .px_2()
                .rounded_full()
                .bg(fill)
                .type_xs()
                .medium()
                .text_color(color)
                .when(ringed, |this| {
                    this.child(box_shadow(px(14.), [ring(2., theme.ring)]))
                })
                .child(text_label(label))
                .child(lucide::CHEVRON_DOWN.size_3p5().rotate(turn))
                .on_click(move |_, window, cx| toggle(window, cx));
            let mut root = div().id(id).w_full().flex().flex_col().items_start();
            root.style().refine(&self.style);
            root.child(text).child(button)
        })
    }
}

fn text_label(label: SharedString) -> Text {
    text(label).nowrap()
}

/// Notes how high the text is while it is cut.
fn watch_height(open: bool, state: &Entity<State>) -> impl IntoElement + use<> {
    let state = state.clone();
    canvas(
        move |bounds, _, cx| {
            if !open {
                state.update(cx, |state, _| state.clamped = bounds.size.height);
            }
        },
        |_, _, _, _| {},
    )
    .cover()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wipe_goes_from_the_cut_to_past_the_end() {
        let [solid, clear] = wipe(0.4, 0.);
        assert!((solid - 0.28).abs() < 1e-6 && (clear - 0.4).abs() < 1e-6);
        assert_eq!(wipe(0.4, 1.), [1., 1. + WIPE_EDGE]);
        // Text that was not cut has nothing to reveal.
        assert_eq!(wipe(1.5, 0.), [1., 1. + WIPE_EDGE]);
    }
}
