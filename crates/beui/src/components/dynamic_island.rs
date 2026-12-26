//! A pill that springs open to show what is going on.

use crate::{Transform, prelude::*};
use gpui::{
    AvailableSpace::MaxContent, Bounds, Element, GlobalElementId, InspectorElementId, LayoutId,
    Refineable as _, Role, Size, Style,
};
use std::panic::Location;

const PILL: [f32; 2] = [126., 37.];
/// Never animated: it is cut to half the height, so a pill grows into a rounded box by itself.
const RADIUS: Pixels = px(32.);

/// A black pill, as at the top of an iPhone, that springs open to the size of the view it shows.
///
/// Pin it to the top of its parent, so that views unfurl downward. The size follows the content,
/// also when that changes while a view is open.
///
/// ```
/// # use beui::{dynamic_island::{DynamicIsland, DynamicIslandView}, prelude::*};
/// # let ringing = true;
/// DynamicIsland::new("island")
///     .view(ringing.then(|| "call".into()))
///     .compact(text("9:41"))
///     .child(DynamicIslandView::new("call").gap_4().child(text("Incoming call")));
/// ```
#[derive(IntoElement)]
pub struct DynamicIsland {
    id: ElementId,
    view: Option<SharedString>,
    compact: Option<DynamicIslandView>,
    views: Vec<DynamicIslandView>,
    style: StyleRefinement,
}

impl DynamicIsland {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            view: None,
            compact: None,
            views: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// The id of the view to show, or `None` for the compact pill.
    pub fn view(mut self, view: Option<SharedString>) -> Self {
        self.view = view;
        self
    }

    /// Adds to what the pill shows while no view is open. Its parts sit side by side.
    pub fn compact(mut self, part: impl IntoElement) -> Self {
        let pill = self.compact.unwrap_or_else(|| {
            DynamicIslandView::new("")
                .min_h(px(PILL[1]))
                .min_w(px(PILL[0]))
                .gap_2()
                .px_4()
                .py_1p5()
                .type_xs()
                .medium()
        });
        self.compact = Some(pill.child(part));
        self
    }

    /// Adds a view. All of them are given in every frame, so that one can still leave.
    pub fn child(mut self, view: DynamicIslandView) -> Self {
        self.views.push(view);
        self
    }

    pub fn children(mut self, views: impl IntoIterator<Item = DynamicIslandView>) -> Self {
        self.views.extend(views);
        self
    }
}

/// Styles the shell.
impl Styled for DynamicIsland {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What a [`DynamicIsland`] shows while its view is this one. A row with some padding, which its
/// styles can change.
pub struct DynamicIslandView {
    id: SharedString,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl DynamicIslandView {
    /// `id` is what [`DynamicIsland::view`] names it by.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
        .px_6()
        .py_4()
    }

    /// The view as it comes or goes, or `None` once it is gone.
    fn slot(
        self,
        id: ElementId,
        active: bool,
        first: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        window.with_id(id.clone(), |window| {
            let mounted = window.use_keyed_state("mounted", cx, |_, _| false);
            if !active && !*mounted.read(cx) {
                return None;
            }
            let reduce = motion::reduced_motion(cx);
            // Opacity, scale, offset and blur, on one spring.
            const SHOWN: [f32; 4] = [1., 1., 0., 0.];
            let (hidden, gone, enter, exit) = if reduce {
                let fade = |duration| Transition::tween(duration, Ease::CSS_OUT);
                let faded = [0., 1., 0., 0.];
                (faded, faded, fade(0.15), fade(0.1))
            } else {
                (
                    [0., 0.9, -8., 5.],
                    // Sucked up into the pill, before the shell can cut it off.
                    [0., 0.9, -6., 0.],
                    Transition::spring_for(0.8, 0.35),
                    Transition::tween(0.08, Ease::OUT),
                )
            };
            let (target, transition) = if active { (SHOWN, enter) } else { (gone, exit) };
            let from = if first { SHOWN } else { hidden };
            let look = animated_from("look", from, target, transition, window, cx);
            let present = active || look != gone;
            mounted.update(cx, |mounted, _| *mounted = present);
            if !present {
                return None;
            }
            let [opacity, scale, y, blur] = look;
            let mut slot = div()
                .id(id)
                .flex()
                .flex_none()
                .items_center()
                .justify_center();
            slot.style().refine(&self.style);
            let slot = effect(slot.children(self.children))
                .opacity(opacity)
                .transform(Transform::new().translate(0., y).scale(scale))
                .origin(0.5, 0.)
                .blur(blur.max(0.));
            Some(slot.into_any_element())
        })
    }
}

impl ParentElement for DynamicIslandView {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for DynamicIslandView {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for DynamicIsland {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let shown = window.use_keyed_state("shown", cx, |_, _| false);
            let first = !shown.update(cx, |shown, _| std::mem::replace(shown, true));
            let expanded = self.view.is_some();
            let compact = self.compact.and_then(|pill| {
                pill.slot(("compact", 0usize).into(), !expanded, first, window, cx)
            });
            let views: Vec<_> = self
                .views
                .into_iter()
                .filter_map(|view| {
                    let active = self.view.as_ref() == Some(&view.id);
                    let id = ElementId::Name(view.id.clone());
                    view.slot(id, active, first, window, cx)
                })
                .collect();
            // In a column, as beUI's views are: one that leaves holds its place above or below
            // the new one until it is gone.
            let mut content = div()
                .flex()
                .flex_col()
                .text_color(theme.background)
                .children(compact)
                .children(views);
            content.style().text.refine(&self.style.text);
            let mut content = content.into_any_element();
            // Measured before the shell is laid out, so that it sets off in the same frame.
            let size = content.layout_as_root(size(MaxContent, MaxContent), window, cx);

            let spring = if motion::reduced_motion(cx) {
                Transition::NONE
            } else {
                Transition::spring_for(0.8, 0.2)
            };
            // It sets off from the pill even if a view is open from the start.
            let mut side = |id: &'static str, pill: f32, natural: Pixels| {
                let natural = f32::from(natural).round();
                px(animated_from(id, pill, natural, spring, window, cx).max(0.))
            };
            let width = side("width", PILL[0], size.width);
            let height = side("height", PILL[1], size.height);

            let mut shell = div()
                .flex()
                .items_start()
                .justify_center()
                .w(width)
                .h(height)
                .rounded(RADIUS)
                .bg(theme.foreground);
            shell.style().refine(&self.style);
            let radius = shell.style().corner_radii.top_left;
            let radius = radius.map_or(RADIUS, |radius| radius.to_pixels(window.rem_size()));
            let shell = shell.overflow_hidden().child(Measured { content, size });
            div()
                .id(id)
                .relative()
                .role(Role::Status)
                .child(box_shadow(
                    radius,
                    [shadow(0., 25., 50., -12., gpui::black().opacity(0.25))],
                ))
                .child(effect(shell).rounded(radius).clip())
        })
    }
}

/// Content that has been laid out already.
struct Measured {
    content: AnyElement,
    size: Size<Pixels>,
}

impl Element for Measured {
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
        let style = Style {
            size: self.size.map(Into::into),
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
        self.content.prepaint_at(bounds.origin, window, cx);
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
        self.content.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interaction::BoundsTracker;
    use gpui::{Context, Render, TestAppContext, VisualTestContext};
    use std::time::Duration;

    #[derive(Default)]
    struct Stage {
        view: Option<SharedString>,
        width: f32,
        views: Vec<&'static str>,
        shell: Option<BoundsTracker>,
    }

    impl Render for Stage {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let shell = bounds_tracker("shell", window, cx);
            self.shell = Some(shell.clone());
            let views = self.views.iter().map(|id| {
                let content = div().w(px(self.width)).h(px(68.));
                DynamicIslandView::new(*id).child(content)
            });
            let island = DynamicIsland::new("island")
                .view(self.view.clone())
                .compact(text("9:41"))
                .children(views);
            div()
                .flex()
                .items_start()
                .child(div().relative().child(island).child(shell.probe()))
        }
    }

    fn stage(cx: &mut TestAppContext) -> (gpui::Entity<Stage>, &mut VisualTestContext) {
        cx.update(crate::init);
        cx.add_window_view(|_, _| Stage {
            width: 152.,
            views: vec!["a", "b"],
            ..Stage::default()
        })
    }

    /// The shell's size after a change and some time.
    fn after(
        milliseconds: u64,
        stage: &gpui::Entity<Stage>,
        cx: &mut VisualTestContext,
        change: impl FnOnce(&mut Stage),
    ) -> [f32; 2] {
        stage.update(cx, |stage, cx| {
            change(stage);
            cx.notify();
        });
        cx.run_until_parked();
        for _ in 0..milliseconds / 16 {
            cx.executor().advance_clock(Duration::from_millis(16));
            cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        }
        let bounds = stage.read_with(cx, |stage, cx| stage.shell.as_ref()?.get(cx));
        let size = bounds.expect("the shell").size;
        [size.width.into(), size.height.into()]
    }

    #[gpui::test]
    fn it_follows_its_content(cx: &mut TestAppContext) {
        let (stage, cx) = stage(cx);
        assert_eq!(after(1000, &stage, cx, |_| ()), PILL);
        let open = |stage: &mut Stage| stage.view = Some("a".into());
        let [width, _] = after(96, &stage, cx, open);
        assert!(width > 130. && width < 200., "{width} on the way");
        assert_eq!(after(3000, &stage, cx, |_| ()), [200., 100.]);
        let wider = |stage: &mut Stage| stage.width = 252.;
        assert_eq!(after(3000, &stage, cx, wider), [300., 100.]);
    }

    #[gpui::test]
    fn it_ends_right_after_rapid_changes_and_views_that_go(cx: &mut TestAppContext) {
        let (stage, cx) = stage(cx);
        for view in [Some("a"), Some("b"), None, Some("a"), Some("b"), Some("a")] {
            after(32, &stage, cx, |stage| stage.view = view.map(Into::into));
        }
        assert_eq!(after(3000, &stage, cx, |_| ()), [200., 100.]);
        // Without a view of that id there is nothing to show.
        let size = after(3000, &stage, cx, |stage| stage.views.clear());
        assert_eq!(size, [0., 0.]);
        assert_eq!(after(3000, &stage, cx, |stage| stage.view = None), PILL);
    }
}
