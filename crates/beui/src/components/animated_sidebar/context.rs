//! What the parts of a sidebar know about each other.

use super::{OnOpen, SidebarVariant};
use crate::{prelude::*, scope::Names};
use gpui::{
    Bounds, Context, Element, EntityId, GlobalElementId, InspectorElementId, LayoutId, Point,
    ScrollHandle, Subscription, WeakEntity,
};
use std::{
    cell::{Cell, RefCell},
    panic::Location,
    rc::Rc,
};

/// The names that the parts of a sidebar have for assistive technology.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnimatedSidebarLabels {
    /// Name of the sidebar for screen readers, "Sidebar" by default.
    pub label: SharedString,
    /// Name of the trigger and the rail for screen readers, "Toggle sidebar" by default.
    pub toggle: SharedString,
    /// Name of the close button and of the scrim behind the sheet, "Close sidebar" by default.
    pub close: SharedString,
}

impl Default for AnimatedSidebarLabels {
    fn default() -> Self {
        Self {
            label: "Sidebar".into(),
            toggle: "Toggle sidebar".into(),
            close: "Close sidebar".into(),
        }
    }
}

/// The sidebar around an element, as [`with_animated_sidebar`] gives it. Keep a clone to open or
/// close the sidebar from an event.
#[derive(Clone)]
pub struct AnimatedSidebarContext {
    shared: Rc<Shared>,
    collapsed: bool,
    right: bool,
    /// The corner of what the items scroll with. They animate when they move relative to it.
    pub(super) anchor: Rc<Cell<Point<Pixels>>>,
    /// Of the content this is in.
    #[cfg_attr(not(feature = "ai-sidebar"), allow(dead_code))]
    scroll: Option<ScrollHandle>,
}

pub(super) struct Shared {
    pub mobile: bool,
    pub open: bool,
    pub open_mobile: bool,
    pub controlled: bool,
    pub controlled_mobile: bool,
    pub on_open_change: Option<OnOpen>,
    pub on_open_mobile_change: Option<OnOpen>,
    pub width: Pixels,
    pub icon_width: Pixels,
    pub mobile_width: Pixels,
    pub labels: AnimatedSidebarLabels,
    /// Whether the parts are as high as the provider rather than as the window.
    pub fills: bool,
    /// Tells group labels that say the same apart.
    pub names: Names,
    /// Of the sidebar, which the page's shape depends on.
    pub variant: Cell<SidebarVariant>,
    pub state: WeakEntity<State>,
}

pub(super) struct State {
    pub open: bool,
    pub open_mobile: bool,
    /// For the shortcut.
    pub latest: Option<AnimatedSidebarContext>,
    /// For a page that comes before its sidebar.
    pub variant: SidebarVariant,
    pub pill: Option<Pill>,
    /// Whether a button has drawn the pill in this frame.
    claimed: bool,
    _shortcut: Subscription,
}

/// The highlight of the active button.
pub(super) struct Pill {
    owner: EntityId,
    collapsed: bool,
    pub trips: usize,
    /// It is on its way because the sidebar folds. Its width is the button's all along then.
    pub folds: bool,
    /// `x, y, width, height` from the anchor.
    pub from: [f32; 4],
    pub at: [f32; 4],
}

impl State {
    pub fn new(open: bool, open_mobile: bool, window: &Window, cx: &mut Context<Self>) -> Self {
        let (this, handle) = (cx.weak_entity(), window.window_handle());
        let shortcut = cx.intercept_keystrokes(move |event, window, cx| {
            let keys = event.keystroke.modifiers;
            if window.window_handle() != handle
                || !(keys.platform || keys.control)
                || !event.keystroke.key.eq_ignore_ascii_case("b")
            {
                return;
            }
            let latest = this.read_with(cx, |this, _| this.latest.clone());
            if let Ok(Some(context)) = latest {
                cx.stop_propagation();
                context.toggle(window, cx);
            }
        });
        Self {
            open,
            open_mobile,
            latest: None,
            variant: SidebarVariant::default(),
            pill: None,
            claimed: false,
            _shortcut: shortcut,
        }
    }

    /// Moves the pill to the button `owner`, which is at `target`. Only the first button that asks
    /// in a frame gets it. It also catches up with its own button when the sidebar folds, as the
    /// submenus above close at once then.
    pub fn claim(
        &mut self,
        owner: EntityId,
        collapsed: bool,
        target: [f32; 4],
    ) -> Option<&mut Pill> {
        if std::mem::replace(&mut self.claimed, true) {
            return None;
        }
        let pill = self.pill.get_or_insert(Pill {
            owner,
            collapsed,
            trips: 0,
            folds: false,
            from: target,
            at: target,
        });
        if (pill.owner, pill.collapsed) != (owner, collapsed) {
            pill.folds = pill.owner == owner;
            (pill.owner, pill.collapsed) = (owner, collapsed);
            pill.trips += 1;
            pill.from = pill.at;
        }
        Some(pill)
    }

    fn end_frame(&mut self) {
        if !std::mem::take(&mut self.claimed) {
            self.pill = None;
        }
    }
}

impl AnimatedSidebarContext {
    pub(super) fn new(shared: Rc<Shared>) -> Self {
        Self {
            shared,
            collapsed: false,
            right: false,
            anchor: Rc::default(),
            scroll: None,
        }
    }

    pub(super) fn shared(&self) -> &Shared {
        &self.shared
    }

    /// The same for what is inside the panel.
    pub(super) fn inside(&self, collapsed: bool, right: bool) -> Self {
        Self {
            collapsed,
            right,
            ..self.anchored()
        }
    }

    /// The same with its own anchor.
    pub(super) fn anchored(&self) -> Self {
        Self {
            anchor: Rc::default(),
            ..self.clone()
        }
    }

    /// The same for what scrolls with `scroll`.
    pub(super) fn scrolled(&self, scroll: &ScrollHandle) -> Self {
        Self {
            scroll: Some(scroll.clone()),
            ..self.anchored()
        }
    }

    /// What this scrolls with, inside the content of a sidebar.
    #[cfg(feature = "ai-sidebar")]
    pub(crate) fn scroll(&self) -> Option<ScrollHandle> {
        self.scroll.clone()
    }

    /// Whether this is inside a sidebar on the right.
    pub(super) fn is_right(&self) -> bool {
        self.right
    }

    /// The sidebar around what is being built, if there is one.
    pub(crate) fn find() -> Option<Self> {
        STACK.with_borrow(|stack| stack.last().cloned())
    }

    pub(super) fn current() -> Self {
        Self::find().expect("the parts of an animated sidebar go inside an AnimatedSidebarProvider")
    }

    /// Whether the sidebar is a sheet, because the window is narrow.
    pub fn is_mobile(&self) -> bool {
        self.shared.mobile
    }

    /// Whether the sidebar is expanded, whatever the sheet of a narrow window is.
    pub fn is_open(&self) -> bool {
        self.shared.open
    }

    /// Whether the sheet of a narrow window is open.
    pub fn is_open_mobile(&self) -> bool {
        self.shared.open_mobile
    }

    /// Whether this is inside a sidebar that shows only icons or nothing.
    pub fn is_collapsed(&self) -> bool {
        self.collapsed
    }

    /// Expands or collapses the sidebar.
    pub fn set_open(&self, open: bool, window: &mut Window, cx: &mut App) {
        if !self.shared.controlled {
            self.update(cx, |state| state.open = open);
        }
        if let Some(handler) = &self.shared.on_open_change {
            handler(open, window, cx);
        }
    }

    /// Opens or closes the sheet of a narrow window.
    pub fn set_open_mobile(&self, open: bool, window: &mut Window, cx: &mut App) {
        if !self.shared.controlled_mobile {
            self.update(cx, |state| state.open_mobile = open);
        }
        if let Some(handler) = &self.shared.on_open_mobile_change {
            handler(open, window, cx);
        }
    }

    /// Toggles whichever of the two the window shows.
    pub fn toggle(&self, window: &mut Window, cx: &mut App) {
        if self.shared.mobile {
            self.set_open_mobile(!self.shared.open_mobile, window, cx);
        } else {
            self.set_open(!self.shared.open, window, cx);
        }
    }

    fn update(&self, cx: &mut App, change: impl FnOnce(&mut State)) {
        // The sidebar may be gone by now.
        let _ = self.shared.state.update(cx, |state, cx| {
            change(state);
            cx.notify();
        });
    }
}

/// An element that depends on the sidebar around it, such as something to leave out while only
/// icons are shown.
///
/// ```
/// # use beui::{animated_sidebar::with_animated_sidebar, prelude::*};
/// with_animated_sidebar(|sidebar, _, _| {
///     div().when(!sidebar.is_collapsed(), |this| this.child(text("Acme Inc")))
/// });
/// ```
pub fn with_animated_sidebar<E: IntoElement>(
    build: impl FnOnce(&AnimatedSidebarContext, &mut Window, &mut App) -> E + 'static,
) -> impl IntoElement {
    WithSidebar(Box::new(move |context, window, cx| {
        build(context, window, cx).into_any_element()
    }))
}

type Build = Box<dyn FnOnce(&AnimatedSidebarContext, &mut Window, &mut App) -> AnyElement>;

#[derive(IntoElement)]
struct WithSidebar(Build);

impl RenderOnce for WithSidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        (self.0)(&AnimatedSidebarContext::current(), window, cx)
    }
}

thread_local! {
    /// The sidebars around the element that is being built, innermost last.
    static STACK: RefCell<Vec<AnimatedSidebarContext>> = const { RefCell::new(Vec::new()) };
}

/// Lets everything in `child` find `context`, like a React context provider.
pub(super) struct Provide {
    context: AnimatedSidebarContext,
    child: AnyElement,
    root: bool,
}

impl Provide {
    pub fn new(context: AnimatedSidebarContext, child: impl IntoElement) -> Self {
        Self {
            context,
            child: child.into_any_element(),
            root: false,
        }
    }

    pub fn root(context: AnimatedSidebarContext, child: impl IntoElement) -> Self {
        Self {
            root: true,
            ..Self::new(context, child)
        }
    }

    fn within<R>(&mut self, run: impl FnOnce(&mut AnyElement) -> R) -> R {
        /// Also leaves the context when something in it panics, which tests may catch.
        struct Leave;
        impl Drop for Leave {
            fn drop(&mut self) {
                STACK.with_borrow_mut(|stack| stack.pop());
            }
        }
        STACK.with_borrow_mut(|stack| stack.push(self.context.clone()));
        let _leave = Leave;
        run(&mut self.child)
    }
}

impl Element for Provide {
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
        (self.within(|child| child.request_layout(window, cx)), ())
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
        self.context.anchor.set(bounds.origin);
        self.within(|child| child.prepaint(window, cx));
        if self.root {
            let _ = self
                .context
                .shared
                .state
                .update(cx, |state, _| state.end_frame());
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
        self.within(|child| child.paint(window, cx));
    }
}
