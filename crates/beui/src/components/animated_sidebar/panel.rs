//! The sidebar itself: a panel that folds, or a sheet in a narrow window.

use super::context::{AnimatedSidebarContext, Provide};
use crate::{
    modal::{cycle_focus, inert, trap_focus},
    overlay::{Dismiss, overlay},
    prelude::*,
    shadow::Shadow,
};
use gpui::Role;

/// The edge of the page that a sidebar is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarSide {
    /// The left edge. The sidebar goes before the page in the provider.
    #[default]
    Left,
    /// The right edge. The sidebar goes after the page in the provider.
    Right,
}

/// How a sidebar stands out from the page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarVariant {
    /// A line between them.
    #[default]
    Sidebar,
    /// The sidebar is a card.
    Floating,
    /// The page is a card.
    Inset,
}

/// What a sidebar does when it isn't open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarCollapsible {
    /// Shows only the icons.
    #[default]
    Icon,
    /// Slides out.
    Offcanvas,
    /// Stays as it is.
    None,
}

type Restyle = Box<dyn FnOnce(StyleRefinement) -> StyleRefinement>;

/// A sidebar for an [`AnimatedSidebarProvider`](super::AnimatedSidebarProvider), which has its
/// example. Its children are usually an [`AnimatedSidebarHeader`](super::AnimatedSidebarHeader), an
/// [`AnimatedSidebarContent`](super::AnimatedSidebarContent) and an
/// [`AnimatedSidebarFooter`](super::AnimatedSidebarFooter).
///
/// The panel is as high as the window. Give it another height with
/// [`panel_style`](Self::panel_style).
#[derive(Default, IntoElement)]
pub struct AnimatedSidebar {
    side: SidebarSide,
    variant: SidebarVariant,
    collapsible: SidebarCollapsible,
    aria_label: Option<SharedString>,
    panel_style: Option<Restyle>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl AnimatedSidebar {
    /// A sidebar on the left that folds into a rail of icons. It panics when it is drawn outside an
    /// [`AnimatedSidebarProvider`](super::AnimatedSidebarProvider).
    pub fn new() -> Self {
        Self::default()
    }

    /// The edge of the page it is on, [`SidebarSide::Left`] by default. The order of the children
    /// in the provider has to match.
    pub fn side(mut self, side: SidebarSide) -> Self {
        self.side = side;
        self
    }

    /// How it stands out from the page, [`SidebarVariant::Sidebar`] by default. The sheet of a
    /// narrow window ignores it.
    pub fn variant(mut self, variant: SidebarVariant) -> Self {
        self.variant = variant;
        self
    }

    /// What it does when it isn't open, [`SidebarCollapsible::Icon`] by default. The sheet of a
    /// narrow window ignores it.
    pub fn collapsible(mut self, collapsible: SidebarCollapsible) -> Self {
        self.collapsible = collapsible;
        self
    }

    /// Names the sidebar for assistive technology, instead of
    /// [`AnimatedSidebarLabels::label`](super::AnimatedSidebarLabels::label).
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Restyles the panel, which holds the children inside the space the sidebar takes up. The
    /// sheet of a narrow window ignores it and has the styles of the sidebar itself.
    pub fn panel_style(
        mut self,
        style: impl FnOnce(StyleRefinement) -> StyleRefinement + 'static,
    ) -> Self {
        self.panel_style = Some(Box::new(style));
        self
    }
}

impl ParentElement for AnimatedSidebar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for AnimatedSidebar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Critically damped, so that it doesn't bounce off the width of the rail.
const FOLD: Transition = Transition::spring(380., 35., 0.75);
const SLIDE: Transition = Transition::tween(0.36, Ease::DRAWER);
const REDUCED: Transition = Transition::tween(0.16, Ease::OUT);

/// Tailwind's `shadow-sm`.
pub(super) const SHADOW_SM: [Shadow; 2] = [cast(1., 3., 0.), cast(1., 2., -1.)];

const fn cast(y: f32, blur: f32, spread: f32) -> Shadow {
    Shadow {
        x: 0.,
        y,
        blur,
        spread,
        color: Hsla {
            h: 0.,
            s: 0.,
            l: 0.,
            a: 0.1,
        },
        inset: false,
    }
}

impl RenderOnce for AnimatedSidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = AnimatedSidebarContext::current();
        window.with_id("sidebar", |window| {
            if context.is_mobile() {
                self.sheet(&context, window, cx)
            } else {
                self.panel(&context, window, cx)
            }
        })
    }
}

impl AnimatedSidebar {
    fn panel(
        self,
        context: &AnimatedSidebarContext,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let reduced = motion::reduced_motion(cx);
        let shared = context.shared();
        if shared.variant.replace(self.variant) != self.variant {
            // The page may have been built already, before the sidebar on its right.
            window.request_animation_frame();
        }
        let _ = shared
            .state
            .update(cx, |state, _| state.variant = self.variant);
        let right = self.side == SidebarSide::Right;
        let collapsed = self.collapsible != SidebarCollapsible::None && !shared.open;
        let gone = collapsed && self.collapsible == SidebarCollapsible::Offcanvas;
        let width = match (gone, collapsed) {
            (true, _) => px(0.),
            (_, true) => shared.icon_width,
            _ => shared.width,
        };
        let fold = if reduced { Transition::NONE } else { FOLD };
        let width = animated("width", width, fold, window, cx).max(px(0.));
        let slide = if reduced { REDUCED } else { SLIDE };
        let shown = animated("shown", if gone { 0. } else { 1. }, slide, window, cx);
        let hidden = gone && shown == 0. && width == px(0.);

        let floats = self.variant != SidebarVariant::Sidebar;
        let height: gpui::Length = if shared.fills {
            gpui::relative(1.).into()
        } else {
            (window.viewport_size().height - px(if floats { 16. } else { 0. })).into()
        };
        let radius = px(16.);
        let mut panel = div()
            .id("panel")
            .relative()
            .flex()
            .flex_none()
            .flex_col()
            .h(height)
            .w_full()
            .overflow_hidden()
            .bg(theme.background)
            .border_color(theme.border)
            .map(|this| match self.variant {
                SidebarVariant::Sidebar if right => this.border_l_1(),
                SidebarVariant::Sidebar => this.border_r_1(),
                SidebarVariant::Floating => this.rounded(radius).border_1(),
                SidebarVariant::Inset => this.rounded(radius),
            });
        if let Some(restyle) = self.panel_style {
            let style = restyle(StyleRefinement::default());
            panel.style().refine(&style);
        }
        let panel = panel.children(self.children);
        // It keeps its width as it slides out from under the page.
        let full = if self.collapsible == SidebarCollapsible::Offcanvas {
            shared.width
        } else {
            width
        };
        let away = f32::from(full) * (1. - shown) * if right { 1. } else { -1. };
        let panel = effect(panel)
            .opacity(shown)
            .transform(crate::Transform::new().translate(away, 0.));
        let mut aside = div()
            .id("sidebar")
            .relative()
            .flex_none()
            .w(width)
            .role(Role::Complementary)
            .aria_label(
                self.aria_label
                    .unwrap_or_else(|| shared.labels.label.clone()),
            );
        aside.style().refine(&self.style);
        if hidden {
            // Its content is still built, or it would forget its state.
            aside = aside.hidden();
        }
        let shadow =
            (self.variant == SidebarVariant::Floating).then(|| box_shadow(radius, SHADOW_SM));
        let aside = aside.child(
            div()
                .h_full()
                .w(full)
                .when(floats, |this| this.p_2())
                .child(div().relative().size_full().children(shadow).child(panel)),
        );
        Provide::new(context.inside(collapsed, right), aside).into_any_element()
    }

    fn sheet(
        self,
        context: &AnimatedSidebarContext,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let reduced = motion::reduced_motion(cx);
        let shared = context.shared();
        let open = shared.open_mobile;
        let right = self.side == SidebarSide::Right;
        let focus = trap_focus(open, window, cx);
        let bounds = bounds_tracker("bounds", window, cx);
        let slide = if reduced { REDUCED } else { SLIDE };
        let shown = animated("sheet", if open { 1. } else { 0. }, slide, window, cx);
        if !open && shown == 0. {
            return gpui::Empty.into_any_element();
        }
        let view = window.viewport_size();
        let width = shared.mobile_width.min(view.width * 0.88);
        let (away, opacity) = if reduced {
            (px(0.), shown)
        } else {
            (width * (shown - 1.), 1.)
        };
        let close = context.clone();
        let scrim = div()
            .id("scrim")
            .cover()
            .bg(alpha(gpui::black(), 0.4 * shown))
            .role(Role::Button)
            .aria_label(shared.labels.close.clone())
            .when(open, |this| {
                this.on_click(move |_, window, cx| close.set_open_mobile(false, window, cx))
            });
        let mut panel = div()
            .id("sheet")
            .track_focus(&focus)
            .absolute()
            .top_0()
            .bottom_0()
            .flex()
            .flex_col()
            .w(width)
            .bg(theme.background)
            .border_color(theme.border)
            .map(|this| match self.side {
                SidebarSide::Left => this.left(away).border_r_1(),
                SidebarSide::Right => this.right(away).border_l_1(),
            })
            .occlude()
            .role(Role::Dialog)
            .aria_label(
                self.aria_label
                    .unwrap_or_else(|| shared.labels.label.clone()),
            )
            .aria(|node| node.set_modal())
            .child(box_shadow(
                px(0.),
                [shadow(0., 25., 50., -12., alpha(gpui::black(), 0.25))],
            ))
            .child(bounds.probe())
            .children(self.children)
            .when(open, |this| {
                this.on_key_down(move |event, window, cx| cycle_focus(event, &focus, window, cx))
            });
        panel.style().refine(&self.style);
        let panel = Provide::new(context.inside(false, right), panel);
        let layer = overlay(
            "layer",
            div()
                .size_full()
                .child(scrim)
                .child(inert(effect(panel).opacity(opacity), !open)),
        );
        if !open {
            return layer.into_any_element();
        }
        let close = context.clone();
        layer
            .modal()
            .panel(&bounds)
            .on_dismiss(move |reason, window, cx| {
                // The scrim takes care of presses, on release.
                if reason == Dismiss::Escape {
                    close.set_open_mobile(false, window, cx);
                }
            })
            .into_any_element()
    }
}
