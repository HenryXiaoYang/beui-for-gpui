//! Infinite Masonry.

mod feed;
mod lanes;
#[cfg(test)]
mod tests;

use crate::{
    Transform, in_sight::in_sight, interaction::focus_visible, motion::SPRING_PANEL, prelude::*,
    shadow::browser_ring,
};
use feed::{Estimate, Feed, FeedState, Key, OnLoadMore, Reach, placeholder_height};
use gpui::{ClickEvent, Entity};
use std::rc::Rc;

type RenderItem = Rc<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;
type OnRetry = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A scrolling feed of cards of different heights in as many columns as fit. It only draws the
/// cards near the visible ones, and asks for more as the end comes near.
///
/// Give it a height. Items get the width of their column and are as high as they like. Tab reaches
/// it when there is something to scroll, and then the arrow, page, Home, End and space keys work.
///
/// ```
/// # use beui::{infinite_masonry::InfiniteMasonry, prelude::*};
/// # let photos = std::rc::Rc::new(vec!["dawn.jpg"]);
/// # let (count, loading) = (photos.len(), false);
/// InfiniteMasonry::new("photos", count, move |index, _, _| {
///     gpui::img(photos[index]).w_full().into_any_element()
/// })
/// .h(px(544.))
/// .has_more(count < 100)
/// .loading(loading)
/// .on_load_more(|_, _| println!("fetch the next page"));
/// ```
#[derive(IntoElement)]
pub struct InfiniteMasonry {
    id: ElementId,
    count: usize,
    render_item: RenderItem,
    item_key: Option<Key>,
    estimate: Estimate,
    render_loading_item: RenderItem,
    on_load_more: Option<OnLoadMore>,
    on_retry: Option<OnRetry>,
    has_more: bool,
    loading: bool,
    error: Option<AnyElement>,
    empty_state: Option<AnyElement>,
    end_state: Option<AnyElement>,
    min_column_width: f32,
    max_columns: usize,
    gap: f32,
    overscan: usize,
    prefetch: usize,
    animate_items: bool,
    aria_label: SharedString,
    empty_title: SharedString,
    empty_description: SharedString,
    error_label: SharedString,
    retry_label: SharedString,
    loading_label: SharedString,
    style: StyleRefinement,
}

impl InfiniteMasonry {
    /// `count` items, each drawn by `render_item` from its index. `id` is unique among its
    /// siblings: the scroll position is kept under it.
    pub fn new(
        id: impl Into<ElementId>,
        count: usize,
        render_item: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            count,
            render_item: Rc::new(render_item),
            item_key: None,
            estimate: Rc::new(|_| 240.),
            render_loading_item: Rc::new(|index, _, _| LoadingItem(index).into_any_element()),
            on_load_more: None,
            on_retry: None,
            has_more: false,
            loading: false,
            error: None,
            empty_state: None,
            end_state: None,
            min_column_width: 208.,
            max_columns: 4,
            gap: 12.,
            overscan: 4,
            prefetch: 3,
            animate_items: true,
            aria_label: "Infinite masonry feed".into(),
            empty_title: "No items yet".into(),
            empty_description: "New items will appear here when they become available.".into(),
            error_label: "Couldn't load more".into(),
            retry_label: "Try again".into(),
            loading_label: "Loading more items".into(),
            style: StyleRefinement::default(),
        }
    }

    /// A unique name for an item that stays with it when others come before it. Its index by
    /// default.
    pub fn item_key<K: Into<ElementId>>(mut self, key: impl Fn(usize) -> K + 'static) -> Self {
        self.item_key = Some(Rc::new(move |index| key(index).into()));
        self
    }

    /// About how high an item is, in pixels, before it was first drawn. 240 by default. It decides
    /// which column an item goes to.
    pub fn estimate_size(mut self, height: impl Fn(usize) -> f32 + 'static) -> Self {
        self.estimate = Rc::new(height);
        self
    }

    /// Called when the end comes near and there [is more](Self::has_more). Set
    /// [`loading`](Self::loading) until the items are there.
    pub fn on_load_more(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_load_more = Some(Rc::new(handler));
        self
    }

    /// Whether more items can load. If not, the [`end_state`](Self::end_state) shows.
    pub fn has_more(mut self, has_more: bool) -> Self {
        self.has_more = has_more;
        self
    }

    /// Shows a placeholder at the end of each column.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Draws a placeholder in place of the default one.
    pub fn render_loading_item(
        mut self,
        render: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.render_loading_item = Rc::new(render);
        self
    }

    /// Why the last page didn't load, in a card at the end. Nothing more is asked for until this is
    /// left out again.
    pub fn error(mut self, error: impl IntoElement) -> Self {
        self.error = Some(error.into_any_element());
        self
    }

    /// Adds a button to the [`error`](Self::error) card, and is called when that is pressed. Does
    /// nothing without an error.
    pub fn on_retry(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_retry = Some(Rc::new(handler));
        self
    }

    /// Shown when there are no items and none to load, in place of the default message.
    pub fn empty_state(mut self, element: impl IntoElement) -> Self {
        self.empty_state = Some(element.into_any_element());
        self
    }

    /// Shown below the last item when there are no more.
    pub fn end_state(mut self, element: impl IntoElement) -> Self {
        self.end_state = Some(element.into_any_element());
        self
    }

    /// The narrowest a column gets before there is one less, 208px by default.
    pub fn min_column_width(mut self, pixels: impl Into<Pixels>) -> Self {
        self.min_column_width = f32::from(pixels.into());
        self
    }

    /// The most columns, 4 by default.
    pub fn max_columns(mut self, columns: usize) -> Self {
        self.max_columns = columns;
        self
    }

    /// The space between items, 12px by default.
    pub fn gap(mut self, pixels: impl Into<Pixels>) -> Self {
        self.gap = f32::from(pixels.into());
        self
    }

    /// How many items it draws past the visible ones in each column, 4 by default.
    pub fn overscan(mut self, items: usize) -> Self {
        self.overscan = items;
        self
    }

    /// Asks for more when this many items from the end shows, 3 by default.
    pub fn prefetch(mut self, items: usize) -> Self {
        self.prefetch = items;
        self
    }

    /// Whether items that come later fade and slide in, as they do by default.
    pub fn animate_items(mut self, animate: bool) -> Self {
        self.animate_items = animate;
        self
    }

    /// Names the feed for screen readers, "Infinite masonry feed" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = label.into();
        self
    }

    /// Title and description of the message shown without items, "No items yet" by default. An
    /// [`empty_state`](Self::empty_state) replaces it.
    pub fn empty_label(
        mut self,
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
    ) -> Self {
        self.empty_title = title.into();
        self.empty_description = description.into();
        self
    }

    /// The title of the [`error`](Self::error) card, "Couldn't load more" by default.
    pub fn error_label(mut self, label: impl Into<SharedString>) -> Self {
        self.error_label = label.into();
        self
    }

    /// Text of the button that [`on_retry`](Self::on_retry) adds, "Try again" by default.
    pub fn retry_label(mut self, label: impl Into<SharedString>) -> Self {
        self.retry_label = label.into();
        self
    }

    /// Read out by screen readers while more items load, "Loading more items" by default.
    pub fn loading_label(mut self, label: impl Into<SharedString>) -> Self {
        self.loading_label = label.into();
        self
    }
}

impl Styled for InfiniteMasonry {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The columns' padding, unless the caller sets another.
const PADDING: f32 = 12.;
const RADIUS: f32 = 24.;

impl RenderOnce for InfiniteMasonry {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let empty = self.count == 0 && !self.has_more && !self.loading && self.error.is_none();
            let padding = std::mem::take(&mut self.style.padding);
            let radius = self.style.corner_radii.top_left;
            let radius = radius.map_or(px(RADIUS), |radius| radius.to_pixels(window.rem_size()));
            let mut outer = div()
                .id(id)
                .role(gpui::Role::Region)
                .aria_label(self.aria_label.clone())
                .when(self.loading, |this| this.aria(|node| node.set_busy()))
                .relative()
                .w_full()
                .flex()
                .flex_col()
                .rounded(px(RADIUS))
                .border_1()
                .border_color(theme.border)
                .bg(theme.background)
                // `overscroll-none`: at its ends what it is in stays put too.
                .on_scroll(|_, _, cx| cx.stop_propagation());
            outer.style().refine(&self.style);

            let loading = self.loading.then(|| self.loading_label.clone());
            let mut ringed = false;
            let content = if empty {
                let message = self.empty_state.take().unwrap_or_else(|| {
                    empty_message(self.empty_title, self.empty_description, cx).into_any_element()
                });
                let mut content = div()
                    .flex()
                    .flex_col()
                    .flex_grow(1.)
                    .overflow_hidden()
                    .child(message);
                content.style().padding = padding;
                content.into_any_element()
            } else {
                let end = self
                    .end_state
                    .take()
                    .filter(|_| !self.has_more && self.count > 0);
                let state = window.use_keyed_state("state", cx, |_, cx| {
                    FeedState::new(self.count, cx.focus_handle())
                });
                let now = motion::now(cx);
                let gliding = state.update(cx, |state, _| state.glide.step(&state.scroll, now));
                if gliding {
                    window.request_animation_frame();
                }
                let (scroll, focus) = {
                    let state = state.read(cx);
                    (state.scroll.clone(), state.focus.clone())
                };
                let focus = focus.tab_stop(scroll.max_offset().y > px(0.));
                ringed = focus_visible("ring", &focus, window, cx);
                let (pressed, own) = (state.clone(), focus.clone());
                let mut scroller = div()
                    .id("scroller")
                    .flex_grow(1.)
                    .flex_shrink(1.)
                    .min_h_0()
                    .p(px(PADDING))
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .track_focus(&focus)
                    .on_key_down(move |event, window, cx| {
                        let focused = own.is_focused(window);
                        pressed.update(cx, |state, cx| {
                            let FeedState { glide, scroll, .. } = state;
                            if glide.press(scroll, event, focused, window, cx) {
                                cx.stop_propagation();
                                cx.notify();
                            }
                        });
                    })
                    .child(self.feed(state, cx))
                    .children(end.map(|end| {
                        div()
                            .py_4()
                            .text_center()
                            .type_xs()
                            .text_color(theme.muted_foreground)
                            .child(end)
                    }));
                scroller.style().padding.refine(&padding);
                scroller.style().restrict_scroll_to_axis = Some(true);
                scroller.into_any_element()
            };
            // The corners cut off the cards, inside the border as in CSS.
            let inside = div()
                .flex()
                .flex_col()
                .flex_grow(1.)
                .flex_shrink(1.)
                .min_h_0()
                .child(content);
            let inner = (radius - px(1.)).max(px(0.));
            outer
                // Under the cards, as in Chrome.
                .children(ringed.then(|| browser_ring(radius, 0.)))
                // Only read out, not shown.
                .children(loading.map(|label| {
                    div()
                        .absolute()
                        .size(px(1.))
                        .overflow_hidden()
                        .opacity(0.)
                        .child(text(label).id("status").live())
                }))
                .child(effect(inside).rounded(inner).clip())
        })
    }
}

impl InfiniteMasonry {
    fn feed(self, state: Entity<FeedState>, cx: &App) -> Feed {
        let count = self.count;
        let item_key = self
            .item_key
            .unwrap_or_else(|| Rc::new(|index| ("item", index).into()));
        let failed = self.error.is_some();
        let error = std::cell::Cell::new(self.error.map(|error| {
            ErrorCard {
                title: self.error_label,
                error,
                retry_label: self.retry_label,
                on_retry: self.on_retry,
            }
            .into_any_element()
        }));
        let (render_item, render_loading_item) = (self.render_item, self.render_loading_item);
        let animate = self.animate_items && !motion::reduced_motion(cx);
        let reveals = state.clone();
        let draw =
            move |index: usize, key: &ElementId, lane: usize, window: &mut Window, cx: &mut App| {
                let Some(tail) = index.checked_sub(count) else {
                    let item = render_item(index, window, cx);
                    return reveal(&reveals, key, index, lane, animate, item, window, cx);
                };
                match error.take() {
                    Some(error) => error,
                    None => render_loading_item(tail, window, cx),
                }
            };
        Feed {
            state,
            item_key,
            draw: Box::new(draw),
            estimate: self.estimate,
            min_column_width: self.min_column_width,
            max_columns: self.max_columns,
            gap: self.gap,
            overscan: self.overscan,
            reach: Reach {
                items: count,
                loading: self.loading,
                error: failed,
                has_more: self.has_more,
                prefetch: self.prefetch,
                last_visible: None,
            },
            on_load_more: self.on_load_more,
        }
    }
}

/// Fades and slides `item` in, the first time it is drawn and if it wasn't there from the start.
#[expect(clippy::too_many_arguments, reason = "all of it is about one item")]
fn reveal(
    state: &Entity<FeedState>,
    key: &ElementId,
    index: usize,
    lane: usize,
    animate: bool,
    item: AnyElement,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let new = state.update(cx, |state, _| {
        state.revealed.insert(key.clone()) && index >= state.initial
    });
    // An item keeps its state while it is drawn, so it only moves in once.
    let moves = window.use_keyed_state("moves", cx, |_, _| animate && new);
    if !*moves.read(cx) {
        return item;
    }
    let delay = lane.min(3) as f32 * 0.04;
    let y = animated_from("y", 12., 0., SPRING_PANEL.delay(delay), window, cx);
    let fade = Transition::tween(0.2, Ease::OUT).delay(delay);
    let opacity = animated_from("opacity", 0., 1., fade, window, cx);
    effect(div().w_full().child(item))
        .opacity(opacity)
        .transform(Transform::new().translate(0., y))
        .into_any_element()
}

fn empty_message(title: SharedString, description: SharedString, cx: &App) -> impl IntoElement {
    let theme = *cx.theme();
    div()
        .flex()
        .flex_col()
        .flex_grow(1.)
        .min_h_64()
        .items_center()
        .justify_center()
        .px_6()
        .text_center()
        .child(lucide::INBOX.px(32.).text_color(theme.muted_foreground))
        .child(
            div()
                .mt_3()
                .type_sm()
                .medium()
                .text_color(theme.foreground)
                .child(text(title).id("title")),
        )
        .child(
            div()
                .mt_1()
                .max_w(px(320.))
                .type_px(12., 20.)
                .text_color(theme.muted_foreground)
                .child(text(description).id("description")),
        )
}

/// A pulsing card with bars for text.
#[derive(IntoElement)]
struct LoadingItem(usize);

impl RenderOnce for LoadingItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        /// Tailwind's `animate-pulse`.
        const PULSE: f64 = 2.;
        const EASE: Ease = Ease(0.4, 0., 0.6, 1.);
        let theme = *cx.theme();
        let still = motion::reduced_motion(cx);
        let opacity = if still {
            1.
        } else {
            let time = motion::elapsed_exact("pulse", (), Some(0.), window, cx);
            motion::keyframes(&[1., 0.5, 1.], &[], EASE, (time / PULSE).fract() as f32)
        };
        let bar = |width: f32| {
            div()
                .w(gpui::relative(width))
                .rounded_full()
                .bg(theme.muted)
        };
        let card = effect(
            div()
                .w_full()
                .min_h(px(placeholder_height(self.0)))
                .rounded(px(16.))
                .border_1()
                .border_color(theme.border)
                .bg(theme.card)
                .p_3()
                .child(bar(2. / 3.).h_3())
                .child(bar(1.).mt_3().h_2())
                .child(bar(0.8).mt_2().h_2()),
        )
        .opacity(opacity);
        in_sight(!still, card)
    }
}

#[derive(IntoElement)]
struct ErrorCard {
    title: SharedString,
    error: AnyElement,
    retry_label: SharedString,
    on_retry: Option<OnRetry>,
}

impl RenderOnce for ErrorCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        div()
            .w_full()
            .flex()
            .flex_col()
            .min_h(px(144.))
            .items_start()
            .justify_center()
            .rounded(px(16.))
            .border_1()
            .border_color(alpha(theme.destructive, 0.2))
            .bg(alpha(theme.destructive, 0.05))
            .p_4()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_color(theme.destructive)
                    .child(lucide::CIRCLE_ALERT.size_4().flex_none())
                    .child(div().type_sm().medium().child(text(self.title).id("title"))),
            )
            .child(
                div()
                    .mt_2()
                    .type_px(12., 20.)
                    .text_color(theme.muted_foreground)
                    .child(self.error),
            )
            .children(self.on_retry.map(|on_retry| Retry {
                label: self.retry_label,
                on_retry,
            }))
    }
}

#[derive(IntoElement)]
struct Retry {
    label: SharedString,
    on_retry: OnRetry,
}

impl RenderOnce for Retry {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        window.with_id("retry", |window| {
            let pointer = pointer("pointer", window, cx);
            let focus = window
                .use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
                .read(cx)
                .clone();
            let ringed = crate::interaction::focus_visible("ring", &focus, window, cx);
            let background = if pointer.hovered {
                theme.muted
            } else {
                theme.background
            };
            let background = animated("background", background, Transition::CSS, window, cx);
            let on_retry = self.on_retry;
            let rings = ringed.then(|| {
                box_shadow(px(20.), [ring(2., gpui::white()), ring(4., theme.ring)]).border(1.)
            });
            pointer
                .track(div().id("retry"))
                .role(gpui::Role::Button)
                .aria_label(self.label.clone())
                .track_focus(&focus)
                .relative()
                .mt_3()
                .min_h_10()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .border_1()
                .border_color(theme.border)
                .bg(background)
                .px_4()
                .type_xs()
                .medium()
                .text_color(theme.foreground)
                .cursor_pointer()
                .on_click(move |event, window, cx| on_retry(event, window, cx))
                .children(rings)
                .child(text(self.label).nowrap())
        })
    }
}
