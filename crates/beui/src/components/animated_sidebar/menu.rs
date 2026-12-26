//! Lists of buttons, and the lists that open under one.

use super::context::AnimatedSidebarContext;
use crate::{prelude::*, shared_layout_bg::SharedLayoutBg};
use gpui::{Bounds, Element, GlobalElementId, InspectorElementId, LayoutId, Role, relative};
use std::panic::Location;

type Restyle = Box<dyn FnOnce(StyleRefinement) -> StyleRefinement>;

/// A list of [`AnimatedSidebarMenuItem`]s with a highlight that glides to the one under the pointer
/// or the keyboard focus.
#[derive(IntoElement)]
pub struct AnimatedSidebarMenu {
    id: ElementId,
    whole: bool,
    pill_style: Option<Restyle>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl AnimatedSidebarMenu {
    /// Starts empty. `id` must be unique among the menus of the sidebar.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            whole: false,
            pill_style: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Makes the highlight cover the whole item with its open submenu, not only its button.
    pub fn highlight_whole_items(mut self, whole: bool) -> Self {
        self.whole = whole;
        self
    }

    /// Restyles the highlight, which is `muted` at 70% and a pill.
    pub fn pill_style(
        mut self,
        style: impl FnOnce(StyleRefinement) -> StyleRefinement + 'static,
    ) -> Self {
        self.pill_style = Some(Box::new(style));
        self
    }
}

impl ParentElement for AnimatedSidebarMenu {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for AnimatedSidebarMenu {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for AnimatedSidebarMenu {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = alpha(cx.theme().muted, 0.7);
        let restyle = self.pill_style;
        let mut menu = SharedLayoutBg::new(self.id)
            .role(Role::List)
            .inset(0.)
            .when(!self.whole, |this| this.pill_height(36.))
            .pill_style(move |pill| {
                let pill = pill.rounded_full().bg(color);
                match restyle {
                    Some(restyle) => restyle(pill),
                    None => pill,
                }
            })
            .min_w_0()
            .gap_0p5()
            .children(self.children);
        menu.style().refine(&self.style);
        menu
    }
}

/// A place in an [`AnimatedSidebarMenu`], for an
/// [`AnimatedSidebarMenuButton`](super::AnimatedSidebarMenuButton) and, behind it, an
/// [`AnimatedSidebarMenuSub`]. It springs along when something above it opens or closes, as in beUI
/// also with reduced motion.
#[derive(IntoElement)]
pub struct AnimatedSidebarMenuItem {
    id: ElementId,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl AnimatedSidebarMenuItem {
    /// `id` must be unique in its menu, and stay the same for the item to glide to a new place.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }
}

impl ParentElement for AnimatedSidebarMenuItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for AnimatedSidebarMenuItem {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for AnimatedSidebarMenuItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut item = div()
            .id(self.id.clone())
            .relative()
            .w_full()
            .role(Role::ListItem)
            .children(self.children);
        item.style().refine(&self.style);
        SpringAlong {
            id: self.id,
            context: AnimatedSidebarContext::current(),
            child: item.into_any_element(),
        }
    }
}

/// `motion`'s `layout="position"`: shows its child on the way from where it was to where it is
/// laid out now, both relative to the sidebar's anchor.
struct SpringAlong {
    id: ElementId,
    context: AnimatedSidebarContext,
    child: AnyElement,
}

impl Element for SpringAlong {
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
        (self.child.request_layout(window, cx), ())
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
        let place = f32::from(bounds.top() - self.context.anchor.get().y);
        let collapsed = self.context.is_collapsed();
        let at = window.with_id(self.id.clone(), |window| {
            // Items don't move for the sidebar itself, which closes the submenus as it folds.
            let was = window.use_keyed_state("collapsed", cx, |_, _| collapsed);
            let folds = was.update(cx, |was, _| std::mem::replace(was, collapsed) != collapsed);
            let spring = if folds {
                Transition::NONE
            } else {
                motion::SPRING_LAYOUT_FROM_REST
            };
            animated("place", place, spring, window, cx)
        });
        window.with_element_offset(point(px(0.), px(at - place)), |window| {
            self.child.prepaint(window, cx);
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
        self.child.paint(window, cx);
    }
}

/// A list that unrolls under a button, for
/// [`AnimatedSidebarMenuSubButton`](super::AnimatedSidebarMenuSubButton)s, which arrive one after
/// the other. It stays closed while the sidebar shows only icons.
#[derive(IntoElement)]
pub struct AnimatedSidebarMenuSub {
    open: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl AnimatedSidebarMenuSub {
    /// Starts closed. Put it in an [`AnimatedSidebarMenuItem`], after the button.
    pub fn new() -> Self {
        Self {
            open: false,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Whether the list shows, `false` by default. Keep it yourself, and change it in the button's
    /// `on_select`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
}

impl Default for AnimatedSidebarMenuSub {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for AnimatedSidebarMenuSub {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for AnimatedSidebarMenuSub {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const UNROLL: Transition = Transition::tween(0.2, Ease::OUT);
const ROLL_UP: Transition = Transition::tween(0.14, Ease::OUT);
const ARRIVE: Transition = Transition::tween(0.18, Ease::OUT);
/// What `motion` does with nothing said.
const LEAVE_FADE: Transition = Transition::tween(0.3, Ease(0.25, 0.1, 0.35, 1.));
const LEAVE_MOVE: Transition = Transition::spring(500., 25., 1.);

/// When the item at `index` of `count` sets off: the first one first as they arrive, and the last
/// one first as they leave.
fn stagger(open: bool, index: usize, count: usize) -> f32 {
    if open {
        0.035 + index as f32 * 0.045
    } else {
        count.saturating_sub(index + 1) as f32 * 0.025
    }
}

impl RenderOnce for AnimatedSidebarMenuSub {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let open = self.open && !AnimatedSidebarContext::current().is_collapsed();
        let reduced = motion::reduced_motion(cx);
        window.with_id("sub", |window| {
            let was_open = window.use_keyed_state("was-open", cx, |_, _| open);
            let first = if *was_open.read(cx) { 1. } else { 0. };
            let roll = match (reduced, open) {
                (true, _) => Transition::tween(0.12, Ease::CSS_OUT),
                (_, true) => UNROLL,
                _ => ROLL_UP,
            };
            let target = if open { 1. } else { 0. };
            let shown = animated("shown", target, roll, window, cx);
            let bounds = bounds_tracker("bounds", window, cx);
            if !open && shown == 0. {
                was_open.update(cx, |was_open, _| *was_open = false);
                return gpui::Empty.into_any_element();
            }

            let count = self.children.len();
            let rows: Vec<_> = self
                .children
                .into_iter()
                .enumerate()
                .map(|(index, child)| {
                    let row = div()
                        .id(index)
                        .relative()
                        .min_w_0()
                        .role(Role::ListItem)
                        .child(child);
                    if reduced {
                        return effect(row);
                    }
                    let wait = stagger(open, index, count);
                    let (fade, slide) = if open {
                        (ARRIVE, ARRIVE)
                    } else {
                        (LEAVE_FADE, LEAVE_MOVE)
                    };
                    window.with_id(index, |window| {
                        let fade = fade.delay(wait);
                        let faded = animated_from("fade", first, target, fade, window, cx);
                        let slide = slide.delay(wait);
                        let place = |shown: f32| -6. * (1. - shown);
                        let y = animated_from("y", place(first), place(target), slide, window, cx);
                        effect(row)
                            .opacity(faded.clamp(0., 1.))
                            .blur(3. * (1. - faded))
                            .transform(crate::Transform::new().translate(0., y))
                    })
                })
                .collect();
            let mut list = div()
                .id("list")
                .relative()
                .mt_1()
                .ml_5()
                .flex()
                .flex_col()
                .min_w_0()
                .gap_0p5()
                .border_l_1()
                .border_color(cx.theme().border)
                .pl_3();
            list.style().refine(&self.style);
            let list = effect(list.role(Role::List).children(rows)).opacity(shown);
            let list = if reduced {
                list
            } else {
                // beUI's `clip-path`, which also cuts the corners while it is open.
                list.mask(
                    div()
                        .w_full()
                        .h(relative(shown.clamp(0., 1.)))
                        .rounded(px(8.))
                        .bg(gpui::black()),
                )
            };
            if open {
                return div()
                    .relative()
                    .child(bounds.probe())
                    .child(list)
                    .into_any_element();
            }
            // While it leaves, the rest of the sidebar already closes the gap.
            let width = bounds.get(cx).map(|bounds| bounds.size.width);
            div()
                .relative()
                .h(px(0.))
                .child(
                    div()
                        .absolute()
                        // `popLayout` counts the margins of what leaves twice.
                        .top_1()
                        .left_5()
                        .map(|this| match width {
                            Some(width) => this.w(width),
                            None => this.w_full(),
                        })
                        .child(list),
                )
                .into_any_element()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::stagger;

    #[test]
    fn items_arrive_from_the_top_and_leave_from_the_bottom() {
        let order = |open| [0, 1, 2].map(|index| stagger(open, index, 3));
        assert_eq!(order(true), [0.035, 0.08, 0.125]);
        assert_eq!(order(false), [0.05, 0.025, 0.]);
    }
}
