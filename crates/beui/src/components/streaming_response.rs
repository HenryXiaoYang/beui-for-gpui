//! An answer that is being written, and what can be done with it once it is there.

#[cfg(test)]
mod tests;

pub use crate::citations::CitationItem;
pub use crate::shared::agent::ResponseText;

use crate::{
    Transform,
    citations::{CitationList, CitationStack},
    interaction::focus_visible,
    motion::SPRING_SWAP,
    prelude::*,
    shared::agent::{
        Action, CodeLanguage, CodeRows, Disclosure, Flow, OnCopy, Openness, Toggle, copy_state,
        highlight, icon_swap, provide, scroller, use_lasting_state,
    },
    text::{self, LIVE},
};
use gpui::{Role, accesskit::Live};
use std::rc::Rc;

/// How far a [`StreamingResponse`] has come, which decides which buttons it shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StreamingResponseStatus {
    /// More is coming. The actions wait for the end.
    #[default]
    Streaming,
    /// All of it is there. It can be copied, tried again and rated.
    Complete,
    /// It stopped early. It can be copied and tried again, but not rated.
    Error,
}

/// What a reader thinks of an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResponseFeedback {
    /// A thumb up: it helped.
    Up,
    /// A thumb down: it didn't help.
    Down,
}

/// The words of a [`StreamingResponse`]. `{count}` stands for the number of sources.
#[derive(Clone, Debug)]
pub struct StreamingResponseLabels {
    /// Name of the copy button for screen readers, "Copy response" by default.
    pub copy: SharedString,
    /// Name of the copy button for screen readers just after a press, "Copied" by default.
    pub copied: SharedString,
    /// Name of the retry button for screen readers, "Retry response" by default.
    pub retry: SharedString,
    /// Name of the thumb up for screen readers, "Helpful" by default.
    pub helpful: SharedString,
    /// Name of the thumb down for screen readers, "Not helpful" by default.
    pub not_helpful: SharedString,
    /// On the button that unfolds a single source, "{count} source" by default.
    pub source: SharedString,
    /// On the button that unfolds more than one source, "{count} sources" by default.
    pub sources: SharedString,
}

impl Default for StreamingResponseLabels {
    fn default() -> Self {
        Self {
            copy: "Copy response".into(),
            copied: "Copied".into(),
            retry: "Retry response".into(),
            helpful: "Helpful".into(),
            not_helpful: "Not helpful".into(),
            source: "{count} source".into(),
            sources: "{count} sources".into(),
        }
    }
}

enum Block {
    Paragraph(ResponseText),
    List {
        numbered: bool,
        items: Vec<ResponseText>,
    },
    Code(SharedString),
}

type OnFeedbackChange = Rc<dyn Fn(Option<ResponseFeedback>, &mut Window, &mut App)>;

/// An answer, with buttons to copy, retry and rate it and its sources once it is complete.
///
/// Give it the whole answer so far on every render. Only the lines that changed are laid out, and
/// only those in view are drawn, so long answers stay cheap.
///
/// Set [`status`](Self::status) to `Streaming` while text comes in and to `Complete` after it. The
/// [guide](https://github.com/HenryXiaoYang/beui-for-gpui/blob/HEAD/docs/GUIDE.md#a-chat-that-streams)
/// has a whole chat with a task that writes the answer and a button that stops it.
///
/// ```
/// # use beui::streaming_response::{ResponseText, StreamingResponse, StreamingResponseStatus};
/// StreamingResponse::new("answer")
///     .status(StreamingResponseStatus::Complete)
///     .paragraph("A list keeps its shape:")
///     .list([
///         "First".into(),
///         ResponseText::new().text("then ").code("second"),
///         ResponseText::new().text("and ").link("a page", "https://beui.dev"),
///     ])
///     .code_block("let done = true;")
///     .copy_text("A list keeps its shape: ..");
/// ```
#[derive(IntoElement)]
pub struct StreamingResponse {
    id: ElementId,
    blocks: Vec<Block>,
    children: Vec<AnyElement>,
    status: StreamingResponseStatus,
    copy_text: Option<SharedString>,
    on_copy: Option<OnCopy>,
    on_retry: Option<OnCopy>,
    sources: Vec<CitationItem>,
    sources_openness: Openness,
    source_id_prefix: Option<SharedString>,
    feedback: Option<Option<ResponseFeedback>>,
    default_feedback: Option<ResponseFeedback>,
    on_feedback_change: Option<OnFeedbackChange>,
    announce: bool,
    show_actions: bool,
    labels: StreamingResponseLabels,
    style: StyleRefinement,
}

impl StreamingResponse {
    /// `id` is unique among its siblings: the rating is kept under it. It is empty and streaming,
    /// without buttons.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            blocks: Vec::new(),
            children: Vec::new(),
            status: StreamingResponseStatus::default(),
            copy_text: None,
            on_copy: None,
            on_retry: None,
            sources: Vec::new(),
            sources_openness: Openness::default(),
            source_id_prefix: None,
            feedback: None,
            default_feedback: None,
            on_feedback_change: None,
            announce: true,
            show_actions: true,
            labels: StreamingResponseLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Adds a paragraph. Children come after everything that is added like this.
    pub fn paragraph(mut self, text: impl Into<ResponseText>) -> Self {
        self.blocks.push(Block::Paragraph(text.into()));
        self
    }

    /// Adds a list with bullets.
    pub fn list(mut self, items: impl IntoIterator<Item = ResponseText>) -> Self {
        self.blocks.push(Block::List {
            numbered: false,
            items: items.into_iter().collect(),
        });
        self
    }

    /// Adds a list numbered from 1.
    pub fn numbered_list(mut self, items: impl IntoIterator<Item = ResponseText>) -> Self {
        self.blocks.push(Block::List {
            numbered: true,
            items: items.into_iter().collect(),
        });
        self
    }

    /// Adds plain code in a box. For colors, add a [`CodeBlock`](crate::code_block) as a child.
    pub fn code_block(mut self, code: impl Into<SharedString>) -> Self {
        self.blocks.push(Block::Code(code.into()));
        self
    }

    /// How far the answer has come. [`StreamingResponseStatus::Streaming`] by default, which hides
    /// the buttons and sources, so set it for an old answer too.
    pub fn status(mut self, status: StreamingResponseStatus) -> Self {
        self.status = status;
        self
    }

    /// Shows a button that copies this, unless it is empty.
    pub fn copy_text(mut self, text: impl Into<SharedString>) -> Self {
        self.copy_text = Some(text.into()).filter(|text: &SharedString| !text.is_empty());
        self
    }

    /// Called when the copy button is pressed, in place of copying the
    /// [`copy_text`](Self::copy_text). Shows that button too.
    pub fn on_copy(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_copy = Some(Rc::new(handler));
        self
    }

    /// Called when the retry button is pressed, which only shows with this.
    pub fn on_retry(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_retry = Some(Rc::new(handler));
        self
    }

    /// Adds one source, which a button counts and unfolds.
    pub fn source(self, source: CitationItem) -> Self {
        self.sources([source])
    }

    /// Adds sources, which a button counts and unfolds.
    pub fn sources(mut self, sources: impl IntoIterator<Item = CitationItem>) -> Self {
        self.sources.extend(sources);
        self
    }

    /// Whether the sources show, for controlled use.
    pub fn sources_open(mut self, open: bool) -> Self {
        self.sources_openness.open = Some(open);
        self
    }

    /// Whether the sources show at first when this keeps that state itself.
    pub fn default_sources_open(mut self, open: bool) -> Self {
        self.sources_openness.default_open = open;
        self
    }

    /// Called when the sources show or fold, or ask to when controlled.
    pub fn on_sources_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.sources_openness.on_open_change = Some(Rc::new(handler));
        self
    }

    /// What [`Citation`](crate::citations::Citation)s in the text call the sources by. Must be
    /// unique in the app.
    pub fn source_id_prefix(mut self, prefix: impl Into<SharedString>) -> Self {
        self.source_id_prefix = Some(prefix.into());
        self
    }

    /// The rating, for controlled use.
    pub fn feedback(mut self, feedback: Option<ResponseFeedback>) -> Self {
        self.feedback = Some(feedback);
        self
    }

    /// The rating at first when this keeps it itself.
    pub fn default_feedback(mut self, feedback: ResponseFeedback) -> Self {
        self.default_feedback = Some(feedback);
        self
    }

    /// Called with the new rating, or `None` when it is taken back.
    pub fn on_feedback_change(
        mut self,
        handler: impl Fn(Option<ResponseFeedback>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_feedback_change = Some(Rc::new(handler));
        self
    }

    /// Whether assistive technology reads the answer out once it is complete. It does by default,
    /// if it saw it being written. A [`MessageScroller`](crate::message_scroller::MessageScroller)
    /// around it decides that instead.
    pub fn announce(mut self, announce: bool) -> Self {
        self.announce = announce;
        self
    }

    /// Whether the buttons and sources show once it is no longer streaming. They do by default.
    pub fn show_actions(mut self, show: bool) -> Self {
        self.show_actions = show;
        self
    }

    /// The names of the buttons in another language. English by default.
    pub fn labels(mut self, labels: StreamingResponseLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl ParentElement for StreamingResponse {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for StreamingResponse {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for StreamingResponse {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        crate::scope::scoped(id.clone(), window, |window| {
            let (live, news) = self.news(window, cx);
            let read_by_blocks = self.blocks.is_empty();
            let blocks = std::mem::take(&mut self.blocks).into_iter().enumerate();
            let blocks: Vec<_> = blocks
                .map(|(nth, block)| block.render(nth, window, cx))
                .collect();
            // Not a flex column, which takes far longer to lay out in answers of a thousand blocks.
            let blocks = blocks.into_iter().chain(self.children.drain(..));
            let blocks = blocks.enumerate();
            let busy = self.status == StreamingResponseStatus::Streaming;
            let content = div()
                .id("content")
                .role(Role::Group)
                .aria(move |node| {
                    if let Some(news) = news {
                        node.set_value(news);
                        node.set_live(Live::Polite);
                    }
                    if busy {
                        node.set_busy();
                    }
                })
                .type_px(14., 24.)
                .text_color(alpha(cx.theme().foreground, 0.9))
                .children(
                    blocks.map(|(nth, block)| div().when(nth > 0, |this| this.mt_3()).child(block)),
                );
            let content = provide(
                &LIVE,
                Some(if read_by_blocks { live } else { Live::Off }),
                content,
            );
            let footer = self.footer(window, cx);
            let mut root = div().id(id).w_full();
            root.style().refine(&self.style);
            root.child(content).children(footer)
        })
    }
}

impl Block {
    fn render(self, nth: usize, window: &mut Window, cx: &mut App) -> AnyElement {
        let id = ("block", nth);
        match self {
            Self::Paragraph(text) => Flow::new(id, text).into_any_element(),
            Self::List { numbered, items } => {
                let items = items.into_iter().enumerate().map(|(nth, item)| {
                    let mark = if numbered {
                        number(nth + 1).into_any_element()
                    } else {
                        bullet().into_any_element()
                    };
                    div()
                        .id(nth)
                        .role(Role::ListItem)
                        .relative()
                        .pl_5()
                        .child(mark)
                        .child(Flow::new("text", item))
                });
                let list = div().id(id).role(Role::List).flex().flex_col().gap_1();
                list.children(items).into_any_element()
            }
            Self::Code(code) => window.with_id(id, |window| {
                let theme = *cx.theme();
                // A line of code in a line of text, whose baseline is half a pixel lower.
                let rows = CodeRows::new("rows", highlight(&code, CodeLanguage::Text))
                    .type_px(14. * 0.9, 24.5)
                    .row(0., |_, code, _| {
                        let line = div().pt(px(0.5)).line_height(px(24.));
                        line.child(code).into_any_element()
                    });
                let area = div().id("code").p_3().child(rows);
                scroller(false, window, cx)
                    .wrap(area, f32::MAX)
                    .id(id)
                    .rounded(px(12.))
                    .border_1()
                    .border_color(theme.border)
                    .bg(alpha(theme.muted, 0.45))
                    .into_any_element()
            }),
        }
    }
}

/// Where Chrome puts the bullet of 14px text.
fn bullet() -> impl IntoElement {
    crate::vector::drawing(|bounds, window, _| {
        let color = window.text_style().color;
        let circle = crate::vector::SvgPath::builder()
            .move_to(-2.25, 0.)
            .arc_to(2.25, 2.25, false, true, [2.25, 0.])
            .arc_to(2.25, 2.25, false, true, [-2.25, 0.])
            .close()
            .build();
        let at = crate::vector::Placement::at(bounds.center(), 1.);
        circle.fill(at, color, window);
    })
    .absolute()
    .left(px(7.5))
    .top(px(10.))
    .size(px(4.5))
}

/// Ends, with a space, where the text begins.
fn number(number: usize) -> impl IntoElement {
    div()
        .absolute()
        .top_0()
        .left(px(-80.))
        .w(px(100.))
        .flex()
        .justify_end()
        .child(text(format!("{number}.\u{a0}")).tabular().nowrap())
}

impl StreamingResponse {
    /// Whether the answer is read out now, and what of it as one: its paragraphs each on their own
    /// would be read in any order.
    fn news(&self, window: &mut Window, cx: &mut App) -> (Live, Option<String>) {
        let busy = self.status == StreamingResponseStatus::Streaming;
        let written = window.use_keyed_state("written", cx, |_, _| false);
        if busy {
            written.update(cx, |written, _| *written = true);
        }
        let live = match text::live() {
            _ if busy => Live::Off,
            Some(live) => live,
            None if self.announce && *written.read(cx) => Live::Polite,
            None => Live::Off,
        };
        let news = (live != Live::Off && !self.blocks.is_empty()).then(|| {
            let blocks = self.blocks.iter().map(|block| match block {
                Block::Paragraph(text) => text.as_str().to_owned(),
                Block::List { items, .. } => {
                    let items: Vec<_> = items.iter().map(ResponseText::as_str).collect();
                    items.join("\n")
                }
                Block::Code(code) => code.to_string(),
            });
            blocks.collect::<Vec<_>>().join("\n")
        });
        (live, news)
    }

    fn footer(&mut self, window: &mut Window, cx: &mut App) -> Option<impl IntoElement + use<>> {
        let streaming = self.status == StreamingResponseStatus::Streaming;
        let complete = self.status == StreamingResponseStatus::Complete;
        let can_copy = self.copy_text.is_some() || self.on_copy.is_some();
        let some = can_copy || self.on_retry.is_some() || complete || !self.sources.is_empty();
        let shown = self.show_actions && !streaming && some;
        // What leaves goes as it was.
        let rated = window.use_keyed_state("rated", cx, |_, _| complete);
        let rated = rated.update(cx, |rated, _| {
            if shown {
                *rated = complete;
            }
            *rated
        });
        let reduce = motion::reduced_motion(cx);
        let transition = Transition::tween(if reduce { 0.12 } else { 0.22 }, Ease::OUT);
        let keys: &[()] = if shown { &[()] } else { &[] };
        let footer = motion::presence_list("footer", keys, transition, transition, window, cx);
        let footer = footer.into_iter().next()?;
        let open = footer.presence.open;
        let opacity = if footer.initial && open {
            1.
        } else {
            footer.presence.progress
        };
        // It comes up from 4px below, but leaves without moving.
        let y = if reduce || !open {
            0.
        } else {
            4. * (1. - opacity)
        };
        let toggle = std::mem::take(&mut self.sources_openness).resolve(window, cx);
        let row = div()
            .flex()
            .items_center()
            .gap_0p5()
            .children(self.copy_button(window, cx))
            .children(self.retry_button(window, cx))
            .children(rated.then(|| self.rating(window, cx)).into_iter().flatten())
            .children(self.sources_button(&toggle, window, cx));
        let sources = (!self.sources.is_empty()).then(|| {
            let mut list = CitationList::new("list").citations(self.sources.drain(..));
            if let Some(prefix) = self.source_id_prefix.take() {
                list = list.id_prefix(prefix);
            }
            let border = cx.theme().border;
            Disclosure::new("sources", toggle.open).keep().child(
                div()
                    .pt_2()
                    .child(list.rounded(px(16.)).border_1().border_color(border).p_2()),
            )
        });
        let content = div()
            .child(row)
            .children(sources)
            .when(!open, |this| this.child(div().cover().occlude()));
        let content = effect(content)
            .opacity(opacity)
            .transform(Transform::new().translate(0., y));
        Some(div().relative().mt_3().child(content))
    }

    fn copy_button(&mut self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        let on_copy = self.on_copy.take();
        if self.copy_text.is_none() && on_copy.is_none() {
            return None;
        }
        let state = copy_state(window, cx);
        let (key, label) = if state.copied {
            ("copied", self.labels.copied.clone())
        } else {
            ("copy", self.labels.copy.clone())
        };
        let icon = icon_swap("copy-icon", key, window, cx, |key, _, _| {
            if key == "copied" {
                lucide::CHECK.size_3p5()
            } else {
                lucide::COPY.size_3p5()
            }
        });
        let text = self.copy_text.clone();
        let copy = move |window: &mut Window, cx: &mut App| {
            state.copy(text.as_ref(), on_copy.as_ref(), window, cx);
        };
        Some(Action::new("copy", label).render(icon, copy, window, cx))
    }

    fn retry_button(&mut self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        let on_retry = self.on_retry.take()?;
        Some(Action::new("retry", self.labels.retry.clone()).render(
            lucide::ROTATE_CCW.size_3p5(),
            move |window, cx| on_retry(window, cx),
            window,
            cx,
        ))
    }

    /// The two buttons to rate it.
    fn rating(&mut self, window: &mut Window, cx: &mut App) -> [AnyElement; 2] {
        let own = use_lasting_state("feedback", window, cx, |_, _| self.default_feedback);
        let feedback = self.feedback.unwrap_or(*own.read(cx));
        let controlled = self.feedback.is_some();
        [ResponseFeedback::Up, ResponseFeedback::Down].map(|rating| {
            let active = feedback == Some(rating);
            let (id, label, off, on) = match rating {
                ResponseFeedback::Up => ("up", &self.labels.helpful, "up-off", "up-on"),
                ResponseFeedback::Down => ("down", &self.labels.not_helpful, "down-off", "down-on"),
            };
            let key = if active { on } else { off };
            // A chosen rating fills in, so that the choice reads at a glance.
            let icon = icon_swap(id, key, window, cx, |key, _, _| Thumb {
                rating,
                filled: key == on,
            });
            let (own, on_change) = (own.clone(), self.on_feedback_change.clone());
            Action::new(id, label.clone()).active(active).render(
                icon,
                move |window, cx| {
                    // Two clicks can arrive before the next frame.
                    let now = if controlled { feedback } else { *own.read(cx) };
                    let next = (now != Some(rating)).then_some(rating);
                    if !controlled {
                        own.write(cx, next);
                    }
                    if let Some(on_change) = &on_change {
                        on_change(next, window, cx);
                    }
                },
                window,
                cx,
            )
        })
    }

    fn sources_button(
        &self,
        toggle: &Toggle,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<impl IntoElement + use<>> {
        let count = self.sources.len();
        let label = match count {
            0 => return None,
            1 => &self.labels.source,
            _ => &self.labels.sources,
        };
        let label = SharedString::from(label.replace("{count}", &count.to_string()));
        let theme = *cx.theme();
        let pointer = pointer("sources-pointer", window, cx);
        let (color, chevron) = if pointer.hovered {
            (theme.foreground, theme.muted_foreground)
        } else {
            (theme.muted_foreground, alpha(theme.muted_foreground, 0.5))
        };
        let color = animated("sources-color", color, Transition::CSS, window, cx);
        let turn = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            SPRING_SWAP
        };
        let turned = if toggle.open { 180. } else { 0. };
        // It also turns as it appears, because beUI gives it no first angle.
        let turned = animated_from("sources-chevron", 0., turned, turn, window, cx);
        let focus = window.use_keyed_state("sources-focus", cx, |_, cx| {
            cx.focus_handle().tab_stop(true)
        });
        let focus = focus.read(cx).clone();
        let ringed = focus_visible("sources-ring", &focus, window, cx);
        let toggle = toggle.clone();
        Some(
            pointer
                .track(div().id("sources-button"))
                .track_focus(&focus)
                .role(Role::Button)
                .aria_label(label.clone())
                .aria_expanded(toggle.open)
                .relative()
                .ml_1()
                .flex()
                .flex_none()
                .min_h_7()
                .items_center()
                .gap_2()
                .rounded_full()
                .px_1p5()
                .type_xs()
                .text_color(color)
                .cursor_pointer()
                .on_click(move |_, window, cx| toggle.toggle(window, cx))
                .when(ringed, |this| {
                    this.child(box_shadow(px(99.), [ring(2., theme.ring)]))
                })
                .child(CitationStack::new(self.sources.iter().cloned()))
                .child(text(label).tabular().nowrap())
                .child(
                    lucide::CHEVRON_DOWN
                        .size_3()
                        .rotate(turned)
                        .text_color(chevron),
                ),
        )
    }
}

/// A thumb in the color of the text around it.
#[derive(IntoElement)]
struct Thumb {
    rating: ResponseFeedback,
    filled: bool,
}

impl RenderOnce for Thumb {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let color = window.text_style().color;
        let icon = match self.rating {
            ResponseFeedback::Up => lucide::THUMBS_UP,
            ResponseFeedback::Down => lucide::THUMBS_DOWN,
        };
        let icon = icon.size_3p5();
        if self.filled {
            icon.filled(color)
        } else {
            icon
        }
    }
}
