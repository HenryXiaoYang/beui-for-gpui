//! A highlight that glides between hovered rows.

use crate::{glide::glide, prelude::*};
use gpui::{
    Bounds, Element, FocusHandle, GlobalElementId, HoverListenerMode, InspectorElementId, LayoutId,
    Role,
};

/// A list with one highlight that fades in behind the row under the pointer or the keyboard focus,
/// and glides along as either moves.
///
/// Each child is a row. The highlight is painted under the rows, so give them no background.
///
/// ```
/// # use beui::{shared_layout_bg::SharedLayoutBg, prelude::*};
/// SharedLayoutBg::new("mail")
///     .child(div().py_3().child(text("Inbox")))
///     .child(div().py_3().child(text("Drafts")));
/// ```
#[derive(IntoElement)]
pub struct SharedLayoutBg {
    id: ElementId,
    inset: f32,
    pill_height: Option<f32>,
    pill_style: StyleRefinement,
    role: Option<Role>,
    aria_label: Option<SharedString>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl SharedLayoutBg {
    /// `id` is unique among its siblings. It stacks its children and fills the width of its parent.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            inset: 20.,
            pill_height: None,
            pill_style: StyleRefinement::default(),
            role: None,
            aria_label: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// How far the highlight reaches past each side of a row, in pixels. 20 by default.
    pub fn inset(mut self, inset: impl Into<Pixels>) -> Self {
        self.inset = f32::from(inset.into());
        self
    }

    /// Highlights only this much of a row from its top, for rows that contain nested rows. The
    /// whole row by default.
    pub fn pill_height(mut self, height: impl Into<Pixels>) -> Self {
        self.pill_height = Some(f32::from(height.into()));
        self
    }

    /// Restyles the highlight, which is `muted` at 80% with 16px corners.
    pub fn pill_style(mut self, style: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.pill_style = style(self.pill_style);
        self
    }

    /// What the list is to assistive technology, such as a list or a tree.
    pub fn role(mut self, role: Role) -> Self {
        self.role = Some(role);
        self
    }

    /// Names the list for assistive technology. Does nothing without a [`role`](Self::role).
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}

impl ParentElement for SharedLayoutBg {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for SharedLayoutBg {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Which row has the highlight.
#[derive(Debug, Default, PartialEq)]
struct Highlight {
    active: Option<usize>,
    /// The last active row, where the highlight fades out.
    shown: usize,
    hovering: bool,
    focused: Option<usize>,
}

impl Highlight {
    fn activate(&mut self, row: usize) {
        self.active = Some(row);
        self.shown = row;
    }

    fn enter(&mut self, row: usize) {
        self.hovering = true;
        self.activate(row);
    }

    /// The pointer left the list. The highlight goes back to the focused row, where beUI's stays on
    /// the row the pointer was on.
    fn leave(&mut self) {
        self.hovering = false;
        match self.focused {
            Some(row) => self.activate(row),
            None => self.active = None,
        }
    }

    fn focus(&mut self, row: Option<usize>) {
        if self.focused == row {
            return;
        }
        self.focused = row;
        match row {
            Some(row) => self.activate(row),
            None if !self.hovering => self.active = None,
            None => {}
        }
    }
}

const FADE: Transition = Transition::tween(0.3, Ease(0.25, 0.1, 0.35, 1.));

impl RenderOnce for SharedLayoutBg {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduced = motion::reduced_motion(cx);
        window.with_id(self.id.clone(), |window| {
            let handles = window.use_keyed_state("handles", cx, |_, _| Vec::<FocusHandle>::new());
            let handles = handles.update(cx, |handles, cx| {
                while handles.len() < self.children.len() {
                    handles.push(cx.focus_handle());
                }
                handles.clone()
            });
            let focused = handles
                .iter()
                .position(|handle| handle.contains_focused(window, cx));
            let highlight = window.use_keyed_state("highlight", cx, |_, _| Highlight::default());
            let (active, shown) = highlight.update(cx, |highlight, _| {
                highlight.focus(focused);
                (highlight.active.is_some(), highlight.shown)
            });
            let presence = presence("presence", active, FADE, FADE, window, cx);
            let spring = if reduced {
                Transition::NONE
            } else {
                motion::SPRING_LAYOUT
            };
            let glide = glide("pill", spring, window, cx);

            let (inset, pill_height) = (self.inset, self.pill_height);
            let rows =
                self.children
                    .into_iter()
                    .zip(handles)
                    .enumerate()
                    .map(|(row, (child, handle))| {
                        let target = (presence.is_some() && row == shown).then(|| {
                            let target = glide.target(row).left(px(-inset)).right(px(-inset));
                            match pill_height {
                                Some(height) => target.bottom_auto().h(px(height)),
                                None => target,
                            }
                        });
                        let highlight = highlight.clone();
                        let row = div()
                            .id(row)
                            .relative()
                            .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
                            .on_hover(move |hovered, _, cx| {
                                if *hovered {
                                    highlight.update(cx, |highlight, cx| {
                                        highlight.enter(row);
                                        cx.notify();
                                    });
                                }
                            })
                            .children(target)
                            .child(child);
                        focus_within(handle, row).into_any_element()
                    });
            let rows: Vec<AnyElement> = rows.collect();

            let progress = presence.map_or(0., |presence| presence.progress);
            let mut pill = div()
                .size_full()
                .rounded(px(16.))
                .bg(alpha(theme.muted, 0.8));
            pill.style().refine(&self.pill_style);
            let blur = if reduced { 0. } else { 6. * (1. - progress) };
            let pill = effect(pill).opacity(progress).blur(blur);

            let mut list = div()
                .id(self.id)
                .relative()
                .flex()
                .flex_col()
                .w_full()
                .when_some(self.role, |this, role| this.role(role))
                .when_some(self.aria_label, |this, label| this.aria_label(label))
                .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
                .on_hover(move |hovered, _, cx| {
                    if !*hovered {
                        highlight.update(cx, |highlight, cx| {
                            highlight.leave();
                            cx.notify();
                        });
                    }
                });
            list.style().refine(&self.style);
            glide.fill(list, pill, rows)
        })
    }
}

/// Lets `handle` tell whether the focus is inside `child`, without taking focus itself as
/// `track_focus` would on a press.
fn focus_within(handle: FocusHandle, child: impl IntoElement) -> FocusWithin {
    FocusWithin {
        handle,
        child: child.into_any_element(),
    }
}

struct FocusWithin {
    handle: FocusHandle,
    child: AnyElement,
}

impl Element for FocusWithin {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        window.set_focus_handle(&self.handle, cx);
        self.child.prepaint(window, cx);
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

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Modifiers, TestAppContext, VisualTestContext};
    use std::time::Duration;

    struct Stage(usize);

    impl gpui::Render for Stage {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let rows = (0..self.0).map(|_| div().h(px(20.)));
            SharedLayoutBg::new("list").children(rows)
        }
    }

    fn at_rest(cx: &mut VisualTestContext) -> bool {
        for _ in 0..120 {
            cx.executor().advance_clock(Duration::from_millis(16));
            if cx.update(|window, cx| window.simulate_next_frame(cx)) == 0 {
                return true;
            }
            cx.run_until_parked();
        }
        false
    }

    #[gpui::test]
    fn rows_may_go_while_one_is_highlighted(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (stage, cx) = cx.add_window_view(|_, _| Stage(1000));
        for y in [5., 45., 65.] {
            cx.simulate_mouse_move(point(px(50.), px(y)), None, Modifiers::default());
        }
        for rows in [2, 0, 4] {
            stage.update(cx, |stage, cx| {
                stage.0 = rows;
                cx.notify();
            });
            cx.run_until_parked();
            assert!(at_rest(cx));
        }
    }

    #[test]
    fn the_highlight_returns_to_the_focused_row() {
        let mut highlight = Highlight::default();
        highlight.focus(Some(0));
        highlight.enter(2);
        highlight.leave();
        assert_eq!(highlight.active, Some(0));
        highlight.focus(None);
        assert_eq!((highlight.active, highlight.shown), (None, 0));
    }

    #[test]
    fn hover_keeps_the_highlight_after_focus_leaves() {
        let mut highlight = Highlight::default();
        highlight.enter(1);
        highlight.focus(Some(3));
        highlight.focus(None);
        assert_eq!(highlight.active, Some(3));
        highlight.leave();
        assert_eq!(highlight.active, None);
    }
}
