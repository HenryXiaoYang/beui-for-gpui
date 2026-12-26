use super::lanes::{Lanes, columns};
use crate::{prelude::*, scroll::HandleGlide};
use gpui::{
    AvailableSpace, Bounds, Element, Entity, FocusHandle, GlobalElementId, InspectorElementId,
    LayoutId, ScrollHandle, Style,
};
use std::{collections::HashSet, panic::Location, rc::Rc};

pub(super) type Estimate = Rc<dyn Fn(usize) -> f32>;
pub(super) type OnLoadMore = Rc<dyn Fn(&mut Window, &mut App)>;
pub(super) type Key = Rc<dyn Fn(usize) -> ElementId>;
/// Draws an item, given its index, key and lane.
pub(super) type Draw = Box<dyn Fn(usize, &ElementId, usize, &mut Window, &mut App) -> AnyElement>;

/// What decides whether to ask for more. It is only looked at again when it changes.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Reach {
    pub items: usize,
    pub loading: bool,
    pub error: bool,
    pub has_more: bool,
    pub prefetch: usize,
    pub last_visible: Option<usize>,
}

impl Reach {
    fn wants_more(&self) -> bool {
        !self.error
            && !self.loading
            && self.has_more
            && self.last_visible.map_or(-1, |last| last as isize)
                >= self.items.saturating_sub(self.prefetch) as isize
    }
}

pub(super) struct FeedState {
    pub scroll: ScrollHandle,
    pub glide: HandleGlide,
    pub focus: FocusHandle,
    pub lanes: Lanes,
    /// How many items there were at first. Later ones animate in.
    pub initial: usize,
    /// The items that have animated in, or have no need to.
    pub revealed: HashSet<ElementId>,
    reach: Option<Reach>,
}

impl FeedState {
    pub fn new(initial: usize, focus: FocusHandle) -> Self {
        Self {
            scroll: ScrollHandle::new(),
            glide: HandleGlide::default(),
            focus,
            lanes: Lanes::default(),
            initial,
            revealed: HashSet::new(),
            reach: None,
        }
    }
}

/// The items that show, as high as all of them.
pub(super) struct Feed {
    pub state: Entity<FeedState>,
    pub item_key: Key,
    pub draw: Draw,
    pub estimate: Estimate,
    pub min_column_width: f32,
    pub max_columns: usize,
    pub gap: f32,
    /// Rows, per column.
    pub overscan: usize,
    pub reach: Reach,
    pub on_load_more: Option<OnLoadMore>,
}

impl Feed {
    /// Items, and the placeholders or the error behind them.
    fn len(&self, columns: usize) -> usize {
        let tail = match self.reach {
            Reach { error: true, .. } => 1,
            Reach { loading: true, .. } => columns,
            _ => 0,
        };
        self.reach.items + tail
    }

    fn key(&self, index: usize) -> ElementId {
        match index.checked_sub(self.reach.items) {
            None => (self.item_key)(index),
            Some(_) if self.reach.error => "error".into(),
            Some(nth) => ("placeholder", nth).into(),
        }
    }

    fn estimated(&self, index: usize) -> f32 {
        match index.checked_sub(self.reach.items) {
            None => (self.estimate)(index),
            Some(tail) => placeholder_height(tail),
        }
    }
}

pub(super) fn placeholder_height(nth: usize) -> f32 {
    144. + (nth % 3) as f32 * 36.
}

impl Element for Feed {
    type RequestLayoutState = ();
    type PrepaintState = Vec<(ElementId, AnyElement)>;

    fn id(&self) -> Option<ElementId> {
        Some("feed".into())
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
        let mut style = Style::default();
        style.size.width = gpui::relative(1.).into();
        style.size.height = px(self.state.read(cx).lanes.total()).into();
        style.flex_shrink = 0.;
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let width = f32::from(bounds.size.width);
        let columns = columns(width, self.min_column_width, self.gap, self.max_columns);
        let column = ((width - self.gap * (columns - 1) as f32) / columns as f32).max(0.);
        let scroll = self.state.read(cx).scroll.clone();
        let view = f32::from(scroll.bounds().size.height);
        let before = -f32::from(scroll.offset().y);
        let mut offset = before;
        let mut total = 0.;
        let mut drawn: Vec<(usize, ElementId, AnyElement)> = Vec::new();

        let overscan = self.overscan * columns;
        let len = self.len(columns);
        self.state.update(cx, |state, _| {
            let lanes = &mut state.lanes;
            // Asking for every key in every frame would take long in a long feed. Those that show
            // tell that the items are others, and the rest is looked at when it shows.
            if lanes.keys.len() != len
                || !lanes.knows(lanes.visible(offset, view, overscan), |i| self.key(i))
            {
                lanes.name(len, |i| self.key(i));
                if state.revealed.len() > 2 * len + 100 {
                    let there: HashSet<_> = lanes.keys.iter().collect();
                    state.revealed.retain(|key| there.contains(key));
                }
            }
        });

        // Drawing an item shows how high it is, which can bring others into view. Each pass
        // measures at least one more, so this ends.
        loop {
            let visible = self.state.update(cx, |state, _| {
                let lanes = &mut state.lanes;
                lanes.stack(columns, self.gap, |i| self.estimated(i));
                total = lanes.total();
                lanes.visible(offset, view, overscan)
            });
            let mut changed = false;
            for index in visible.clone() {
                if drawn.iter().any(|(drawn, ..)| *drawn == index) {
                    continue;
                }
                let lanes = &self.state.read(cx).lanes;
                let (key, slot) = (lanes.keys[index].clone(), lanes.slot(index));
                let (item, height) = window.with_id(key.clone(), |window| {
                    let mut item = (self.draw)(index, &key, slot.lane, window, cx);
                    let space = size(px(column).into(), AvailableSpace::MinContent);
                    let height = item.layout_as_root(space, window, cx).height;
                    (item, f32::from(height).round())
                });
                drawn.push((index, key, item));
                self.state.update(cx, |state, _| {
                    let known = state.lanes.height(index);
                    if known == Some(height) {
                        return;
                    }
                    let assumed = slot.end - slot.start;
                    state.lanes.measured(index, height);
                    if assumed != height {
                        changed = true;
                        // Keeps what shows in place when something above it differs from its
                        // estimate.
                        let above = match known {
                            None => slot.start < offset,
                            Some(_) => slot.end <= offset,
                        };
                        if above {
                            offset += height - assumed;
                        }
                    }
                });
            }
            if !changed {
                drawn.retain(|(index, ..)| visible.contains(index));
                break;
            }
        }
        drawn.sort_by_key(|(index, ..)| *index);

        let moved = offset - before;
        if moved != 0. {
            scroll.set_offset(point(scroll.offset().x, px(-offset)));
            self.state.update(cx, |state, _| {
                state.glide.shift(moved);
            });
        }
        if moved != 0. || f32::from(bounds.size.height) != total {
            window.request_animation_frame();
        }
        let lanes = &self.state.read(cx).lanes;
        let drawn: Vec<_> = drawn
            .into_iter()
            .map(|(index, key, item)| (index, lanes.slot(index), key, item))
            .collect();
        self.reach.last_visible = drawn
            .iter()
            .filter(|(_, slot, ..)| slot.start < offset + view)
            .map(|(index, ..)| *index)
            .max();
        let reach = self.reach;
        let wants_more = self.state.update(cx, |state, _| {
            state.reach.replace(reach) != Some(reach) && view > 0. && reach.wants_more()
        });
        if wants_more && let Some(on_load_more) = self.on_load_more.clone() {
            window.defer(cx, move |window, cx| on_load_more(window, cx));
        }

        drawn
            .into_iter()
            .map(|(_, slot, key, mut item)| {
                let x = slot.lane as f32 * (column + self.gap);
                let origin = bounds.origin + point(px(x), px(slot.start - moved));
                window.with_id(key.clone(), |window| item.prepaint_at(origin, window, cx));
                (key, item)
            })
            .collect()
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        items: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        for (key, item) in items {
            window.with_id(key.clone(), |window| item.paint(window, cx));
        }
    }
}
