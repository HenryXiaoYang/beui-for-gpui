//! Asking for permission to run a tool.

#[cfg(test)]
mod tests;

pub use crate::shared::agent::CodeLanguage;

use crate::{
    Transform,
    interaction::focus_visible,
    motion::{SPRING_PRESS, SPRING_SWAP},
    palette,
    prelude::*,
    shared::agent::{AgentCode, Disclosure, Openness, Toggle, icon_swap, spinner},
};
use gpui::Role;
use std::rc::Rc;

/// How far a request has come.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolApprovalStatus {
    /// Waits for an answer. Only now the buttons show.
    #[default]
    Pending,
    /// The answer is being passed on: a spinner and a blue badge.
    Approving,
    /// Allowed, but not running yet: a check and a green badge.
    Approved,
    /// Refused: a cross and a red badge.
    Denied,
    /// The tool is at work: a spinner and a blue badge.
    Running,
    /// The tool has finished: a check and a green badge.
    Complete,
    /// The tool has failed: an alert mark and a red badge.
    Error,
}

use ToolApprovalStatus as Status;

impl Status {
    fn icon(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approving | Self::Running => "busy",
            Self::Approved => "approved",
            Self::Denied => "denied",
            Self::Complete => "complete",
            Self::Error => "error",
        }
    }

    /// The badge's border and background color, and its text color in light and dark mode.
    fn colors(self) -> [gpui::Rgba; 3] {
        match self {
            Self::Pending => [palette::AMBER_500, palette::AMBER_600, palette::AMBER_400],
            Self::Approving | Self::Running => {
                [palette::BLUE_500, palette::BLUE_600, palette::BLUE_400]
            }
            Self::Approved | Self::Complete => [
                palette::EMERALD_500,
                palette::EMERALD_600,
                palette::EMERALD_400,
            ],
            Self::Denied | Self::Error => [palette::ROSE_500, palette::ROSE_600, palette::ROSE_400],
        }
    }
}

/// The card's own texts, for translation.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolApprovalLabels {
    /// The heading, unless [`ToolApproval::title`] says otherwise. "Allow this tool to run?" by
    /// default.
    pub title: SharedString,
    /// On the button that opens the parameters, "View details" by default.
    pub view_details: SharedString,
    /// On the button for [`ToolApproval::on_approve`], "Allow once" by default.
    pub allow_once: SharedString,
    /// On the button for [`ToolApproval::on_always_allow`], "Always allow" by default.
    pub always_allow: SharedString,
    /// On the button for [`ToolApproval::on_deny`], "Deny" by default.
    pub deny: SharedString,
    /// On the badge while the request waits, "Approval required" by default.
    pub pending: SharedString,
    /// On the badge while the answer is passed on, "Approving" by default.
    pub approving: SharedString,
    /// On the badge of an allowed request, "Approved" by default.
    pub approved: SharedString,
    /// On the badge of a refused request, "Denied" by default.
    pub denied: SharedString,
    /// On the badge while the tool runs, "Running" by default.
    pub running: SharedString,
    /// On the badge of a finished tool, "Completed" by default.
    pub complete: SharedString,
    /// On the badge of a failed tool, "Failed" by default.
    pub error: SharedString,
}

impl Default for ToolApprovalLabels {
    fn default() -> Self {
        Self {
            title: "Allow this tool to run?".into(),
            view_details: "View details".into(),
            allow_once: "Allow once".into(),
            always_allow: "Always allow".into(),
            deny: "Deny".into(),
            pending: "Approval required".into(),
            approving: "Approving".into(),
            approved: "Approved".into(),
            denied: "Denied".into(),
            running: "Running".into(),
            complete: "Completed".into(),
            error: "Failed".into(),
        }
    }
}

impl ToolApprovalLabels {
    fn status(&self, status: Status) -> SharedString {
        match status {
            Status::Pending => &self.pending,
            Status::Approving => &self.approving,
            Status::Approved => &self.approved,
            Status::Denied => &self.denied,
            Status::Running => &self.running,
            Status::Complete => &self.complete,
            Status::Error => &self.error,
        }
        .clone()
    }
}

/// An argument of the tool, listed in the details.
pub struct ToolParameter {
    id: ElementId,
    label: SharedString,
    value: Option<AnyElement>,
}

impl ToolParameter {
    /// `id` must be unique among the tool's parameters.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: None,
        }
    }

    /// Its value as text, in monospace.
    pub fn text(self, value: impl Into<SharedString>) -> Self {
        self.value(text(value).break_words().id("value"))
    }

    /// Any value, such as a [`ToolApprovalCode`].
    pub fn value(mut self, value: impl IntoElement) -> Self {
        self.value = Some(value.into_any_element());
        self
    }
}

/// Code with syntax colors, wrapped rather than scrolled, for the value of a [`ToolParameter`].
#[derive(IntoElement)]
pub struct ToolApprovalCode {
    code: SharedString,
    language: CodeLanguage,
    style: StyleRefinement,
}

impl ToolApprovalCode {
    /// Shows all of `code`, however long. Give a parameter only one of these, as they all have the
    /// same id.
    pub fn new(code: impl Into<SharedString>) -> Self {
        Self {
            code: code.into(),
            language: CodeLanguage::Bash,
            style: StyleRefinement::default(),
        }
    }

    /// The language whose syntax to color, [`CodeLanguage::Bash`] by default.
    pub fn language(mut self, language: CodeLanguage) -> Self {
        self.language = language;
        self
    }
}

impl Styled for ToolApprovalCode {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ToolApprovalCode {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let mut code = AgentCode::new("code", self.code)
            .language(self.language)
            .wrap()
            .rounded_lg()
            .border_1()
            .border_color(alpha(theme.border, 0.5))
            .bg(alpha(theme.muted, 0.3))
            .px_2p5()
            .py_2();
        code.style().refine(&self.style);
        code
    }
}

type OnAnswer = Rc<dyn Fn(&mut Window, &mut App)>;

/// A card that asks whether an agent may use a tool, and then follows what comes of it.
///
/// You keep the [`status`](Self::status) and change it from the callbacks. The details fold once
/// the request is answered.
///
/// ```
/// # use beui::{prelude::*, tool_approval::{ToolApproval, ToolApprovalCode, ToolParameter}};
/// ToolApproval::new("tests", "terminal.run")
///     .description("The agent wants to run the project's tests.")
///     .parameter(ToolParameter::new("command", "Command").value(ToolApprovalCode::new("bun test")))
///     .on_approve(|_, _| println!("run it"))
///     .on_deny(|_, _| println!("don't"));
/// ```
#[derive(IntoElement)]
pub struct ToolApproval {
    id: ElementId,
    tool: SharedString,
    title: Option<SharedString>,
    description: Option<SharedString>,
    parameters: Vec<ToolParameter>,
    status: Status,
    openness: Openness,
    on_approve: Option<OnAnswer>,
    on_always_allow: Option<OnAnswer>,
    on_deny: Option<OnAnswer>,
    labels: ToolApprovalLabels,
    style: StyleRefinement,
}

impl ToolApproval {
    /// `tool` is its name, shown in monospace.
    pub fn new(id: impl Into<ElementId>, tool: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            tool: tool.into(),
            title: None,
            description: None,
            parameters: Vec::new(),
            status: Status::default(),
            openness: Openness::default(),
            on_approve: None,
            on_always_allow: None,
            on_deny: None,
            labels: ToolApprovalLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// The heading. "Allow this tool to run?" by default.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// What the tool will do, in a sentence.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Adds an argument to the details, which can be opened when there are any.
    pub fn parameter(mut self, parameter: ToolParameter) -> Self {
        self.parameters.push(parameter);
        self
    }

    /// Adds arguments to the details, below the ones before them.
    pub fn parameters(mut self, parameters: impl IntoIterator<Item = ToolParameter>) -> Self {
        self.parameters.extend(parameters);
        self
    }

    /// How far the request has come, [`ToolApprovalStatus::Pending`] by default. It sets the icon
    /// and the badge, and only a pending request has buttons.
    pub fn status(mut self, status: ToolApprovalStatus) -> Self {
        self.status = status;
        self
    }

    /// Whether the details show, for controlled use.
    pub fn open(mut self, open: bool) -> Self {
        self.openness.open = Some(open);
        self
    }

    /// Whether the details show at first when the card keeps that state itself.
    pub fn default_open(mut self, open: bool) -> Self {
        self.openness.default_open = open;
        self
    }

    /// Called when the details open or close, or ask to when controlled.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.openness.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Called when "Allow once" is pressed. The button is there without it too, but does nothing.
    pub fn on_approve(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_approve = Some(Rc::new(handler));
        self
    }

    /// Called when "Always allow" is pressed. The button is only there when this is set.
    pub fn on_always_allow(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_always_allow = Some(Rc::new(handler));
        self
    }

    /// Called when "Deny" is pressed. The button is there without it too, but does nothing.
    pub fn on_deny(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_deny = Some(Rc::new(handler));
        self
    }

    /// Replaces the card's own texts, which are English by default.
    pub fn labels(mut self, labels: ToolApprovalLabels) -> Self {
        self.labels = labels;
        self
    }
}

/// Styles the card.
impl Styled for ToolApproval {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The badge's 11px text inherits the line height ratio of the card's, 20 to 14, which Chrome fits
/// into a box of whole device pixels.
const BADGE_LINE: f32 = 15.5;

impl RenderOnce for ToolApproval {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let details = std::mem::take(&mut self.openness).follow(
                &self.status,
                self.status,
                |before, _| (*before == Status::Pending).then_some(false),
                window,
                cx,
            );
            let title = self.title.take().unwrap_or(self.labels.title.clone());
            let header = div()
                .flex()
                .items_start()
                .gap_3()
                .p_4()
                .child(self.icon(window, cx))
                .child(self.summary(&title, &details, window, cx));
            let parameters = std::mem::take(&mut self.parameters);
            let list = div()
                .mx_4()
                .mb_4()
                .flex()
                .flex_col()
                .gap_2()
                .rounded_xl()
                .border_1()
                .border_color(alpha(theme.border, 0.5))
                .bg(alpha(theme.background, 0.7))
                .p_3()
                .type_xs()
                .children(parameters.into_iter().map(|parameter| {
                    div()
                        .id(parameter.id)
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .flex_none()
                                .w(px(112.))
                                .text_color(theme.muted_foreground)
                                .child(text(parameter.label).id("label")),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .mono()
                                .text_color(alpha(theme.foreground, 0.85))
                                .children(parameter.value),
                        )
                }));
            let mut card = div()
                .id(id)
                .role(Role::Group)
                .aria_label(title)
                .when(self.status.icon() == "busy", |this| {
                    this.aria(|node| node.set_busy())
                })
                .w_full()
                .overflow_hidden()
                .rounded_2xl()
                .border_1()
                .border_color(alpha(theme.border, 0.6))
                .bg(theme.background)
                .type_sm();
            card.style().refine(&self.style);
            card.child(header)
                .child(Disclosure::new("details", details.open).child(list))
                .children(self.actions(window, cx))
        })
    }
}

impl ToolApproval {
    /// Each change of the icon morphs: shield, then spinner, then check or cross.
    fn icon(&self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let icon = icon_swap("icon", self.status.icon(), window, cx, |key, window, cx| {
            match key {
                "busy" => return spinner(16., window, cx).into_any_element(),
                "error" => lucide::CIRCLE_ALERT,
                "denied" => lucide::X,
                "approved" | "complete" => lucide::CHECK,
                _ => lucide::SHIELD_CHECK,
            }
            .size_4()
            .into_any_element()
        });
        div()
            .mt_0p5()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size_8()
            .rounded_full()
            .border_1()
            .border_color(alpha(theme.border, 0.6))
            .bg(theme.background)
            .text_color(if self.status == Status::Error {
                theme.destructive
            } else {
                theme.muted_foreground
            })
            .child(icon)
    }

    fn summary(
        &self,
        title: &SharedString,
        details: &Toggle,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let heading = div()
            .min_w_0()
            .child(
                div()
                    .medium()
                    .text_color(theme.foreground)
                    .child(text(title.clone())),
            )
            .child(
                div()
                    .mt_0p5()
                    .mono()
                    .type_xs()
                    .text_color(theme.muted_foreground)
                    .child(text(self.tool.clone()).truncate().id("tool")),
            );
        let more = (!self.parameters.is_empty()).then(|| self.trigger(details, window, cx));
        div()
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .flex()
                    .min_w_0()
                    .items_start()
                    .justify_between()
                    .gap_3()
                    .child(heading)
                    .child(self.badge(window, cx)),
            )
            .children(self.description.clone().map(|description| {
                div()
                    .mt_2()
                    .text_color(theme.muted_foreground)
                    .child(text(description).id("description"))
            }))
            .children(more)
    }

    fn badge(&self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let dark = cx.theme().dark;
        let reduce = motion::reduced_motion(cx);
        let [tint, light, night] = self.status.colors();
        let color: Hsla = if dark { night } else { light }.into();
        let color = animated("badge-color", color, Transition::CSS, window, cx);
        let tint = animated("badge-tint", Hsla::from(tint), Transition::CSS, window, cx);
        let roll = Transition::tween(if reduce { 0.12 } else { 0.18 }, Ease::OUT);
        let labels = motion::presence_list("badge", &[self.status], roll, roll, window, cx);
        let settled = labels.len() == 1;
        // The label rolls up as the status moves on.
        let labels = labels.into_iter().map(|label| {
            let shown = if label.initial && label.presence.open {
                1.
            } else {
                label.presence.progress
            };
            let y = match (reduce, label.presence.open) {
                (true, _) => 0.,
                (false, true) => 6. * (1. - shown),
                (false, false) => -6. * (1. - shown),
            };
            let words = text(self.labels.status(label.key)).nowrap();
            let words = if label.presence.open {
                div().child(words.id("status"))
            } else {
                div().absolute().top(px(2.)).left(px(8.)).child(words)
            };
            effect(words)
                .opacity(shown)
                .transform(Transform::new().translate(0., y))
        });
        let badge = div()
            .relative()
            .flex_none()
            .rounded_full()
            .border_1()
            .border_color(alpha(tint, 0.3))
            .bg(alpha(tint, 0.1))
            .px_2()
            .py_0p5()
            .type_px(11., BADGE_LINE)
            .medium()
            .text_color(color)
            .children(labels.collect::<Vec<_>>());
        if settled {
            badge.into_any_element()
        } else {
            effect(badge).rounded(px(99.)).clip().into_any_element()
        }
    }

    fn trigger(
        &self,
        details: &Toggle,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let pointer = pointer("trigger-pointer", window, cx);
        let color = if pointer.hovered {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let color = animated("trigger-color", color, Transition::CSS, window, cx);
        let turn = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            SPRING_SWAP
        };
        let turned = if details.open { 180. } else { 0. };
        let turned = animated("chevron", turned, turn, window, cx);
        let focus = window.use_keyed_state("trigger-focus", cx, |_, cx| {
            cx.focus_handle().tab_stop(true)
        });
        let focus = focus.read(cx).clone();
        let ringed = focus_visible("trigger-ring", &focus, window, cx);
        let toggle = details.clone();
        let trigger = pointer
            .track(div().id("trigger"))
            .track_focus(&focus)
            .role(Role::Button)
            .aria_label(self.labels.view_details.clone())
            .aria_expanded(details.open)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap_1()
            .rounded_full()
            .type_xs()
            .medium()
            .text_color(color)
            .cursor_pointer()
            .on_click(move |_, window, cx| toggle.toggle(window, cx))
            .when(ringed, |this| {
                this.child(box_shadow(px(99.), [ring(2., theme.ring)]))
            })
            .child(text(self.labels.view_details.clone()).nowrap())
            .child(lucide::CHEVRON_DOWN.size_3p5().rotate(turned));
        // An inline box in CSS, whose line is a pixel taller than itself.
        div().mt_2().pb(px(1.)).flex().child(trigger)
    }

    /// The buttons, while the request waits for an answer.
    fn actions(&self, window: &mut Window, cx: &mut App) -> Option<impl IntoElement + use<>> {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let fade = Transition::tween(if reduce { 0.12 } else { 0.22 }, Ease::OUT);
        let row = motion::presence_list(
            "actions",
            if self.status == Status::Pending {
                &[()]
            } else {
                &[]
            },
            fade,
            fade,
            window,
            cx,
        )
        .pop()?;
        let open = row.presence.open;
        let shown = if row.initial && open {
            1.
        } else {
            row.presence.progress
        };
        let y = if open && !reduce {
            4. * (1. - shown)
        } else {
            0.
        };
        let labels = &self.labels;
        let mut button = |id, look, label: &SharedString, on_click: &Option<OnAnswer>| {
            let on_click = on_click.clone().filter(|_| open);
            action(id, look, label.clone(), on_click, window, cx)
        };
        let row = div()
            .relative()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .border_t_1()
            .border_color(alpha(theme.border, 0.6))
            .px_4()
            .py_3()
            .child(button(
                "allow-once",
                Look::Primary,
                &labels.allow_once,
                &self.on_approve,
            ))
            .when(self.on_always_allow.is_some(), |this| {
                this.child(button(
                    "always-allow",
                    Look::Outline,
                    &labels.always_allow,
                    &self.on_always_allow,
                ))
            })
            .child(button("deny", Look::Ghost, &labels.deny, &self.on_deny));
        Some(
            effect(row)
                .opacity(shown)
                .transform(Transform::new().translate(0., y)),
        )
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Primary,
    Outline,
    Ghost,
}

fn action(
    id: &'static str,
    look: Look,
    label: SharedString,
    on_click: Option<OnAnswer>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    window.with_id(id, |window| {
        let pointer = pointer("pointer", window, cx);
        let tint = alpha(theme.foreground, 0.06);
        let (background, color) = match (look, pointer.hovered) {
            (Look::Primary, _) => (theme.primary, theme.primary_foreground),
            (Look::Outline, false) => (theme.background, theme.foreground),
            (Look::Ghost, false) => (gpui::transparent_black(), theme.muted_foreground),
            (_, true) => (tint, theme.foreground),
        };
        let background = animated("background", background, Transition::CSS, window, cx);
        let color = animated("color", color, Transition::CSS, window, cx);
        let pressed = pointer.pressed && !motion::reduced_motion(cx);
        let scale = if pressed { 0.97 } else { 1. };
        let scale = animated("scale", scale, SPRING_PRESS, window, cx);
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true));
        let focus = focus.read(cx).clone();
        let rings = match (focus_visible("ring", &focus, window, cx), look) {
            (false, _) => Vec::new(),
            // beUI doesn't say what color the offset is, which makes it white in dark mode too.
            (true, Look::Primary) => vec![ring(2., gpui::white()), ring(4., theme.ring)],
            (true, _) => vec![ring(2., theme.ring)],
        };
        let border = if look == Look::Outline { 1. } else { 0. };
        let button = pointer
            .track(div().id(id))
            .track_focus(&focus)
            .role(Role::Button)
            .aria_label(label.clone())
            .relative()
            .flex_none()
            .rounded_full()
            .when(look == Look::Outline, |this| {
                this.border_1().border_color(alpha(theme.border, 0.6))
            })
            .bg(background)
            .px_3()
            .py_1p5()
            .type_xs()
            .medium()
            .text_color(color)
            .cursor_pointer()
            .when_some(on_click, |this, on_click| {
                this.on_click(move |_, window, cx| on_click(window, cx))
            })
            .child(box_shadow(px(99.), rings).border(border))
            .child(text(label).nowrap());
        effect(button).transform(Transform::new().scale(scale))
    })
}
