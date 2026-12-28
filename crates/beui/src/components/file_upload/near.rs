//! Rows that are only built near what can be seen, for a list of hundreds.

use crate::prelude::*;
use gpui::{
    AvailableSpace, Bounds, Element, Entity, GlobalElementId, InspectorElementId, LayoutId, Style,
};
use std::{collections::HashMap, panic::Location};

/// Shorter lists are built whole.
pub(super) const LONG: usize = 40;
/// How far out of sight a row is still built. Rows that glide come from no further away.
const MARGIN: Pixels = px(300.);

/// How the rows were in the last frame: whether they were near, and how high.
#[derive(Default)]
pub(super) struct Sights(HashMap<SharedString, (bool, Pixels)>);

impl Sights {
    pub fn was_near(&self, key: &SharedString) -> bool {
        self.0.get(key).is_some_and(|(near, _)| *near)
    }

    /// Forgets rows that are gone, now and then.
    pub fn keep(&mut self, keys: &[SharedString]) {
        if self.0.len() > 2 * keys.len() + 100 {
            let there: std::collections::HashSet<_> = keys.iter().collect();
            self.0.retain(|key, _| there.contains(key));
        }
    }
}

/// Builds a row, given whether it has been in the list before without being built.
type Build = Box<dyn FnOnce(bool, &mut Window, &mut App) -> AnyElement>;

/// A row that `build` makes. Unless it is `wanted` anyway, it first takes the room it had, or that of
/// `guess`, and is only built if that turns out to be near what can be seen.
pub(super) fn near(
    key: SharedString,
    sights: &Entity<Sights>,
    wanted: bool,
    guess: Pixels,
    build: impl FnOnce(bool, &mut Window, &mut App) -> AnyElement + 'static,
) -> Near {
    Near {
        key,
        sights: sights.clone(),
        wanted,
        guess,
        build: Some(Box::new(build)),
        row: None,
    }
}

pub(super) struct Near {
    key: SharedString,
    sights: Entity<Sights>,
    wanted: bool,
    guess: Pixels,
    build: Option<Build>,
    row: Option<AnyElement>,
}

impl Near {
    fn build(&mut self, window: &mut Window, cx: &mut App) {
        let was = self.sights.read(cx).0.get(&self.key);
        let known = was.is_some_and(|(near, _)| !near);
        #[cfg(test)]
        super::tests::BUILT.with_borrow_mut(|built| built.extend(self.key.parse::<usize>()));
        self.row = self.build.take().map(|build| build(known, window, cx));
    }
}

impl Element for Near {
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
        if self.wanted {
            self.build(window, cx);
        }
        if let Some(row) = &mut self.row {
            return (row.request_layout(window, cx), ());
        }
        let was = self.sights.read(cx).0.get(&self.key);
        let height = was.map_or(self.guess, |(_, height)| *height);
        let style = Style {
            size: size(gpui::relative(1.).into(), height.into()),
            flex_shrink: 0.,
            ..Style::default()
        };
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
    ) {
        let mut height = bounds.size.height;
        let near = bounds
            .dilate(MARGIN)
            .intersects(&window.content_mask().bounds);
        let near = near || beui_enhance::displaced();
        if let Some(row) = &mut self.row {
            row.prepaint(window, cx);
        } else if near {
            self.build(window, cx);
            if let Some(row) = &mut self.row {
                let room = size(bounds.size.width.into(), AvailableSpace::MinContent);
                height = row.layout_as_root(room, window, cx).height;
                row.prepaint_at(bounds.origin, window, cx);
            }
            if (height - bounds.size.height).abs() >= px(0.5) {
                window.request_animation_frame();
            }
        }
        self.sights.update(cx, |sights, _| {
            sights.0.insert(self.key.clone(), (near, height));
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(row) = &mut self.row {
            row.paint(window, cx);
        }
    }
}
