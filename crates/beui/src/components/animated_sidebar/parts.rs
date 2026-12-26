//! The areas of a sidebar and the buttons that toggle it.

use super::{
    SidebarVariant,
    context::{AnimatedSidebarContext, Provide},
};
use crate::{aria::spoken, interaction::focus_visible, prelude::*};
use gpui::{ClickEvent, CursorStyle, Role, Stateful};

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// An area with a layout of its own that children go into.
macro_rules! area {
    ($(#[$doc:meta])* $name:ident, |$this:ident, $window:ident, $cx:ident| $build:expr) => {
        $(#[$doc])*
        #[derive(Default, IntoElement)]
        pub struct $name {
            children: Vec<AnyElement>,
            style: StyleRefinement,
        }

        impl $name {
            /// Starts empty. Add what goes in it with `child` or `children`.
            pub fn new() -> Self {
                Self::default()
            }
        }

        impl ParentElement for $name {
            fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
                self.children.extend(elements);
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.style
            }
        }

        impl RenderOnce for $name {
            fn render($this, $window: &mut Window, $cx: &mut App) -> impl IntoElement {
                $build
            }
        }
    };
}

/// `area` with the children and the style of the part it is for.
fn filled(mut area: gpui::Div, children: Vec<AnyElement>, style: &StyleRefinement) -> gpui::Div {
    area.style().refine(style);
    area.children(children)
}

area!(
    /// The top of a sidebar, which stays while the rest scrolls.
    AnimatedSidebarHeader,
    |self, _window, _cx| {
        let area = div().flex().flex_none().flex_col().gap_2().p_3();
        filled(area, self.children, &self.style)
    }
);

area!(
    /// The middle of a sidebar, which scrolls. Styles go to what is scrolled.
    AnimatedSidebarContent,
    |self, window, cx| {
        let scroll = window
            .use_keyed_state("sidebar-scroll", cx, |_, _| gpui::ScrollHandle::new())
            .read(cx)
            .clone();
        let column = div()
            .flex()
            .flex_none()
            .flex_col()
            .w_full()
            .gap_2()
            .px_2()
            .py_2();
        let column = filled(column, self.children, &self.style);
        div()
            .id("sidebar-content")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_x_hidden()
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .child(Provide::new(
                AnimatedSidebarContext::current().scrolled(&scroll),
                column,
            ))
    }
);

area!(
    /// The bottom of a sidebar, which stays while the rest scrolls.
    AnimatedSidebarFooter,
    |self, _window, cx| {
        let area = div()
            .flex()
            .flex_none()
            .flex_col()
            .gap_2()
            .border_t_1()
            .border_color(cx.theme().border)
            .p_3();
        filled(area, self.children, &self.style)
    }
);

area!(
    /// A label and a menu that belong together.
    AnimatedSidebarGroup,
    |self, _window, _cx| {
        let area = div().flex().flex_col().w_full().min_w_0().px_1().py_1p5();
        filled(area, self.children, &self.style)
    }
);

area!(
    /// What is under the label of an [`AnimatedSidebarGroup`].
    AnimatedSidebarGroupContent,
    |self, _window, _cx| filled(div().w_full().min_w_0(), self.children, &self.style)
);

area!(
    /// The page next to a sidebar. Beside one with [`SidebarVariant::Inset`] it is a card.
    AnimatedSidebarInset,
    |self, window, cx| {
        let context = AnimatedSidebarContext::current();
        let shared = context.shared();
        let card = !shared.mobile && shared.variant.get() == SidebarVariant::Inset;
        let area = div()
            .relative()
            .flex()
            .flex_1()
            .flex_col()
            .min_w_0()
            .min_h(if shared.fills {
                px(0.)
            } else {
                window.viewport_size().height
            })
            .bg(cx.theme().background)
            .when(card, |this| {
                this.m_2()
                    .ml_0()
                    .rounded(px(16.))
                    .child(box_shadow(px(16.), super::panel::SHADOW_SM))
            });
        filled(area, self.children, &self.style)
    }
);

/// The heading of an [`AnimatedSidebarGroup`], in capitals. It fades out while the sidebar shows
/// only icons, and its space stays.
#[derive(IntoElement)]
pub struct AnimatedSidebarGroupLabel {
    label: SharedString,
    style: StyleRefinement,
}

impl AnimatedSidebarGroupLabel {
    /// `label` is drawn in capitals, and screen readers get it as it is written.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for AnimatedSidebarGroupLabel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for AnimatedSidebarGroupLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = AnimatedSidebarContext::current();
        let collapsed = context.is_collapsed();
        let id = context.shared().names.id(&self.label);
        let shown = if collapsed { 0. } else { 1. };
        let shown = window.with_id(id.clone(), |window| {
            animated("shown", shown, Transition::CSS, window, cx)
        });
        let label = div().id(id);
        let mut label = if collapsed {
            label
        } else {
            spoken(label, self.label.clone())
        };
        label = label
            .mb_1()
            .h_7()
            .overflow_hidden()
            .px_2()
            .type_ratio(11.)
            .medium()
            .text_color(cx.theme().muted_foreground)
            .opacity(shown)
            .child(text(self.label.to_uppercase()).tracking(0.14).nowrap());
        label.style().refine(&self.style);
        label
    }
}

/// A round button that does something to the sidebar.
macro_rules! control {
    ($(#[$doc:meta])* $name:ident, $offset:expr, $label:ident, $expanded:expr, $run:expr) => {
        $(#[$doc])*
        #[derive(IntoElement)]
        pub struct $name {
            id: ElementId,
            aria_label: Option<SharedString>,
            on_click: Option<OnClick>,
            children: Vec<AnyElement>,
            style: StyleRefinement,
        }

        impl $name {
            /// An empty round button of 40px, which needs an icon as its child. `id` must be unique
            /// among its siblings.
            pub fn new(id: impl Into<ElementId>) -> Self {
                Self {
                    id: id.into(),
                    aria_label: None,
                    on_click: None,
                    children: Vec::new(),
                    style: StyleRefinement::default(),
                }
            }

            /// Replaces the name from [`AnimatedSidebarLabels`](super::AnimatedSidebarLabels).
            pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
                self.aria_label = Some(label.into());
                self
            }

            /// Called before the sidebar changes.
            pub fn on_click(
                mut self,
                handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.on_click = Some(Box::new(handler));
                self
            }
        }

        impl ParentElement for $name {
            fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
                self.children.extend(elements);
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.style
            }
        }

        impl RenderOnce for $name {
            fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
                let context = AnimatedSidebarContext::current();
                let label = context.shared().labels.$label.clone();
                let expanded: Option<bool> = $expanded(&context);
                let on_click = self.on_click;
                let mut button = round_button(self.id, $offset, window, cx)
                    .aria_label(self.aria_label.unwrap_or(label))
                    .when_some(expanded, |this, expanded| this.aria_expanded(expanded))
                    .on_click({
                        let context = context.clone();
                        move |event, window, cx| {
                            if let Some(handler) = &on_click {
                                handler(event, window, cx);
                            }
                            let run: fn(&AnimatedSidebarContext, &mut Window, &mut App) = $run;
                            run(&context, window, cx);
                        }
                    })
                    .children(self.children);
                button.style().refine(&self.style);
                button
            }
        }
    };
}

fn round_button(
    id: ElementId,
    offset: f32,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<gpui::Div> {
    let theme = *cx.theme();
    window.with_id(id.clone(), |window| {
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx).clone();
        let ringed = focus_visible("ringed", &focus, window, cx);
        div()
            .id(id)
            .relative()
            .flex()
            .flex_none()
            .size_10()
            .items_center()
            .justify_center()
            .rounded_full()
            .cursor(CursorStyle::PointingHand)
            .role(Role::Button)
            .track_focus(&focus.tab_stop(true))
            .when(ringed, |this| {
                let rings = [
                    ring(offset, theme.background),
                    ring(offset + 2., theme.ring),
                ];
                this.child(box_shadow(px(20.), rings))
            })
    })
}

control!(
    /// Toggles the sidebar, or the sheet of a narrow window. Usually in the page's header.
    AnimatedSidebarTrigger,
    2.,
    toggle,
    |context: &AnimatedSidebarContext| Some(if context.is_mobile() {
        context.is_open_mobile()
    } else {
        context.is_open()
    }),
    |context, window, cx| context.toggle(window, cx)
);

control!(
    /// Collapses the sidebar, or closes the sheet of a narrow window.
    AnimatedSidebarClose,
    0.,
    close,
    |_: &AnimatedSidebarContext| None,
    |context, window, cx| {
        if context.is_mobile() {
            context.set_open_mobile(false, window, cx);
        } else {
            context.set_open(false, window, cx);
        }
    }
);

/// Lets a click on the sidebar's edge toggle it. Goes last in an
/// [`AnimatedSidebar`](super::AnimatedSidebar).
#[derive(Default, IntoElement)]
pub struct AnimatedSidebarRail;

impl AnimatedSidebarRail {
    /// A strip of 8px at the edge next to the page, which shows nothing. It isn't there in a narrow
    /// window.
    pub fn new() -> Self {
        Self
    }
}

impl RenderOnce for AnimatedSidebarRail {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let context = AnimatedSidebarContext::current();
        let right = context.is_right();
        let toggle = context.clone();
        // beUI's is twice as wide and shows a line under the pointer, but the panel cuts off the
        // half with the line.
        div()
            .id("sidebar-rail")
            .absolute()
            .top_0()
            .bottom_0()
            .w_2()
            .map(|this| if right { this.left_0() } else { this.right_0() })
            .cursor(CursorStyle::PointingHand)
            .role(Role::Button)
            .aria_label(context.shared().labels.toggle.clone())
            .on_click(move |_, window, cx| toggle.toggle(window, cx))
            .when(context.is_mobile(), |this| this.hidden())
    }
}
