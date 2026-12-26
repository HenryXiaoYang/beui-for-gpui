//! The counterpart of beUI's `use-width.ts`.

use crate::{prelude::*, style::TailwindExt as _};
use gpui::{
    AvailableSpace, Bounds, Element, GlobalElementId, InspectorElementId, LayoutId, Point,
    ScrollHandle, Size, Style, StyleRefinement, prelude::Refineable as _,
};
use std::panic::Location;

/// A box whose content is made once its own bounds are known, which is in the first frame and in
/// every later one: a plot is right at once and follows its container. As wide as its parent by
/// default; style it like a `div`. Without any width it has no content.
///
/// `build` runs in a scope named `id`, so state it keeps by element id is its own.
pub(crate) fn measured(
    id: impl Into<ElementId>,
    build: impl FnOnce(Bounds<Pixels>, &mut Window, &mut App) -> AnyElement + 'static,
) -> Measured {
    Measured {
        id: id.into(),
        build: Some(Box::new(build)),
        content: None,
        style: StyleRefinement::default().w_full(),
    }
}

type Build = Box<dyn FnOnce(Bounds<Pixels>, &mut Window, &mut App) -> AnyElement>;

pub(crate) struct Measured {
    id: ElementId,
    build: Option<Build>,
    content: Option<AnyElement>,
    style: StyleRefinement,
}

impl Styled for Measured {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Element for Measured {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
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
        style.refine(&self.style);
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
        if bounds.size.width > px(0.)
            && let Some(build) = self.build.take()
        {
            let mut content = build(bounds, window, cx);
            let size = bounds.size.map(AvailableSpace::Definite);
            content.prepaint_as_root(bounds.origin, size, window, cx);
            self.content = Some(content);
        }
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
        if let Some(content) = &mut self.content {
            content.paint(window, cx);
        }
    }
}

/// Puts `child`, at its natural size, where `at` says for that size and the size of the positioned
/// ancestor. In pixels from the ancestor's top left, and not rounded to device pixels as `left`
/// and `top` are.
pub(crate) fn placed(
    child: impl IntoElement,
    at: impl FnOnce(Size<Pixels>, Size<Pixels>, &mut Window, &mut App) -> Point<Pixels> + 'static,
) -> Placed {
    Placed {
        child: child.into_any_element(),
        at: Some(Box::new(at)),
    }
}

type At = Box<dyn FnOnce(Size<Pixels>, Size<Pixels>, &mut Window, &mut App) -> Point<Pixels>>;

pub(crate) struct Placed {
    child: AnyElement,
    at: Option<At>,
}

impl Element for Placed {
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
        let mut style = Style::default();
        style.refine(&StyleRefinement::default().cover());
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
        let natural = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
        let child = self.child.layout_as_root(natural, window, cx);
        if let Some(at) = self.at.take() {
            let origin = bounds.origin + at(child, bounds.size, window, cx);
            self.child.prepaint_at(origin, window, cx);
        }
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
        self.child.paint(window, cx);
    }
}

/// Scrolls sideways to a box in the window that got the focus, as a browser does: to the middle,
/// unless some of it shows already.
pub(crate) fn scroll_to(scroll: &ScrollHandle, target: Bounds<Pixels>) {
    let view = scroll.bounds();
    if target.left() >= view.right() || target.right() <= view.left() {
        let mut offset = scroll.offset();
        offset.x += view.center().x - target.center().x;
        offset.x = offset.x.max(-scroll.max_offset().x).min(px(0.));
        scroll.set_offset(offset);
    }
}

/// Whether more than `threshold` of `bounds` can be seen, for what beUI starts with an
/// `IntersectionObserver` or `whileInView`. Call it while an element is prepainted.
pub(crate) fn in_view(bounds: Bounds<Pixels>, threshold: f32, window: &Window) -> bool {
    crate::interaction::shows(bounds, threshold, 0., window)
}

/// Tailwind's `sm:` breakpoint, which looks at the window's width.
pub(crate) fn sm(window: &Window) -> bool {
    window.viewport_size().width >= px(640.)
}
