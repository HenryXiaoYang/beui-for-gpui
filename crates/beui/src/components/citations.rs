//! Numbered markers in an answer, and the list of sources they lead to.

mod flow;
mod jump;
mod list;
#[cfg(test)]
mod tests;

pub use flow::CitedText;
pub use list::{CitationFavicon, CitationList, CitationStack};

use crate::{
    interaction::focus_visible,
    motion::SPRING_SWAP,
    prelude::*,
    shared::agent::{Disclosure, Openness},
};
use gpui::{Role, ScrollHandle};
use std::rc::Rc;

/// A source.
#[derive(Clone, Debug, PartialEq)]
pub struct CitationItem {
    pub(crate) id: SharedString,
    pub(crate) title: SharedString,
    pub(crate) domain: Option<SharedString>,
    pub(crate) url: Option<SharedString>,
    pub(crate) icon: Option<Icon>,
}

impl CitationItem {
    /// `id` must be unique in the list. Markers name it to lead here.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            domain: None,
            url: None,
            icon: None,
        }
    }

    /// Muted text after the title, such as the site's host.
    pub fn domain(mut self, domain: impl Into<SharedString>) -> Self {
        self.domain = Some(domain.into());
        self
    }

    /// Makes the row open this page, and shows its site's icon if the app has an HTTP client. Only
    /// `http`, `https` and `mailto` addresses open.
    pub fn url(mut self, url: impl Into<SharedString>) -> Self {
        self.url = Some(url.into());
        self
    }

    /// Shows this instead of the site's icon, such as a document for what isn't on the web.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// A number in an answer that leads to its source. Pressing it opens the [`Citations`] with the
/// same prefix and lights the row. Put it in a [`CitedText`] to have it flow with the words.
///
/// ```
/// # use beui::citations::Citation;
/// Citation::new("first", 1).source("answer-1", "motion");
/// ```
#[derive(IntoElement)]
pub struct Citation {
    id: ElementId,
    index: usize,
    id_prefix: SharedString,
    citation_id: SharedString,
    label: Option<SharedString>,
    style: StyleRefinement,
}

impl Citation {
    /// `index` is the number it shows: the place of its source in the list, from 1.
    pub fn new(id: impl Into<ElementId>, index: usize) -> Self {
        Self {
            id: id.into(),
            index,
            id_prefix: SharedString::default(),
            citation_id: SharedString::default(),
            label: None,
            style: StyleRefinement::default(),
        }
    }

    /// Where it leads: the [`Citations::id_prefix`] of the list and the id of the item.
    pub fn source(
        mut self,
        id_prefix: impl Into<SharedString>,
        citation_id: impl Into<SharedString>,
    ) -> Self {
        self.id_prefix = id_prefix.into();
        self.citation_id = citation_id.into();
        self
    }

    /// Names it for assistive technology, "View citation 1" by default. Include the number, so
    /// that people can say what they see.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl Styled for Citation {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Citation {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let pointer = pointer("pointer", window, cx);
            // A tint of the text color: muted is the color of bubbles, where it would vanish.
            let (tint, color) = if pointer.hovered {
                (0.12, theme.foreground)
            } else {
                (0.07, theme.muted_foreground)
            };
            let tint = alpha(theme.foreground, tint);
            let tint = animated("tint", tint, Transition::CSS, window, cx);
            let color = animated("color", color, Transition::CSS, window, cx);
            let focus =
                window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true));
            let focus = focus.read(cx).clone();
            let ringed = focus_visible("ring", &focus, window, cx);
            let label = self
                .label
                .unwrap_or_else(|| format!("View citation {}", self.index).into());
            let mut marker = pointer
                .track(div().id(id))
                .track_focus(&focus)
                .role(Role::Link)
                .aria_label(label)
                .relative()
                .mx_0p5()
                .top(px(-2.))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .min_w_4()
                .rounded_full()
                .bg(tint)
                .px_1()
                .py(px(MARKER_PADDING))
                .type_px(MARKER_SIZE, MARKER_SIZE)
                .medium()
                .text_color(color)
                .cursor_pointer();
            marker.style().refine(&self.style);
            marker
                .on_click(move |_, window, cx| {
                    jump::reveal(&self.id_prefix, &self.citation_id, window, cx)
                })
                .when(ringed, |this| {
                    this.child(box_shadow(px(99.), [ring(2., theme.ring)]))
                })
                .child(text(self.index.to_string()).nowrap())
        })
    }
}

const MARKER_SIZE: f32 = 11.;
const MARKER_PADDING: f32 = 2.;

/// Sources under a button that counts them and folds them away.
///
/// ```
/// # use beui::citations::{Citation, CitationItem, Citations, CitedText};
/// CitedText::new("answer-1")
///     .text("Springs carry their speed along ")
///     .citation(Citation::new("1", 1).source("answer-1", "motion"))
///     .text(".");
/// Citations::new("sources")
///     .id_prefix("answer-1")
///     .citation(CitationItem::new("motion", "Motion docs").url("https://motion.dev/docs"));
/// ```
#[derive(IntoElement)]
pub struct Citations {
    id: ElementId,
    citations: Vec<CitationItem>,
    title: SharedString,
    openness: Openness,
    id_prefix: Option<SharedString>,
    scroll: Option<ScrollHandle>,
    style: StyleRefinement,
}

impl Citations {
    /// An empty list, folded under its button. Whether it is open is kept under `id`, so it must be
    /// unique among its siblings. Markers use [`id_prefix`](Self::id_prefix) instead.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            citations: Vec::new(),
            title: "Sources".into(),
            openness: Openness::default(),
            id_prefix: None,
            scroll: None,
            style: StyleRefinement::default(),
        }
    }

    /// Adds a source. They are numbered from 1.
    pub fn citation(mut self, citation: CitationItem) -> Self {
        self.citations.push(citation);
        self
    }

    /// Adds sources, numbered on from those that are already there.
    pub fn citations(mut self, citations: impl IntoIterator<Item = CitationItem>) -> Self {
        self.citations.extend(citations);
        self
    }

    /// What the button says, "Sources" by default.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// Whether the list shows, for controlled use.
    pub fn open(mut self, open: bool) -> Self {
        self.openness.open = Some(open);
        self
    }

    /// Whether the list shows at first when it keeps that state itself.
    pub fn default_open(mut self, open: bool) -> Self {
        self.openness.default_open = open;
        self
    }

    /// Called when the list opens or closes, or asks to when controlled.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.openness.on_open_change = Some(Rc::new(handler));
        self
    }

    /// What [`Citation`]s call this list by. Must be unique in the app.
    pub fn id_prefix(mut self, prefix: impl Into<SharedString>) -> Self {
        self.id_prefix = Some(prefix.into());
        self
    }

    /// The scroll area this is in, so that a marker can bring its row into view.
    pub fn scroll_area(mut self, scroll: &ScrollHandle) -> Self {
        self.scroll = Some(scroll.clone());
        self
    }
}

impl Styled for Citations {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Citations {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let toggle = self.openness.resolve(window, cx);
            let open = toggle.open;
            let target = jump::target(self.id_prefix.as_ref(), Some(&toggle), window, cx);
            let count = self.citations.len();
            // Rows keep moving while the list is folded, so they are kept track of out here.
            let list = list::rows(
                self.citations,
                target,
                None,
                self.scroll,
                toggle.opened,
                window,
                cx,
            );

            let pointer = pointer("trigger-pointer", window, cx);
            let color = if pointer.hovered {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let color = animated("trigger-color", color, Transition::CSS, window, cx);
            let turn = if motion::reduced_motion(cx) {
                Transition::NONE
            } else {
                SPRING_SWAP
            };
            let turned = if open { 180. } else { 0. };
            let turned = animated("chevron", turned, turn, window, cx);
            let focus = window.use_keyed_state("trigger-focus", cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            });
            let focus = focus.read(cx).clone();
            let ringed = focus_visible("trigger-ring", &focus, window, cx);
            let trigger = pointer
                .track(div().id("trigger"))
                .track_focus(&focus)
                .role(Role::Button)
                .aria_label(format!("{} {count}", self.title))
                .aria_expanded(open)
                .relative()
                .left(px(-4.))
                .flex()
                .flex_none()
                .min_h_8()
                .items_center()
                .gap_2()
                .rounded_full()
                .px_1()
                .text_color(color)
                .cursor_pointer()
                .on_click(move |_, window, cx| toggle.toggle(window, cx))
                .when(ringed, |this| {
                    this.child(box_shadow(px(99.), [ring(2., theme.ring)]))
                })
                .child(lucide::BOOK_OPEN_TEXT.size_4())
                .child(div().medium().child(text(self.title.clone()).nowrap()))
                .child(
                    div()
                        .rounded_full()
                        .bg(alpha(theme.foreground, 0.06))
                        .h_5()
                        .px_1p5()
                        .pt_0p5()
                        .type_px(11., SMALL_LINE)
                        .medium()
                        .child(text(count.to_string()).tabular().nowrap()),
                )
                .child(
                    lucide::CHEVRON_DOWN
                        .size_3p5()
                        .rotate(turned)
                        .text_color(alpha(theme.muted_foreground, 0.6)),
                );
            let mut root = div().id(id).w_full().type_sm();
            root.style().refine(&self.style);
            root.child(div().flex().child(trigger)).child(
                Disclosure::new("content", open)
                    .region(self.title)
                    .child(div().pt_1().child(list)),
            )
        })
    }
}

/// 11px text inherits the line height ratio of 14px text, 20 to 14, and Chrome puts what is around
/// it on whole device pixels: the text starts 2px into a 20px box.
const SMALL_LINE: f32 = 15.5;
