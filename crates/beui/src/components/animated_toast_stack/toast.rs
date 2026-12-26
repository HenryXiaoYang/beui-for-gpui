//! Toasts and the lists that hold them.

use crate::{overlay::Side, prelude::*};
use gpui::{Context, Entity, Global, WeakEntity, WindowId};
use std::{cell::Cell, future::Future, rc::Rc, time::Duration};

/// Sets the icon and its color.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToastStatus {
    /// No icon.
    #[default]
    Neutral,
    /// An i in the primary color.
    Info,
    /// Spins, and never times out.
    Loading,
    /// A check mark in the success color.
    Success,
    /// A triangle in the warning color.
    Warning,
    /// An exclamation mark in the destructive color.
    Error,
}

/// The edge or corner of the window a stack of toasts is anchored to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub enum ToastPosition {
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    #[default]
    BottomCenter,
    BottomRight,
}

impl ToastPosition {
    pub(super) fn is_bottom(self) -> bool {
        matches!(
            self,
            Self::BottomLeft | Self::BottomCenter | Self::BottomRight
        )
    }

    /// Where a toast goes in the width of the stack: 0 is left and 1 is right.
    pub(super) fn along(self) -> f32 {
        match self {
            Self::TopLeft | Self::BottomLeft => 0.,
            Self::TopCenter | Self::BottomCenter => 0.5,
            Self::TopRight | Self::BottomRight => 1.,
        }
    }

    pub(super) fn swipes(self) -> Vec<Side> {
        let edge = if self.is_bottom() {
            Side::Bottom
        } else {
            Side::Top
        };
        vec![Side::Left, Side::Right, edge]
    }
}

/// Names a toast, to update or dismiss it later. [`Toast::show`] makes one, or choose your own:
/// `ToastId::from("autosave")`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ToastId(pub(super) SharedString);

impl<T: Into<SharedString>> From<T> for ToastId {
    fn from(id: T) -> Self {
        Self(id.into())
    }
}

impl From<&ToastId> for ToastId {
    fn from(id: &ToastId) -> Self {
        id.clone()
    }
}

pub(super) type Render = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// What goes in a toast: a string, an [`Icon`] at 16px, or an element of your own, which is made again
/// each time the toast is drawn.
#[derive(Clone)]
pub enum ToastContent {
    /// A string. In a title it is cut to one line, and in a description to two.
    Text(SharedString),
    /// Drawn by this function each time. Make one with [`ToastContent::element`].
    Element(Render),
}

impl ToastContent {
    /// An element of your own, made again each time the toast is drawn. Screen readers don't
    /// announce what is in it.
    pub fn element<E: IntoElement>(render: impl Fn(&mut Window, &mut App) -> E + 'static) -> Self {
        Self::Element(Rc::new(move |window, cx| {
            render(window, cx).into_any_element()
        }))
    }

    /// What stands for it in an id and for assistive technology.
    pub(super) fn as_text(&self) -> SharedString {
        match self {
            Self::Text(text) => text.clone(),
            Self::Element(_) => SharedString::default(),
        }
    }
}

impl From<&'static str> for ToastContent {
    fn from(text: &'static str) -> Self {
        Self::Text(text.into())
    }
}

impl From<String> for ToastContent {
    fn from(text: String) -> Self {
        Self::Text(text.into())
    }
}

impl From<SharedString> for ToastContent {
    fn from(text: SharedString) -> Self {
        Self::Text(text)
    }
}

impl From<Icon> for ToastContent {
    fn from(icon: Icon) -> Self {
        Self::element(move |_, _| icon.size_4())
    }
}

/// A press of a toast's action or cancel button.
pub struct ToastPress {
    /// The toast it is on.
    pub toast: Toast,
    pub(super) keep_open: Cell<bool>,
}

impl ToastPress {
    /// Leaves the toast there after its action, which otherwise closes it. Cancel always closes.
    pub fn keep_open(&self) {
        self.keep_open.set(true);
    }
}

type OnPress = Rc<dyn Fn(&ToastPress, &mut Window, &mut App)>;
type OnClose = Rc<dyn Fn(&Toast, &mut Window, &mut App)>;

#[derive(Clone)]
pub(super) enum ToastButton {
    Press(ToastContent, OnPress),
    Element(ToastContent),
}

/// A message to show for a moment.
///
/// [`show`](Self::show) needs only `cx`, so any handler or task can call it. A [`Toaster`] in the
/// window draws it.
///
/// ```no_run
/// # use beui::animated_toast_stack::Toast;
/// # fn demo(cx: &mut gpui::App) {
/// Toast::success("Changes saved").show(cx);
///
/// let id = Toast::loading("Uploading").show(cx);
/// Toast::success("Uploaded").id(&id).show(cx); // the same toast, changed in place
/// Toast::dismiss(&id, cx);
/// # }
/// ```
///
/// [`Toaster`]: super::Toaster
#[derive(Clone, Default)]
pub struct Toast {
    pub(super) id: Option<ToastId>,
    pub(super) title: Option<ToastContent>,
    pub(super) status: Option<ToastStatus>,
    // Outside is whether an update changes it, inside is what to.
    pub(super) description: Option<Option<ToastContent>>,
    pub(super) action: Option<Option<ToastButton>>,
    pub(super) cancel: Option<Option<ToastButton>>,
    pub(super) icon: Option<ToastContent>,
    pub(super) custom: Option<ToastContent>,
    pub(super) duration: Option<Duration>,
    pub(super) dismissible: Option<bool>,
    pub(super) close_button: Option<bool>,
    pub(super) rich_colors: Option<bool>,
    pub(super) position: Option<ToastPosition>,
    pub(super) toaster: Option<SharedString>,
    pub(super) on_dismiss: Option<OnClose>,
    pub(super) on_auto_close: Option<OnClose>,
    pub(super) style: StyleRefinement,
    /// When its countdown started, on the app's clock.
    pub(super) created: f64,
    /// The window whose toaster shows it.
    pub(super) window: Option<WindowId>,
}

impl Toast {
    /// A toast without an icon.
    pub fn new(title: impl Into<ToastContent>) -> Self {
        Self::with_status(ToastStatus::Neutral, title)
    }

    /// A toast with a check mark in the success color.
    pub fn success(title: impl Into<ToastContent>) -> Self {
        Self::with_status(ToastStatus::Success, title)
    }

    /// A toast with an i in the primary color.
    pub fn info(title: impl Into<ToastContent>) -> Self {
        Self::with_status(ToastStatus::Info, title)
    }

    /// A toast with a triangle in the warning color.
    pub fn warning(title: impl Into<ToastContent>) -> Self {
        Self::with_status(ToastStatus::Warning, title)
    }

    /// A toast with an exclamation mark in the destructive color. It closes in time like any other:
    /// set a [`duration`](Self::duration) for one that stays.
    pub fn error(title: impl Into<ToastContent>) -> Self {
        Self::with_status(ToastStatus::Error, title)
    }

    /// Spins and never times out. Update it by id when the work is done, or let
    /// [`track`](Self::track) do that.
    pub fn loading(title: impl Into<ToastContent>) -> Self {
        Self::with_status(ToastStatus::Loading, title)
    }

    fn with_status(status: ToastStatus, title: impl Into<ToastContent>) -> Self {
        Self {
            status: Some(status),
            title: Some(title.into()),
            ..Self::default()
        }
    }

    /// Your own element in place of the pill. Give it a [`title`](Self::title) too, which is what
    /// assistive technology reads.
    pub fn custom<E: IntoElement>(render: impl Fn(&mut Window, &mut App) -> E + 'static) -> Self {
        Self {
            custom: Some(ToastContent::element(render)),
            ..Self::new("")
        }
    }

    /// Changes to a toast that is there already. Showing this does nothing if it has gone.
    ///
    /// ```no_run
    /// # use beui::animated_toast_stack::Toast;
    /// # fn demo(cx: &mut gpui::App) {
    /// Toast::change("upload").description("60%").show(cx);
    /// # }
    /// ```
    pub fn change(id: impl Into<ToastId>) -> Self {
        Self::default().id(id)
    }

    /// Updates the toast with this id in place, if there is one. What isn't set stays as it was,
    /// and so does the countdown unless a [`duration`](Self::duration) is.
    pub fn id(mut self, id: impl Into<ToastId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Its icon and color, [`ToastStatus::Neutral`] by default. One that is loading never times
    /// out.
    pub fn status(mut self, status: ToastStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// The first line, cut to the width there is. A string is also what screen readers announce.
    pub fn title(mut self, title: impl Into<ToastContent>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Muted second line, of up to two lines. Turns the pill into a small card.
    pub fn description(mut self, description: impl Into<ToastContent>) -> Self {
        self.description = Some(Some(description.into()));
        self
    }

    /// Takes the description away in an update.
    pub fn no_description(mut self) -> Self {
        self.description = Some(None);
        self
    }

    /// Goes before the title, in place of the status icon. It is ignored if the stack or
    /// [`Toaster`](super::Toaster) has an `icon` of its own for the status.
    pub fn icon(mut self, icon: impl Into<ToastContent>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// A pill button at the end, such as Undo. Pressing it closes the toast, unless the handler
    /// calls [`ToastPress::keep_open`].
    pub fn action(
        mut self,
        label: impl Into<ToastContent>,
        on_press: impl Fn(&ToastPress, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some(Some(ToastButton::Press(label.into(), Rc::new(on_press))));
        self
    }

    /// An element of your own in place of the action button.
    pub fn action_element(mut self, element: impl Into<ToastContent>) -> Self {
        self.action = Some(Some(ToastButton::Element(element.into())));
        self
    }

    /// Takes the action button away in an update.
    pub fn no_action(mut self) -> Self {
        self.action = Some(None);
        self
    }

    /// A quiet button before the action, such as Cancel. Pressing it closes the toast.
    pub fn cancel(
        mut self,
        label: impl Into<ToastContent>,
        on_press: impl Fn(&ToastPress, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.cancel = Some(Some(ToastButton::Press(label.into(), Rc::new(on_press))));
        self
    }

    /// An element of your own in place of the cancel button.
    pub fn cancel_element(mut self, element: impl Into<ToastContent>) -> Self {
        self.cancel = Some(Some(ToastButton::Element(element.into())));
        self
    }

    /// Takes the cancel button away in an update.
    pub fn no_cancel(mut self) -> Self {
        self.cancel = Some(None);
        self
    }

    /// Time before it closes, by default the stack's. Zero and [`Duration::MAX`] keep it open.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = Some(duration);
        self
    }

    /// Whether it can be swiped away and closed by hand, which it can by default.
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = Some(dismissible);
        self
    }

    /// Whether it has a close button, in place of the stack's own setting.
    pub fn close_button(mut self, close_button: bool) -> Self {
        self.close_button = Some(close_button);
        self
    }

    /// Whether it is tinted in its status color, in place of the stack's own setting.
    pub fn rich_colors(mut self, rich_colors: bool) -> Self {
        self.rich_colors = Some(rich_colors);
        self
    }

    /// Where a [`Toaster`](super::Toaster) shows it, in place of its own position.
    pub fn position(mut self, position: ToastPosition) -> Self {
        self.position = Some(position);
        self
    }

    /// Which toaster shows it, by [`Toaster::name`](super::Toaster::name).
    pub fn toaster(mut self, name: impl Into<SharedString>) -> Self {
        self.toaster = Some(name.into());
        self
    }

    /// Called when someone closes it, with its buttons or a swipe.
    pub fn on_dismiss(mut self, handler: impl Fn(&Toast, &mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }

    /// Called when it closes because its time ran out.
    pub fn on_auto_close(
        mut self,
        handler: impl Fn(&Toast, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_auto_close = Some(Rc::new(handler));
        self
    }

    /// Shows it, or updates the toast with the same id.
    ///
    /// Of several windows with a [`Toaster`](super::Toaster), the one in front shows it. Before
    /// there is any, it waits for the first.
    pub fn show(self, cx: &mut App) -> ToastId {
        let id = store(cx).update(cx, |list, cx| {
            cx.notify();
            list.show(self, cx)
        });
        send_home(cx);
        id
    }

    /// Shows it while `work` runs, and then what `settle` makes of the result, in the same place.
    /// `None` closes it instead.
    ///
    /// ```no_run
    /// # use beui::animated_toast_stack::Toast;
    /// # fn demo(publish: gpui::Task<Result<String, String>>, cx: &mut gpui::App) {
    /// Toast::loading("Publishing").track(publish, cx, |result, _| match result {
    ///     Ok(site) => Toast::success(format!("Published to {site}")),
    ///     Err(error) => Toast::error("Couldn't publish").description(error),
    /// });
    /// # }
    /// ```
    ///
    /// The settled toast is an update, so it keeps what it doesn't set, such as an action.
    pub fn track<T: 'static, S: Into<Option<Toast>>>(
        self,
        work: impl Future<Output = T> + 'static,
        cx: &mut App,
        settle: impl FnOnce(T, &mut App) -> S + 'static,
    ) -> ToastId {
        let list = store(cx);
        let id = ToastList::track(&list, self, work, cx, settle);
        send_home(cx);
        id
    }

    /// Closes the toast with this id, if it is there.
    pub fn dismiss(id: impl Into<ToastId>, cx: &mut App) {
        let id = id.into();
        store(cx).update(cx, |list, cx| {
            cx.notify();
            list.dismiss(&id);
        });
    }

    /// Closes every toast from [`show`](Self::show), in all windows, without calling their
    /// `on_dismiss`.
    pub fn dismiss_all(cx: &mut App) {
        store(cx).update(cx, |list, cx| {
            cx.notify();
            list.clear();
        });
    }

    /// The toasts there are now, oldest first.
    pub fn all(cx: &mut App) -> Vec<Toast> {
        store(cx).read(cx).toasts.clone()
    }

    /// Its id, which every toast in a list has.
    pub fn get_id(&self) -> Option<&ToastId> {
        self.id.as_ref()
    }

    /// Its status, [`ToastStatus::Neutral`] if none was set.
    pub fn get_status(&self) -> ToastStatus {
        self.status.unwrap_or_default()
    }

    pub(super) fn key(&self) -> ToastId {
        self.id.clone().unwrap_or_else(|| ToastId::from(""))
    }

    /// What assistive technology calls it.
    pub(super) fn name(&self) -> SharedString {
        self.title
            .as_ref()
            .map(ToastContent::as_text)
            .unwrap_or_default()
    }

    /// Everything assistive technology reads of it.
    pub(super) fn spoken(&self) -> SharedString {
        match self.description_content() {
            Some(description) => format!("{}. {}", self.name(), description.as_text()).into(),
            None => self.name(),
        }
    }

    pub(super) fn is_dismissible(&self) -> bool {
        self.dismissible.unwrap_or(true)
    }

    pub(super) fn description_content(&self) -> Option<&ToastContent> {
        self.description.as_ref()?.as_ref()
    }

    /// This one with what `change` sets.
    fn merge(&mut self, change: Toast) {
        fn set<T>(old: &mut Option<T>, new: Option<T>) {
            if new.is_some() {
                *old = new;
            }
        }
        set(&mut self.title, change.title);
        set(&mut self.status, change.status);
        set(&mut self.description, change.description);
        set(&mut self.action, change.action);
        set(&mut self.cancel, change.cancel);
        set(&mut self.icon, change.icon);
        set(&mut self.custom, change.custom);
        if change.duration.is_some() {
            self.duration = change.duration;
            self.created = change.created;
        }
        set(&mut self.dismissible, change.dismissible);
        set(&mut self.close_button, change.close_button);
        set(&mut self.rich_colors, change.rich_colors);
        set(&mut self.position, change.position);
        set(&mut self.toaster, change.toaster);
        set(&mut self.on_dismiss, change.on_dismiss);
        set(&mut self.on_auto_close, change.on_auto_close);
        gpui::Refineable::refine(&mut self.style, &change.style);
    }
}

/// Styles the toast's surface.
impl Styled for Toast {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Toasts for one [`AnimatedToastStack`](super::AnimatedToastStack) that you place yourself. Keep
/// it in your view or an entity.
#[derive(Clone, Default)]
pub struct ToastList {
    toasts: Vec<Toast>,
    default_duration: Option<Duration>,
    limit: Option<usize>,
    made: usize,
}

impl ToastList {
    /// An empty list without a limit.
    pub fn new() -> Self {
        Self::default()
    }

    /// For toasts without a duration of their own. By default the stack's applies.
    pub fn default_duration(mut self, duration: Duration) -> Self {
        self.default_duration = Some(duration);
        self
    }

    /// The most toasts kept. Older ones drop off when a new one arrives.
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// The toasts there are now, oldest first.
    pub fn toasts(&self) -> &[Toast] {
        &self.toasts
    }

    /// Adds a toast, or updates the one with the same id.
    pub fn show(&mut self, mut toast: Toast, cx: &App) -> ToastId {
        toast.created = motion::now(cx);
        let id = toast.id.clone().unwrap_or_else(|| {
            self.made += 1;
            ToastId(format!("toast-{}", self.made).into())
        });
        toast.id = Some(id.clone());
        if let Some(existing) = self.toasts.iter_mut().find(|t| t.id == toast.id) {
            existing.merge(toast);
        } else if toast.title.is_some() {
            toast.duration = toast.duration.or(self.default_duration);
            self.toasts.push(toast);
            if let Some(limit) = self.limit {
                let extra = self.toasts.len().saturating_sub(limit.max(1));
                self.toasts.drain(..extra);
            }
        }
        id
    }

    /// Removes the toast with this id, if it is there. The toast's own `on_dismiss` isn't called.
    pub fn dismiss(&mut self, id: &ToastId) {
        self.toasts.retain(|toast| toast.id.as_ref() != Some(id));
    }

    /// Removes all toasts. Their own `on_dismiss` isn't called.
    pub fn clear(&mut self) {
        self.toasts.clear();
    }

    /// [`Toast::track`] for a list of your own.
    pub fn track<T: 'static, S: Into<Option<Toast>>>(
        list: &Entity<Self>,
        toast: Toast,
        work: impl Future<Output = T> + 'static,
        cx: &mut App,
        settle: impl FnOnce(T, &mut App) -> S + 'static,
    ) -> ToastId {
        let id = list.update(cx, |list, cx| {
            cx.notify();
            list.show(toast, cx)
        });
        let (list, tracked) = (list.downgrade(), id.clone());
        cx.spawn(async move |cx| {
            let result = work.await;
            cx.update(|cx| {
                let settled = settle(result, cx).into();
                list.update(cx, |list, cx| {
                    cx.notify();
                    match settled {
                        Some(toast) => {
                            list.show(toast.id(tracked), cx);
                        }
                        None => list.dismiss(&tracked),
                    }
                })
                .ok();
            });
        })
        .detach();
        id
    }
}

struct Store {
    list: Entity<ToastList>,
    seats: Vec<WeakEntity<Seat>>,
}

impl Global for Store {}

/// What a [`Toaster`](super::Toaster) remembers.
pub(super) struct Seat {
    window: WindowId,
    name: Option<SharedString>,
    /// Every edge that has shown a toast. It keeps its stack, so that the last one there can still
    /// leave.
    pub edges: Vec<ToastPosition>,
}

impl Seat {
    pub fn new(name: Option<SharedString>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        store(cx);
        let this = cx.weak_entity();
        cx.global_mut::<Store>().seats.push(this);
        // Another window takes over what a closing one leaves.
        cx.on_release(|_, cx| cx.defer(send_home)).detach();
        Self {
            window: window.window_handle().window_id(),
            name,
            edges: Vec::new(),
        }
    }
}

/// Gives every toast that has no toaster one, in the window in front if there are several.
pub(super) fn send_home(cx: &mut App) {
    store(cx);
    cx.update_global::<Store, _>(|store, cx| {
        store.seats.retain(|seat| seat.upgrade().is_some());
        let seats: Vec<_> = store.seats.iter().filter_map(WeakEntity::upgrade).collect();
        let seats: Vec<_> = seats
            .iter()
            .map(|seat| (seat.read(cx).window, seat.read(cx).name.clone()))
            .collect();
        let at_home = |toast: &Toast| {
            let home = |(window, name): &(WindowId, _)| {
                toast.window == Some(*window) && toast.toaster == *name
            };
            seats.iter().any(home)
        };
        if store.list.read(cx).toasts.iter().all(at_home) {
            return;
        }
        let mut windows: Vec<_> = cx.active_window().into_iter().collect();
        windows.extend(cx.window_stack().into_iter().flatten());
        let windows: Vec<_> = windows.iter().map(|window| window.window_id()).collect();
        store.list.update(cx, |list, cx| {
            for toast in list.toasts.iter_mut().filter(|toast| !at_home(toast)) {
                let named = seats.iter().filter(|(_, name)| toast.toaster == *name);
                let place = |window| windows.iter().position(|front| *front == window);
                let front = named.min_by_key(|(window, _)| place(*window).unwrap_or(usize::MAX));
                let front = front.map(|(window, _)| *window);
                if toast.window != front {
                    toast.window = front;
                    cx.notify();
                }
            }
        });
    });
}

/// The list behind [`Toast::show`].
pub(super) fn store(cx: &mut App) -> Entity<ToastList> {
    if let Some(store) = cx.try_global::<Store>() {
        return store.list.clone();
    }
    let list = cx.new(|_| ToastList::new());
    cx.set_global(Store {
        list: list.clone(),
        seats: Vec::new(),
    });
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestAppContext;

    fn titles(list: &ToastList) -> Vec<SharedString> {
        list.toasts
            .iter()
            .map(|toast| toast.title.as_ref().unwrap().as_text())
            .collect()
    }

    #[gpui::test]
    fn an_update_keeps_what_it_does_not_set(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let mut list = ToastList::new();
            let id = list.show(
                Toast::loading("Uploading")
                    .description("a.png")
                    .action("Stop", |_, _, _| {}),
                cx,
            );
            list.show(Toast::success("Uploaded").id(&id).no_action(), cx);
            assert_eq!(titles(&list), ["Uploaded"]);
            let toast = &list.toasts[0];
            assert_eq!(toast.get_status(), ToastStatus::Success);
            assert!(toast.description_content().is_some());
            assert!(toast.action.as_ref().is_some_and(Option::is_none));
        });
    }

    #[gpui::test]
    fn a_change_to_a_toast_that_has_gone_does_nothing(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let mut list = ToastList::new();
            list.show(Toast::change("gone").description("60%"), cx);
            assert!(list.toasts.is_empty());
        });
    }

    #[gpui::test]
    fn the_limit_drops_the_oldest(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let mut list = ToastList::new().limit(2);
            for title in ["a", "b", "c"] {
                list.show(Toast::new(title), cx);
            }
            assert_eq!(titles(&list), ["b", "c"]);
        });
    }

    #[gpui::test]
    async fn a_tracked_toast_settles(cx: &mut TestAppContext) {
        let timer = cx.executor().timer(Duration::from_secs(1));
        let id = cx.update(|cx| {
            Toast::loading("Publishing").track(timer, cx, |(), _| Toast::success("Published"))
        });
        let status =
            |cx: &mut TestAppContext| cx.update(|cx| Toast::all(cx).first().map(Toast::get_status));
        assert_eq!(status(cx), Some(ToastStatus::Loading));
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
        assert_eq!(status(cx), Some(ToastStatus::Success));
        cx.update(|cx| Toast::dismiss(&id, cx));
        assert_eq!(status(cx), None);
    }

    #[gpui::test]
    async fn work_that_settles_on_nothing_closes_its_toast(cx: &mut TestAppContext) {
        cx.update(|cx| Toast::loading("Checking").track(async {}, cx, |(), _| None));
        cx.run_until_parked();
        cx.update(|cx| assert!(Toast::all(cx).is_empty()));
    }
}
