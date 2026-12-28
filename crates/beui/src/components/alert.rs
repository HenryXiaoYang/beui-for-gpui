//! Animated Alert.

mod surface;

use crate::{
    Transform, interaction::focus_visible, modal::inert, motion::presence_list, palette,
    prelude::*, scope::scoped,
};
use gpui::{Entity, FocusHandle, Role, accesskit::Live};
use std::rc::Rc;
use surface::surface;

/// The tone of an alert's color and icon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlertVariant {
    /// The colors of the page, with an info icon.
    #[default]
    Default,
    /// Tinted in the primary color, with an info icon.
    Info,
    /// Green, with a check mark.
    Success,
    /// Amber, with a triangle. It interrupts screen readers.
    Warning,
    /// Tinted in the destructive color, with an exclamation mark. It interrupts screen readers.
    Destructive,
}

impl AlertVariant {
    fn icon(self) -> Icon {
        match self {
            Self::Default | Self::Info => lucide::INFO,
            Self::Success => lucide::CIRCLE_CHECK,
            Self::Warning => lucide::TRIANGLE_ALERT,
            Self::Destructive => lucide::CIRCLE_ALERT,
        }
    }

    /// Whether it interrupts a screen reader, rather than waiting for a pause.
    fn urgent(self) -> bool {
        matches!(self, Self::Warning | Self::Destructive)
    }

    fn colors(self, theme: &crate::Theme) -> (Hsla, Hsla) {
        let by_theme = |light: gpui::Rgba, dark: gpui::Rgba| -> Hsla {
            if theme.dark { dark } else { light }.into()
        };
        match self {
            Self::Default => (theme.background, theme.foreground),
            Self::Info => (alpha(theme.primary, 0.05), theme.primary),
            Self::Success => (
                alpha(palette::EMERALD_500, 0.05),
                by_theme(palette::EMERALD_700, palette::EMERALD_400),
            ),
            Self::Warning => (
                alpha(palette::AMBER_500, 0.05),
                by_theme(palette::AMBER_800, palette::AMBER_300),
            ),
            Self::Destructive => (alpha(theme.destructive, 0.05), theme.destructive),
        }
    }
}

type OnOpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type Render = Box<dyn FnOnce(&AlertState, &mut Window, &mut App) -> AnyElement>;

/// A message in the page that fades in and out, and glides to its new height and color when it
/// changes.
///
/// ```
/// # use beui::{alert::{Alert, AlertVariant}, prelude::*};
/// Alert::new("saved")
///     .variant(AlertVariant::Success)
///     .show_icon(true)
///     .title("All set")
///     .description("Your changes have been saved.")
///     .action_with(|alert, _, _| {
///         let alert = alert.clone();
///         let undo = div().id("undo").child(text("Undo"));
///         undo.on_click(move |_, window, cx| alert.dismiss(window, cx))
///     })
///     .close_button(true);
/// ```
#[derive(IntoElement)]
pub struct Alert {
    id: ElementId,
    variant: AlertVariant,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OnOpenChange>,
    return_focus: Option<FocusHandle>,
    urgent: Option<bool>,
    icon: Option<Option<Icon>>,
    title: Option<SharedString>,
    description: Option<SharedString>,
    children: Vec<AnyElement>,
    actions: Vec<Render>,
    close_button: bool,
    close_label: SharedString,
    style: StyleRefinement,
}

impl Alert {
    /// Shows an empty box until it has a [`title`](Self::title) or other content. `id` must be
    /// unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: AlertVariant::default(),
            open: None,
            default_open: true,
            on_open_change: None,
            return_focus: None,
            urgent: None,
            icon: None,
            title: None,
            description: None,
            children: Vec::new(),
            actions: Vec::new(),
            close_button: false,
            close_label: "Dismiss alert".into(),
            style: StyleRefinement::default(),
        }
    }

    /// Its colors, its icon and how urgent it is, [`AlertVariant::Default`] by default.
    pub fn variant(mut self, variant: AlertVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Controls whether it shows. Without it the component keeps track itself.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether it shows at first, when uncontrolled. `true` unless told otherwise.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Called with the new state when it is dismissed or shown.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Takes the focus when the alert closes with the focus in it.
    pub fn return_focus(mut self, focus: &FocusHandle) -> Self {
        self.return_focus = Some(focus.clone());
        self
    }

    /// Whether a screen reader is interrupted to read it. By default only for
    /// [`Warning`](AlertVariant::Warning) and [`Destructive`](AlertVariant::Destructive).
    pub fn urgent(mut self, urgent: bool) -> Self {
        self.urgent = Some(urgent);
        self
    }

    /// Starts with the variant's icon.
    pub fn show_icon(mut self, show: bool) -> Self {
        self.icon = show.then_some(None);
        self
    }

    /// Starts with this icon, in the variant's color.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(Some(icon));
        self
    }

    /// Heading at the top, in the color of the variant.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Muted text under the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Adds a button or link to the row at the bottom.
    pub fn action(self, action: impl IntoElement + 'static) -> Self {
        self.action_with(|_, _, _| action)
    }

    /// Adds buttons or links to the row at the bottom.
    pub fn actions(self, actions: impl IntoIterator<Item = impl IntoElement + 'static>) -> Self {
        actions.into_iter().fold(self, Self::action)
    }

    /// Like [`action`](Self::action), for one that needs to know the alert's state or dismiss it.
    pub fn action_with<E: IntoElement>(
        mut self,
        render: impl FnOnce(&AlertState, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.actions.push(Box::new(|state, window, cx| {
            render(state, window, cx).into_any_element()
        }));
        self
    }

    /// Ends with a button that dismisses it.
    pub fn close_button(mut self, close_button: bool) -> Self {
        self.close_button = close_button;
        self
    }

    /// Names the close button for assistive technology. "Dismiss alert" by default.
    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.close_label = label.into();
        self
    }
}

/// Children go between the description and the actions.
impl ParentElement for Alert {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Alert {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What a custom part of an [`Alert`] needs to know and do.
#[derive(Clone)]
pub struct AlertState {
    /// Whether the alert is open. `false` while it fades out.
    pub open: bool,
    /// The variant of the alert, for a part that goes with its color.
    pub variant: AlertVariant,
    own: Option<Entity<bool>>,
    on_open_change: Option<OnOpenChange>,
}

impl AlertState {
    /// Opens or closes the alert, and calls `on_open_change` if that is a change. A controlled
    /// alert waits for the app to pass another [`open`](Alert::open).
    pub fn set_open(&self, open: bool, window: &mut Window, cx: &mut App) {
        // Two clicks can arrive before the next frame.
        let now = self.own.as_ref().map_or(self.open, |own| *own.read(cx));
        if open == now {
            return;
        }
        if let Some(own) = &self.own {
            own.update(cx, |own, cx| {
                *own = open;
                cx.notify();
            });
        }
        if let Some(on_open_change) = &self.on_open_change {
            on_open_change(open, window, cx);
        }
    }

    /// Closes the alert, as its close button does.
    pub fn dismiss(&self, window: &mut Window, cx: &mut App) {
        self.set_open(false, window, cx);
    }
}

impl RenderOnce for Alert {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        scoped(id, window, |window| self.render_in_scope(window, cx))
    }
}

impl Alert {
    fn render_in_scope(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let own = window.use_keyed_state("open", cx, |_, _| self.default_open);
        let inside = window.use_keyed_state("inside", cx, |_, cx| cx.focus_handle());
        let inside = inside.read(cx).clone();
        let state = AlertState {
            open: self.open.unwrap_or(*own.read(cx)),
            variant: self.variant,
            own: self.open.is_none().then_some(own),
            on_open_change: self.on_open_change,
        };
        let open = state.open;
        if !open && inside.contains_focused(window, cx) && !inside.is_focused(window) {
            let focus = self.return_focus.clone();
            window.defer(cx, move |window, cx| match focus {
                Some(focus) => focus.focus(window, cx),
                None => window.blur(cx),
            });
        }

        let target = if open { 1. } else { 0. };
        let mut fade = |id: &'static str, seconds: f32| {
            let seconds = if open { seconds } else { 0.12 };
            let transition = Transition::tween(seconds, Ease::OUT);
            animated(id, target, transition, window, cx)
        };
        let (opacity, rise) = (fade("opacity", 0.18), fade("rise", 0.2));
        if !open && opacity == 0. && rise == 0. {
            return gpui::Empty.into_any_element();
        }

        let recolor = Transition::css(0.2, Ease::OUT);
        let (background, color) = self.variant.colors(&theme);
        let background = animated("background", background, recolor, window, cx);
        let color = animated("color", color, recolor, window, cx);

        let icon = self
            .icon
            .map(|icon| icon_slot(self.variant, icon, reduce, window, cx));
        let actions: Vec<_> = self
            .actions
            .into_iter()
            .map(|render| render(&state, window, cx))
            .collect();
        let content = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap_1()
            .children(
                self.title
                    .clone()
                    .map(|title| div().medium().child(text(title).id("title"))),
            )
            .children(self.description.clone().map(|description| {
                div()
                    .type_px(14., 14. * 1.625)
                    .text_color(theme.muted_foreground)
                    .child(text(description).id("description"))
            }))
            .children(self.children)
            .when(!actions.is_empty(), |this| {
                let row = div().flex().flex_wrap().items_center().gap_2().pt_2();
                this.child(row.children(actions))
            });
        let close = self
            .close_button
            .then(|| close_button(state, self.close_label, reduce, window, cx));

        let urgent = self.urgent.unwrap_or(self.variant.urgent());
        let mut body = div()
            .id("alert")
            .track_focus(&inside)
            .role(if urgent { Role::Alert } else { Role::Status })
            // What is in it is read out: the title and the description have ids.
            .aria(move |node| {
                node.set_live(if urgent {
                    Live::Assertive
                } else {
                    Live::Polite
                });
            })
            .relative()
            .w_full()
            .rounded_2xl()
            .p_4()
            .type_sm()
            .bg(background)
            .text_color(color);
        body.style().refine(&self.style);
        let body = body.child(
            div()
                .flex()
                .min_w_0()
                .items_start()
                .gap_3()
                .children(icon)
                .child(content)
                .children(close),
        );
        let glide = if reduce {
            Transition::NONE
        } else {
            motion::SPRING_LAYOUT
        };
        let lift = if reduce { 0. } else { -6. * (1. - rise) };
        effect(inert(surface(body, glide, window, cx), !open))
            .opacity(opacity)
            .transform(Transform::new().translate(0., lift))
            .into_any_element()
    }
}

/// The variant's icon, and that of the one it takes over from while that leaves upwards.
fn icon_slot(
    variant: AlertVariant,
    custom: Option<Icon>,
    reduce: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let now = custom.unwrap_or(variant.icon());
    let enter = Transition::tween(0.18, Ease::OUT);
    let exit = Transition::tween(0.1, Ease::OUT);
    let icons = presence_list("icons", &[variant], enter, exit, window, cx);
    let icons = icons.into_iter().map(|item| {
        // Opacity, height and scale.
        let hidden = |y: f32| if reduce { [0., 0., 1.] } else { [0., y, 0.9] };
        let shown = [1., 0., 1.];
        let initial = if item.initial { shown } else { hidden(4.) };
        let (target, transition) = if item.presence.open {
            (shown, enter)
        } else {
            (hidden(-4.), exit)
        };
        let variant = item.key as usize;
        let last = window.use_keyed_state(("last", variant), cx, |_, _| now);
        if item.presence.open {
            last.update(cx, |last, _| *last = now);
        }
        let id = ("icon", variant);
        let [opacity, y, scale] = animated_from(id, initial, target, transition, window, cx);
        effect(last.read(cx).size_4())
            .opacity(opacity)
            .transform(Transform::new().translate(0., y).scale(scale))
    });
    div()
        .relative()
        .flex_none()
        .mt_0p5()
        .size_4()
        .children(icons.map(|icon| div().cover().child(icon)))
}

fn close_button(
    state: AlertState,
    label: SharedString,
    reduce: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let pointer = pointer("close-pointer", window, cx);
    let focus = window.use_keyed_state("close-focus", cx, |_, cx| cx.focus_handle());
    let focus = focus.read(cx).clone();
    let ringed = focus_visible("close-ring", &focus, window, cx);
    let (background, color) = if pointer.hovered {
        (alpha(theme.foreground, 0.05), theme.foreground)
    } else {
        (gpui::transparent_black(), theme.muted_foreground)
    };
    let background = animated("close-background", background, Transition::CSS, window, cx);
    let color = animated("close-color", color, Transition::CSS, window, cx);
    let scale = if pointer.pressed && !reduce { 0.94 } else { 1. };
    let scale = animated("close-scale", scale, motion::SPRING_PRESS, window, cx);
    let button = pointer
        .track(div().id("close"))
        .relative()
        .flex()
        .size_8()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(background)
        .text_color(color)
        .cursor_pointer()
        .role(Role::Button)
        .aria_label(label)
        .track_focus(&focus.tab_stop(state.open))
        .on_click(move |_, window, cx| state.dismiss(window, cx))
        .when(ringed, |this| {
            this.child(box_shadow(px(16.), [ring(2., theme.ring)]))
        })
        .child(lucide::X.size_4());
    div()
        .flex_none()
        .m(px(-6.))
        .child(effect(button).transform(Transform::new().scale(scale)))
}

#[cfg(test)]
mod tests;
