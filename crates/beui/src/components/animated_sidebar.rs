//! An application sidebar.

mod button;
mod context;
mod menu;
mod panel;
mod parts;

pub use button::{AnimatedSidebarMenuButton, AnimatedSidebarMenuSubButton};
pub use context::{AnimatedSidebarContext, AnimatedSidebarLabels, with_animated_sidebar};
pub use menu::{AnimatedSidebarMenu, AnimatedSidebarMenuItem, AnimatedSidebarMenuSub};
pub use panel::{AnimatedSidebar, SidebarCollapsible, SidebarSide, SidebarVariant};
pub use parts::{
    AnimatedSidebarClose, AnimatedSidebarContent, AnimatedSidebarFooter, AnimatedSidebarGroup,
    AnimatedSidebarGroupContent, AnimatedSidebarGroupLabel, AnimatedSidebarHeader,
    AnimatedSidebarInset, AnimatedSidebarRail, AnimatedSidebarTrigger,
};

use crate::{prelude::*, scope::Names};
use context::{Provide, Shared, State};
use std::rc::Rc;

type OnOpen = Box<dyn Fn(bool, &mut Window, &mut App)>;

/// Holds an [`AnimatedSidebar`] and the page next to it, and what all their parts share: whether
/// the sidebar is open, how wide it is, and ⌘B or Ctrl+B to toggle it.
///
/// In a window narrower than 768px the sidebar is a sheet over the page instead, which has its own
/// open state and starts closed.
///
/// For a whole app, give it `size_full()` and put the page into [`AnimatedSidebarInset`], with the
/// padding on that. The inset grows with a long page; with `.h_full().min_h_0()` a part of the page can
/// scroll in it instead. The
/// [guide](https://github.com/HenryXiaoYang/beui-for-gpui/blob/HEAD/docs/GUIDE.md#layout-and-sizes) has
/// an example.
///
/// It keeps both states itself. Pass [`open`](Self::open) or [`open_mobile`](Self::open_mobile) to
/// keep them yourself.
///
/// ```
/// # use beui::{animated_sidebar::*, prelude::*};
/// AnimatedSidebarProvider::new("app")
///     .child(
///         AnimatedSidebar::new().child(AnimatedSidebarContent::new().child(
///             AnimatedSidebarMenu::new("pages").child(
///                 AnimatedSidebarMenuItem::new("inbox").child(
///                     AnimatedSidebarMenuButton::new("inbox", "Inbox")
///                         .icon(lucide::INBOX)
///                         .active(true)
///                         .on_select(|_, _| println!("inbox")),
///                 ),
///             ),
///         )),
///     )
///     .child(
///         AnimatedSidebarInset::new()
///             .child(AnimatedSidebarTrigger::new("toggle").child(lucide::PANEL_LEFT)),
///     );
/// ```
#[derive(IntoElement)]
pub struct AnimatedSidebarProvider {
    id: ElementId,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OnOpen>,
    open_mobile: Option<bool>,
    default_open_mobile: bool,
    on_open_mobile_change: Option<OnOpen>,
    width: Pixels,
    icon_width: Pixels,
    mobile_width: Pixels,
    labels: AnimatedSidebarLabels,
    fills: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl AnimatedSidebarProvider {
    /// Starts expanded. `id` must be unique among its siblings, as the open state is kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: None,
            default_open: true,
            on_open_change: None,
            open_mobile: None,
            default_open_mobile: false,
            on_open_mobile_change: None,
            width: px(256.),
            icon_width: px(68.),
            mobile_width: px(288.),
            labels: AnimatedSidebarLabels::default(),
            fills: false,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Whether the sidebar is expanded, for controlled use.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether the sidebar starts expanded, which it does by default.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Called with the new state when the user expands or collapses the sidebar.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Box::new(handler));
        self
    }

    /// Whether the sheet of a narrow window is open, for controlled use.
    pub fn open_mobile(mut self, open: bool) -> Self {
        self.open_mobile = Some(open);
        self
    }

    /// Whether the sheet of a narrow window starts open.
    pub fn default_open_mobile(mut self, open: bool) -> Self {
        self.default_open_mobile = open;
        self
    }

    /// Called with the new state when the user opens or closes the sheet of a narrow window.
    pub fn on_open_mobile_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_mobile_change = Some(Box::new(handler));
        self
    }

    /// The width of the expanded sidebar, 256px by default.
    pub fn sidebar_width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = width.into();
        self
    }

    /// The width of the sidebar as a rail of icons, 68px by default.
    pub fn sidebar_icon_width(mut self, width: impl Into<Pixels>) -> Self {
        self.icon_width = width.into();
        self
    }

    /// The width of the sheet of a narrow window, 288px by default.
    pub fn sidebar_mobile_width(mut self, width: impl Into<Pixels>) -> Self {
        self.mobile_width = width.into();
        self
    }

    /// Replaces the names that the parts have for assistive technology.
    pub fn labels(mut self, labels: AnimatedSidebarLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Makes the sidebar and the page as high as this rather than as the window.
    #[cfg(feature = "chat-app")]
    pub(crate) fn fills(mut self) -> Self {
        self.fills = true;
        self
    }
}

impl ParentElement for AnimatedSidebarProvider {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for AnimatedSidebarProvider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Narrower windows show the sidebar as a sheet: Tailwind's `md`.
const DESKTOP: f32 = 768.;

impl RenderOnce for AnimatedSidebarProvider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let view = window.viewport_size();
        window.with_id(id.clone(), |window| {
            let state = window.use_keyed_state("state", cx, |window, cx| {
                State::new(self.default_open, self.default_open_mobile, window, cx)
            });
            let now = state.read(cx);
            let context = AnimatedSidebarContext::new(Rc::new(Shared {
                mobile: view.width < px(DESKTOP),
                open: self.open.unwrap_or(now.open),
                open_mobile: self.open_mobile.unwrap_or(now.open_mobile),
                controlled: self.open.is_some(),
                controlled_mobile: self.open_mobile.is_some(),
                on_open_change: self.on_open_change,
                on_open_mobile_change: self.on_open_mobile_change,
                width: self.width,
                icon_width: self.icon_width,
                mobile_width: self.mobile_width,
                labels: self.labels,
                fills: self.fills,
                names: Names::default(),
                variant: now.variant.into(),
                state: state.downgrade(),
            }));
            state.update(cx, |state, _| state.latest = Some(context.clone()));
            let mut root = div()
                .id(id)
                .flex()
                .w_full()
                .min_w_0()
                .min_h(view.height)
                .children(self.children);
            root.style().refine(&self.style);
            Provide::root(context, root)
        })
    }
}

#[cfg(test)]
mod tests;
