//! Preview Rail.

use crate::{Effect, Transform, interaction::focus_visible, motion::Animatable as _, prelude::*};
use gpui::{
    Axis, Bounds, ClickEvent, CursorStyle, Element, Entity, GlobalElementId, InspectorElementId,
    KeyboardButton, LayoutId, MouseButton, Role, accesskit::AriaCurrent, canvas,
};
use std::{panic::Location, rc::Rc};

type RenderPreview = Rc<dyn Fn(&PreviewRailItem, &mut Window, &mut App) -> AnyElement>;
type OnActiveChange = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type OnItemSelect = Rc<dyn Fn(&PreviewRailItem, &mut Window, &mut App)>;

/// The length of a tick, across the rail.
const TICK: f32 = 48.;

/// One tick of a [`PreviewRail`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewRailItem {
    id: SharedString,
    label: SharedString,
    aria_label: Option<SharedString>,
    description: Option<SharedString>,
    href: Option<SharedString>,
}

impl PreviewRailItem {
    /// `id` must be unique in the rail. `label` is the title of the preview card and names the
    /// tick for assistive technology.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            aria_label: None,
            description: None,
            href: None,
        }
    }

    /// Names the tick when that should differ from its label.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Muted text under the title in the preview card.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Makes the tick a link. It opens in the system's browser, unless the rail has an
    /// [`on_item_select`](PreviewRail::on_item_select) to follow it inside the app.
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// The id given to [`new`](Self::new), which [`PreviewRail::on_active_change`] reports.
    pub fn id(&self) -> &SharedString {
        &self.id
    }

    /// The title of the preview card, for use in [`PreviewRail::render_preview`].
    pub fn label(&self) -> &SharedString {
        &self.label
    }

    /// The text set with [`description`](Self::description), for use in
    /// [`PreviewRail::render_preview`].
    pub fn description_text(&self) -> Option<&SharedString> {
        self.description.as_ref()
    }
}

/// Which side of a vertical rail its preview card is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PreviewSide {
    /// Left of the ticks.
    Before,
    /// Right of the ticks.
    #[default]
    After,
}

/// A navigation rail of thin ticks. The ones near the pointer grow into a pyramid, and a card
/// beside the rail previews where the nearest one leads.
///
/// Children go next to the rail and fill the rest of its width.
///
/// ```
/// # use beui::{prelude::*, preview_rail::{PreviewRail, PreviewRailItem}};
/// PreviewRail::new("sections")
///     .item(PreviewRailItem::new("intro", "Introduction").description("What this is about."))
///     .item(PreviewRailItem::new("usage", "Usage"))
///     .on_active_change(|id, _, _| println!("go to {id}"));
/// ```
#[derive(IntoElement)]
pub struct PreviewRail {
    id: ElementId,
    items: Vec<PreviewRailItem>,
    label: SharedString,
    orientation: Axis,
    active: Option<Option<SharedString>>,
    default_active: Option<SharedString>,
    on_active_change: Option<OnActiveChange>,
    on_item_select: Option<OnItemSelect>,
    render_preview: Option<RenderPreview>,
    show_preview: bool,
    preview_side: PreviewSide,
    highlight_active: bool,
    item_size: f32,
    compact: bool,
    rail_style: StyleRefinement,
    preview_style: StyleRefinement,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl PreviewRail {
    /// `id` is unique among its siblings: the rail keeps its selection under it. It is a column of
    /// ticks, one per [`item`](Self::item), and draws none without items.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            label: "Section navigation".into(),
            orientation: Axis::Vertical,
            active: None,
            default_active: None,
            on_active_change: None,
            on_item_select: None,
            render_preview: None,
            show_preview: true,
            preview_side: PreviewSide::default(),
            highlight_active: false,
            item_size: 24.,
            compact: false,
            rail_style: StyleRefinement::default(),
            preview_style: StyleRefinement::default(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Adds a tick after the ones that are there.
    pub fn item(mut self, item: PreviewRailItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds ticks after the ones that are there.
    pub fn items(mut self, items: impl IntoIterator<Item = PreviewRailItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Names the rail for assistive technology. "Section navigation" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Lays the ticks out in a column, the default, or in a row.
    pub fn orientation(mut self, orientation: Axis) -> Self {
        self.orientation = orientation;
        self
    }

    /// The id of the selected item, which makes the selection controlled. `None` is the first item.
    pub fn active(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.active = Some(id.map(Into::into));
        self
    }

    /// The id of the item that is selected at first. The first item by default.
    pub fn default_active(mut self, id: impl Into<SharedString>) -> Self {
        self.default_active = Some(id.into());
        self
    }

    /// Called with the id of an item that is selected.
    pub fn on_active_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_active_change = Some(Rc::new(handler));
        self
    }

    /// Called with an item that is clicked, in place of opening its address.
    pub fn on_item_select(
        mut self,
        handler: impl Fn(&PreviewRailItem, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_item_select = Some(Rc::new(handler));
        self
    }

    /// Draws the preview card in place of the item's label and description.
    pub fn render_preview<E: IntoElement>(
        mut self,
        render: impl Fn(&PreviewRailItem, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.render_preview = Some(Rc::new(move |item, window, cx| {
            render(item, window, cx).into_any_element()
        }));
        self
    }

    /// Whether to show a card beside the hovered or focused tick. On by default.
    pub fn show_preview(mut self, show: bool) -> Self {
        self.show_preview = show;
        self
    }

    /// The side of a vertical rail the card goes on. After it by default.
    pub fn preview_side(mut self, side: PreviewSide) -> Self {
        self.preview_side = side;
        self
    }

    /// Keeps the selected tick lit while none is hovered or focused.
    pub fn highlight_active(mut self, highlight_active: bool) -> Self {
        self.highlight_active = highlight_active;
        self
    }

    /// The length of each tick's slot along the rail. 24px by default.
    pub fn item_size(mut self, size: impl Into<Pixels>) -> Self {
        self.item_size = size.into().into();
        self
    }

    /// Short, thin ticks at the right edge, over the children: the rail of a message scroller.
    #[cfg(feature = "message-scroller")]
    pub(crate) fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    /// The length, thickness and room of a tick, across the rail.
    fn tick_size(&self) -> [f32; 3] {
        if self.compact {
            [16., 1., 28.]
        } else {
            [TICK, 2., TICK]
        }
    }

    /// Styles the strip that holds the ticks.
    pub fn rail_style(mut self, style: StyleRefinement) -> Self {
        self.rail_style = style;
        self
    }

    /// Styles the box around the preview card.
    pub fn preview_style(mut self, style: StyleRefinement) -> Self {
        self.preview_style = style;
        self
    }
}

impl ParentElement for PreviewRail {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for PreviewRail {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

struct State {
    active: Option<SharedString>,
    hovered: Option<SharedString>,
    /// The item with focus, and whether it shows its card for that.
    focused: Option<(SharedString, bool)>,
}

/// How much of its length a tick shows, `distance` ticks away from the lit one.
fn reach(distance: Option<usize>) -> f32 {
    match distance {
        Some(0) => 1.,
        Some(1) => 0.68,
        Some(2) => 0.44,
        _ => 0.25,
    }
}

impl RenderOnce for PreviewRail {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let state = window.use_keyed_state("state", cx, |_, _| State {
                active: self.default_active.take(),
                hovered: None,
                focused: None,
            });
            let horizontal = self.orientation == Axis::Horizontal;
            let length = self.item_size * self.items.len() as f32;
            let has = |id: &SharedString| self.items.iter().any(|item| item.id == *id);

            let rail = pointer("rail", window, cx);
            let ticks: Vec<_> = self
                .items
                .iter()
                .map(|item| {
                    window
                        .use_keyed_state(
                            (ElementId::from(item.id.clone()), "focus"),
                            cx,
                            |_, cx| cx.focus_handle().tab_stop(true),
                        )
                        .read(cx)
                        .clone()
                })
                .collect();
            let focused = ticks
                .iter()
                .position(|focus| focus.is_focused(window))
                .map(|index| self.items[index].id.clone());
            let by_keyboard = window.last_input_was_keyboard();
            let (selected, displayed) = state.update(cx, |state, _| {
                if !rail.hovered {
                    state.hovered = None;
                }
                if state.focused.as_ref().map(|(id, _)| id) != focused.as_ref() {
                    state.focused = focused.map(|id| (id, by_keyboard));
                }
                let selected = self
                    .active
                    .clone()
                    .unwrap_or_else(|| state.active.clone())
                    .filter(has)
                    .or_else(|| self.items.first().map(|item| item.id.clone()));
                let focused = state.focused.clone().filter(|(_, shown)| *shown);
                let displayed = state
                    .hovered
                    .clone()
                    .or(focused.map(|(id, _)| id))
                    .filter(has);
                (selected, displayed)
            });
            let index_of = |id: &Option<SharedString>| {
                let id = id.as_ref()?;
                self.items.iter().position(|item| item.id == *id)
            };
            let displayed = index_of(&displayed);
            let selected = index_of(&selected);
            let highlighted = displayed.or(selected.filter(|_| self.highlight_active));

            let origin = window.use_keyed_state("origin", cx, |_, _| point(px(0.), px(0.)));
            let trip = window.use_keyed_state("trip", cx, |_, _| None::<Trip>);
            let card = displayed.filter(|_| self.show_preview).map(|index| {
                let item = &self.items[index];
                let card = match &self.render_preview {
                    Some(render) => render(item, window, cx),
                    None => default_preview(item, cx),
                };
                let gliding = Gliding {
                    key: item.id.clone(),
                    origin: origin.clone(),
                    trip: trip.clone(),
                    card: Some(effect(card)),
                };
                self.place_card(index, length, gliding)
            });
            if card.is_none() {
                trip.update(cx, |trip, _| *trip = None);
            }

            let items: Vec<_> = self
                .items
                .iter()
                .zip(&ticks)
                .enumerate()
                .map(|(index, (item, focus))| {
                    let distance = highlighted.map(|lit| lit.abs_diff(index));
                    window.with_id(item.id.clone(), |window| {
                        self.tick(
                            item,
                            focus,
                            distance,
                            selected == Some(index),
                            &state,
                            window,
                            cx,
                        )
                    })
                })
                .collect();
            let mut nav = div()
                .id("nav")
                .role(Role::Navigation)
                .aria_label(self.label.clone())
                .relative()
                .flex()
                .flex_none()
                .justify_center()
                .map(|this| match horizontal {
                    true => this.h(px(TICK)).max_w_full(),
                    false => this.flex_col().w(px(self.tick_size()[2])),
                })
                .when(self.compact, |this| {
                    this.absolute().top_3().bottom_3().right_1()
                })
                .children(items);
            nav.style().refine(&self.rail_style);

            let mut root = div()
                .id(id)
                .relative()
                .flex()
                .w_full()
                .map(|this| match horizontal {
                    true => this
                        .min_h(px(256.))
                        .flex_col()
                        .items_center()
                        .justify_center(),
                    false => this.min_h(px(320.)),
                });
            root.style().refine(&self.style);
            root.child(
                canvas(
                    move |bounds, _, cx| origin.update(cx, |origin, _| *origin = bounds.origin),
                    |_, _, _, _| {},
                )
                .cover(),
            )
            .map(|this| {
                let nav = rail.track(nav);
                let children = (!self.children.is_empty())
                    .then(|| div().flex_1().min_w_0().min_h_0().children(self.children));
                match self.compact {
                    // Drawn over the children, but Tab reaches it before them.
                    true => this
                        .tab_group()
                        .child(
                            div()
                                .flex()
                                .flex_1()
                                .min_w_0()
                                .tab_index(1)
                                .tab_group()
                                .children(children),
                        )
                        .child(nav),
                    false => this.child(nav).children(children),
                }
            })
            .children(card)
        })
    }
}

impl PreviewRail {
    #[expect(clippy::too_many_arguments, reason = "all of it differs per tick")]
    fn tick(
        &self,
        item: &PreviewRailItem,
        focus: &gpui::FocusHandle,
        distance: Option<usize>,
        selected: bool,
        state: &Entity<State>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let horizontal = self.orientation == Axis::Horizontal;
        let transition = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            motion::SPRING_LAYOUT
        };
        // `motion` starts from the style the tick has without it.
        let reach = animated_from("reach", 1., reach(distance), transition, window, cx);
        let [length, thickness, room] = self.tick_size();
        let length = px(length * reach.max(0.));
        let color = if distance == Some(0) {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let ringed = focus_visible("ring", focus, window, cx);
        let bar = div().flex_none().bg(color);
        let (hover_state, hovered) = (state.clone(), item.id.clone());
        let pressed = state.clone();
        let select = {
            let (state, item) = (state.clone(), item.clone());
            let controlled = self.active.is_some();
            let on_active_change = self.on_active_change.clone();
            let on_item_select = self.on_item_select.clone();
            move |event: &ClickEvent, window: &mut Window, cx: &mut App| {
                // Space presses buttons, not links.
                if item.href.is_some()
                    && matches!(event, ClickEvent::Keyboard(key) if key.button == KeyboardButton::Space)
                {
                    return;
                }
                if !controlled {
                    state.update(cx, |state, cx| {
                        state.active = Some(item.id.clone());
                        cx.notify();
                    });
                }
                if let Some(on_active_change) = &on_active_change {
                    on_active_change(&item.id, window, cx);
                }
                match (&on_item_select, &item.href) {
                    (Some(on_item_select), _) => on_item_select(&item, window, cx),
                    (None, Some(href)) => cx.open_url(href),
                    (None, None) => {}
                }
            }
        };
        div()
            .id(item.id.clone())
            .track_focus(focus)
            .role(if item.href.is_some() {
                Role::Link
            } else {
                Role::Button
            })
            .aria_label(item.aria_label.clone().unwrap_or(item.label.clone()))
            .aria({
                let current = match item.href {
                    Some(_) => AriaCurrent::Page,
                    None => AriaCurrent::Location,
                };
                move |node| {
                    if selected {
                        node.set_aria_current(current);
                    }
                }
            })
            .relative()
            .flex()
            .flex_none()
            .cursor(CursorStyle::PointingHand)
            .map(|this| match horizontal {
                true => this
                    .h(px(room))
                    .w(px(self.item_size))
                    .items_end()
                    .justify_center()
                    .child(bar.w(px(thickness)).h(length)),
                false => this
                    .w(px(room))
                    .h(px(self.item_size))
                    .items_center()
                    .when(self.compact, |this| this.justify_end())
                    .child(bar.h(px(thickness)).w(length)),
            })
            .when(ringed, |this| {
                this.child(box_shadow(
                    px(0.),
                    [ring(2., theme.background), ring(4., theme.ring)],
                ))
            })
            // A press that is dragged over the ticks doesn't light them.
            .on_mouse_move(move |event, _, cx| {
                if event.pressed_button.is_some() {
                    return;
                }
                hover_state.update(cx, |state, cx| {
                    if state.hovered.as_ref() != Some(&hovered) {
                        state.hovered = Some(hovered.clone());
                        cx.notify();
                    }
                });
            })
            .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                pressed.update(cx, |state, cx| {
                    if let Some((_, shown)) = &mut state.focused {
                        *shown = false;
                        cx.notify();
                    }
                });
            })
            .on_click(select)
            .into_any_element()
    }

    /// Puts the card beside its tick, in a layer over the whole rail.
    fn place_card(&self, index: usize, length: f32, card: Gliding) -> gpui::Div {
        let (size, offset) = (px(self.item_size), px(self.item_size * index as f32));
        let mut frame = div();
        if self.orientation == Axis::Horizontal {
            const WIDTH: f32 = 288.;
            frame = frame
                .absolute()
                .bottom(px(48.))
                .left((size - px(WIDTH)) / 2.)
                .w(px(WIDTH));
            frame.style().refine(&self.preview_style);
            let slot = div()
                .absolute()
                .top_0()
                .left(offset)
                .w(size)
                .h_full()
                .child(frame.child(card));
            return div()
                .cover()
                .flex()
                .items_center()
                .justify_center()
                .child(div().relative().flex_none().h_5().w(px(length)).child(slot));
        }
        let before = self.preview_side == PreviewSide::Before;
        frame = if self.compact {
            frame.w(px(256.)).max_w_full().mr_1()
        } else {
            frame.w_full().max_w(px(384.))
        };
        if before {
            frame = frame.ml_auto();
        }
        frame.style().refine(&self.preview_style);
        let slot = div()
            .absolute()
            .left_0()
            .right_0()
            .top(offset)
            .h(size)
            .flex()
            .items_center()
            .child(frame.child(card));
        let (left, right) = match (self.compact, before) {
            (true, _) => (12., 32.),
            (false, true) => (16., 64.),
            (false, false) => (64., 16.),
        };
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(px(left))
            .right(px(right))
            .flex()
            .flex_col()
            .justify_center()
            .child(
                div()
                    .relative()
                    .flex_none()
                    .w_full()
                    .h(px(length))
                    .child(slot),
            )
    }
}

/// The box of a preview card, without its padding.
pub(crate) fn card_surface(cx: &App) -> gpui::Div {
    let theme = *cx.theme();
    div()
        .relative()
        .rounded(px(16.))
        .border_1()
        .border_color(theme.border)
        .bg(theme.card)
        .child(
            box_shadow(
                px(16.),
                [
                    shadow(0., 1., 3., 0., alpha(gpui::black(), 0.1)),
                    shadow(0., 1., 2., -1., alpha(gpui::black(), 0.1)),
                ],
            )
            .border(1.),
        )
}

fn default_preview(item: &PreviewRailItem, cx: &App) -> AnyElement {
    let theme = *cx.theme();
    card_surface(cx)
        .p_4()
        .child(
            div()
                .medium()
                .text_color(theme.card_foreground)
                .child(text(item.label.clone())),
        )
        .when_some(item.description.clone(), |this, description| {
            this.child(
                div()
                    .mt_1()
                    .type_px(14., 24.)
                    .text_color(theme.muted_foreground)
                    .child(text(description)),
            )
        })
        .into_any_element()
}

/// The way of the card from the tick it was at. Boxes are `x, y, width, height` inside the rail.
struct Trip {
    key: SharedString,
    count: usize,
    from: [f32; 4],
    at: [f32; 4],
}

/// Shows its card on the way from the last item's to its own place: `layoutId`. The card is laid
/// out for its own place and stretched to the box it has on the way.
struct Gliding {
    key: SharedString,
    /// Where the rail is in the window.
    origin: Entity<gpui::Point<Pixels>>,
    trip: Entity<Option<Trip>>,
    card: Option<Effect>,
}

impl Element for Gliding {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let layout = match &mut self.card {
            Some(card) => card.request_layout(None, None, window, cx).0,
            None => window.request_layout(gpui::Style::default(), [], cx),
        };
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let origin = bounds.origin - *self.origin.read(cx);
        let target = [origin.x, origin.y, bounds.size.width, bounds.size.height].map(f32::from);
        let (count, from) = self.trip.update(cx, |trip, _| {
            let trip = trip.get_or_insert_with(|| Trip {
                key: self.key.clone(),
                count: 0,
                from: target,
                at: target,
            });
            if trip.key != self.key {
                trip.key = self.key.clone();
                trip.count += 1;
                trip.from = trip.at;
            }
            (trip.count, trip.from)
        });
        let at = if count == 0 || motion::reduced_motion(cx) {
            target
        } else {
            let progress = window.with_id(("glide", self.trip.entity_id()), |window| {
                let spring = motion::SPRING_LAYOUT_FROM_REST;
                animated_from(("trip", count), 0., 1000., spring, window, cx)
            });
            from.between(&target, progress / 1000.)
        };
        self.trip.update(cx, |trip, _| {
            if let Some(trip) = trip {
                trip.at = at;
            }
        });
        if let Some(card) = self.card.take() {
            let ratio = |axis: usize| {
                if target[axis] > 0. {
                    at[axis] / target[axis]
                } else {
                    1.
                }
            };
            let mut card = card.origin(0., 0.).transform(
                Transform::new()
                    .translate(at[0] - target[0], at[1] - target[1])
                    .scale_xy(ratio(2), ratio(3)),
            );
            card.prepaint(None, None, bounds, &mut (), window, cx);
            self.card = Some(card);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(card) = &mut self.card {
            card.paint(None, None, bounds, &mut (), &mut (), window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_form_a_pyramid_around_the_lit_one() {
        assert_eq!(
            [0, 1, 2, 3, 9].map(|d| reach(Some(d))),
            [1., 0.68, 0.44, 0.25, 0.25]
        );
        assert_eq!(reach(None), 0.25);
    }
}
