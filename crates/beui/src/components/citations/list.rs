use super::{CitationItem, SMALL_LINE, jump};
use crate::{
    Transform,
    interaction::{BoundsTracker, focus_visible, is_web_link},
    motion::{SPRING_LAYOUT, SPRING_LAYOUT_FROM_REST},
    prelude::*,
};
use gpui::{Bounds, Entity, ObjectFit, Role, ScrollHandle, StyledImage as _};

/// The icon of a page's site, or a globe while there is none to show.
#[derive(IntoElement)]
pub struct CitationFavicon {
    url: Option<SharedString>,
    icon: Option<Icon>,
    style: StyleRefinement,
}

impl CitationFavicon {
    /// The icon at `/favicon.ico` of the site `url` belongs to, 16px in a 20px slot. A globe for
    /// `None`, an address that isn't on the web, or an app without an HTTP client.
    pub fn new(url: Option<SharedString>) -> Self {
        Self {
            url,
            icon: None,
            style: StyleRefinement::default(),
        }
    }

    /// Shows this icon instead of the site's or the globe.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    fn of(item: &CitationItem) -> Self {
        Self {
            icon: item.icon,
            ..Self::new(item.url.clone())
        }
    }
}

impl Styled for CitationFavicon {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Where a site has its icon by convention.
fn favicon_url(url: &str) -> Option<String> {
    let (scheme, rest) = url.trim().split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    let host = rest.split(['/', '?', '#', '\\']).next()?;
    let host = host.rsplit('@').next()?;
    let known = matches!(scheme.as_str(), "http" | "https");
    let valid = known && !host.is_empty() && !host.contains(char::is_whitespace);
    valid.then(|| format!("{scheme}://{host}/favicon.ico"))
}

impl RenderOnce for CitationFavicon {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut slot = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size_5()
            .text_color(cx.theme().muted_foreground);
        slot.style().refine(&self.style);
        // Lucide renamed Globe2 to Earth.
        let globe = || lucide::EARTH.size_3p5().into_any_element();
        slot.child(
            match (self.icon, self.url.as_deref().and_then(favicon_url)) {
                (Some(icon), _) => icon.size_3p5().into_any_element(),
                (None, Some(url)) => gpui::img(url)
                    .size_4()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.))
                    .object_fit(ObjectFit::Contain)
                    .with_fallback(globe)
                    .into_any_element(),
                (None, None) => globe(),
            },
        )
    }
}

/// The icons of some sources, overlapping.
#[derive(IntoElement)]
pub struct CitationStack {
    citations: Vec<CitationItem>,
    limit: usize,
    style: StyleRefinement,
}

impl CitationStack {
    /// One icon for each source, in their order, up to [`limit`](Self::limit). They can't be
    /// clicked and say nothing to screen readers.
    pub fn new(citations: impl IntoIterator<Item = CitationItem>) -> Self {
        Self {
            citations: citations.into_iter().collect(),
            limit: 3,
            style: StyleRefinement::default(),
        }
    }

    /// The most icons to show, 3 by default.
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = limit;
        self
    }
}

impl Styled for CitationStack {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CitationStack {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let background = cx.theme().background;
        let mut stack = div().flex();
        stack.style().refine(&self.style);
        let icons = self.citations.iter().take(self.limit).enumerate();
        stack.children(icons.map(|(i, item)| {
            div()
                .relative()
                .flex_none()
                .when(i > 0, |this| this.ml(px(-6.)))
                .child(box_shadow(px(12.), [ring(2., background)]))
                .child(
                    CitationFavicon::of(item)
                        .size_6()
                        .rounded_full()
                        .bg(background),
                )
        }))
    }
}

/// The list of a [`Citations`](super::Citations) by itself, always open.
///
/// ```
/// # use beui::citations::{CitationItem, CitationList};
/// CitationList::new("sources")
///     .id_prefix("answer-1")
///     .citations([CitationItem::new("handbook", "Design handbook")]);
/// ```
#[derive(IntoElement)]
pub struct CitationList {
    id: ElementId,
    citations: Vec<CitationItem>,
    id_prefix: Option<SharedString>,
    highlighted: Option<SharedString>,
    scroll: Option<ScrollHandle>,
    style: StyleRefinement,
}

impl CitationList {
    /// An empty list. Which source is lit is kept under `id`, so it must be unique among its
    /// siblings. Markers use [`id_prefix`](Self::id_prefix) instead.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            citations: Vec::new(),
            id_prefix: None,
            highlighted: None,
            scroll: None,
            style: StyleRefinement::default(),
        }
    }

    /// Adds one source, with the next number.
    pub fn citation(self, citation: CitationItem) -> Self {
        self.citations([citation])
    }

    /// Adds sources, which are numbered from 1.
    pub fn citations(mut self, citations: impl IntoIterator<Item = CitationItem>) -> Self {
        self.citations.extend(citations);
        self
    }

    /// What [`Citation`](super::Citation)s call this list by. Must be unique in the app.
    pub fn id_prefix(mut self, prefix: impl Into<SharedString>) -> Self {
        self.id_prefix = Some(prefix.into());
        self
    }

    /// Lights the row of this source, instead of the one a marker led to.
    pub fn highlighted(mut self, citation_id: impl Into<SharedString>) -> Self {
        self.highlighted = Some(citation_id.into());
        self
    }

    /// The scroll area this is in, so that a marker can bring its row into view.
    pub fn scroll_area(mut self, scroll: &ScrollHandle) -> Self {
        self.scroll = Some(scroll.clone());
        self
    }
}

impl Styled for CitationList {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CitationList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let target = jump::target(self.id_prefix.as_ref(), None, window, cx);
            let mut root = div().id(id);
            root.style().refine(&self.style);
            let lit = self.highlighted;
            root.child(rows(
                self.citations,
                target,
                lit,
                self.scroll,
                0,
                window,
                cx,
            ))
        })
    }
}

const GAP: f32 = 2.;
/// A row whose title and domain fit on one line. Others are measured once they have shown.
const ROW: f32 = 28.;

const FADE: Transition = Transition::tween(0.18, Ease::OUT);

/// The rows, which come in from below, leave upwards, and glide when others do. `lit` is a source
/// to light instead of the one a marker led to, and `opened` counts how often the list was unfolded.
pub(super) fn rows(
    citations: Vec<CitationItem>,
    target: Entity<jump::Target>,
    lit: Option<SharedString>,
    scroll: Option<ScrollHandle>,
    opened: usize,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Div {
    let reduce = motion::reduced_motion(cx);
    let keys: Vec<_> = citations.iter().map(|item| item.id.clone()).collect();
    let fade = if reduce { Transition::NONE } else { FADE };
    let present = motion::presence_list("rows", &keys, fade, fade, window, cx);
    // Rows that leave are drawn as they were last, where they were last.
    let last = window.use_keyed_state("last", cx, |_, _| Vec::<(CitationItem, usize, f32)>::new());
    let before = last.read(cx).clone();
    let led_to = target.read(cx).led_to.clone();
    let highlighted = lit.or_else(|| led_to.clone());
    let (glide, rise) = if reduce {
        (Transition::NONE, Transition::NONE)
    } else {
        (SPRING_LAYOUT_FROM_REST, SPRING_LAYOUT)
    };
    let mut list = div().relative().flex().flex_col().gap(px(GAP));
    let mut shown = Vec::new();
    let mut top = 0.;
    for row in present {
        let open = row.presence.open;
        let known = if open {
            let index = keys.iter().position(|key| *key == row.key);
            index.map(|index| (citations[index].clone(), index, top))
        } else {
            before.iter().find(|(item, ..)| item.id == row.key).cloned()
        };
        let Some((item, index, at)) = known else {
            continue;
        };
        let key = ElementId::from(row.key.clone());
        let (element, height) = window.with_id(key.clone(), |window| {
            let bounds = bounds_tracker("bounds", window, cx);
            let height = bounds.get(cx).map_or(ROW, |b| b.size.height.into());
            // Before it has been laid out once, a row has no place to come from.
            let placed = animated("top", at, glide, window, cx);
            let y = if open || reduce { 0. } else { -3. };
            let from = if reduce { 0. } else { 6. };
            let y = animated_from("y", from, y, rise, window, cx);
            let lit = highlighted.as_ref() == Some(&item.id);
            if led_to.as_ref() == Some(&item.id) && open {
                bring_into_view(&target, scroll.as_ref(), &bounds, window, cx);
            }
            let link = window.with_id(("opened", opened), |window| {
                link(&item, index, lit && open, open, opened, window, cx)
            });
            let content = div()
                .id(row.key.clone())
                .relative()
                .when(!open, |this| this.absolute().left_0().w_full().top(px(at)))
                .child(bounds.probe())
                .child(link);
            let moved = effect(content)
                .opacity(row.presence.progress)
                .transform(Transform::new().translate(0., y + placed - at));
            (moved, height)
        });
        list = list.child(element);
        shown.push((item, index, at));
        if open {
            top += height + GAP;
        }
    }
    last.update(cx, |last, _| *last = shown);
    list
}

fn link(
    item: &CitationItem,
    index: usize,
    lit: bool,
    open: bool,
    opened: usize,
    window: &mut Window,
    cx: &mut App,
) -> gpui::AnyElement {
    let theme = *cx.theme();
    let pointer = pointer("pointer", window, cx);
    let hovered = pointer.hovered;
    let background = alpha(
        theme.foreground,
        match (lit, hovered) {
            (true, _) => 0.07,
            (false, true) => 0.04,
            (false, false) => 0.,
        },
    );
    let slow = Transition::css(0.2, Ease::TAILWIND);
    let background = animated("background", background, slow, window, cx);
    let mut fade = |id: &'static str, rest: Hsla, hover: Hsla| {
        let color = if hovered { hover } else { rest };
        animated(id, color, Transition::CSS, window, cx)
    };
    let title = fade("title", alpha(theme.foreground, 0.8), theme.foreground);
    let arrow = fade(
        "arrow",
        alpha(theme.muted_foreground, 0.4),
        theme.muted_foreground,
    );
    let number = (index + 1).to_string();
    let words = div()
        .flex()
        .min_w_0()
        .flex_1()
        .flex_wrap()
        .items_baseline()
        .gap_x_2()
        .gap_y_0p5()
        .child(
            div()
                .min_w_0()
                .type_sm()
                .medium()
                .text_color(title)
                .child(text(item.title.clone()).truncate()),
        )
        .children(item.domain.clone().map(|domain| {
            div()
                .relative()
                // GPUI lines up the bottoms of the texts, and their baselines are this far off.
                .top(px(-1.))
                .min_w_0()
                .type_xs()
                .text_color(alpha(theme.muted_foreground, 0.6))
                .child(text(domain).truncate())
        }));
    let mut name = item.title.to_string();
    if let Some(domain) = &item.domain {
        name = format!("{name} {domain}");
    }
    let row = pointer
        .track(div().id(("row", opened)))
        .aria_label(format!("{name} {number}"))
        .relative()
        .flex()
        .items_center()
        .gap_2()
        .rounded_lg()
        .bg(background)
        .px_1p5()
        .py_1()
        .child(CitationFavicon::of(item))
        .child(words)
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap_1p5()
                .child(
                    div()
                        .flex()
                        .justify_center()
                        .size_5()
                        .pt_0p5()
                        .rounded_full()
                        .bg(alpha(theme.foreground, 0.05))
                        .type_px(11., SMALL_LINE)
                        .medium()
                        .text_color(theme.muted_foreground)
                        .child(text(number).tabular().nowrap()),
                )
                .when(item.url.as_deref().is_some_and(is_web_link), |this| {
                    this.child(lucide::EXTERNAL_LINK.size_3p5().text_color(arrow))
                }),
        );
    let Some(url) = item.url.clone().filter(|url| open && is_web_link(url)) else {
        return row.role(Role::Group).into_any_element();
    };
    let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true));
    let focus = focus.read(cx).clone();
    let ringed = focus_visible("ring", &focus, window, cx);
    row.role(Role::Link)
        .track_focus(&focus)
        .cursor_pointer()
        .on_click(move |_, _, cx| cx.open_url(&url))
        .when(ringed, |this| {
            this.child(box_shadow(px(8.), [ring(2., theme.ring)]))
        })
        .into_any_element()
}

/// `scroll-my-3`: what is left free above and below a row that is scrolled to.
const MARGIN: f32 = 12.;

/// How far to scroll down so that `row` is just inside `view`, both as top and bottom.
fn nearest(row: (f32, f32), view: (f32, f32)) -> f32 {
    let (above, below) = (row.0 - MARGIN - view.0, row.1 + MARGIN - view.1);
    if above < 0. && below > 0. {
        0.
    } else if above < 0. {
        // Not so far that the other end leaves.
        above.max(below)
    } else {
        below.clamp(0., above)
    }
}

fn bring_into_view(
    target: &Entity<jump::Target>,
    scroll: Option<&ScrollHandle>,
    row: &BoundsTracker,
    window: &mut Window,
    cx: &mut App,
) {
    // Counts the trips; where the one under way goes from, and how far.
    let trip = window.use_keyed_state("trip", cx, |_, _| (0usize, 0., 0.));
    let Some(scroll) = scroll else {
        return;
    };
    let ends = |b: Bounds<Pixels>| (f32::from(b.top()), f32::from(b.bottom()));
    if target.read(cx).pending
        && let Some(row) = row.get(cx)
    {
        let at = f32::from(-scroll.offset().y);
        let limit = f32::from(scroll.max_offset().y);
        let end = (at + nearest(ends(row), ends(scroll.bounds()))).clamp(0., limit.max(0.));
        trip.update(cx, |trip, _| *trip = (trip.0 + 1, at, end));
        target.update(cx, |target, _| target.pending = false);
    }
    let (turn, from, end) = *trip.read(cx);
    if from == end {
        return;
    }
    // Chrome's smooth scrolling: farther takes longer.
    let transition = if motion::reduced_motion(cx) {
        Transition::NONE
    } else {
        Transition::tween((end - from).abs().sqrt() / 60., Ease::CSS_IN_OUT)
    };
    let now = animated_from(("scroll", turn), from, end, transition, window, cx);
    scroll.set_offset(point(scroll.offset().x, px(-now)));
    if now == end {
        // From here on the reader can scroll away.
        trip.update(cx, |trip, _| trip.1 = end);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn favicons_are_at_the_root_of_the_site() {
        for (url, expected) in [
            (
                "https://motion.dev/docs/react",
                Some("https://motion.dev/favicon.ico"),
            ),
            (
                "HTTP://user:pw@localhost:3000?q",
                Some("http://localhost:3000/favicon.ico"),
            ),
            ("motion.dev", None),
            ("javascript://alert", None),
            ("https:///x", None),
            ("", None),
        ] {
            assert_eq!(favicon_url(url).as_deref(), expected, "{url}");
        }
    }

    #[test]
    fn only_web_addresses_open() {
        for url in ["https://a.b", "HTTP://a.b", " mailto:a@b.c"] {
            assert!(is_web_link(url), "{url}");
        }
        for url in [
            "file:///etc/hosts",
            "javascript:1",
            "zoommtg://x",
            "a.b",
            "",
        ] {
            assert!(!is_web_link(url), "{url}");
        }
    }

    #[test]
    fn scrolling_stops_at_the_nearest_edge() {
        let view = (100., 300.);
        assert_eq!(nearest((150., 178.), view), 0.);
        assert_eq!(nearest((310., 338.), view), 50.);
        assert_eq!(nearest((90., 118.), view), -22.);
        assert_eq!(nearest((50., 400.), view), 0.);
    }
}
