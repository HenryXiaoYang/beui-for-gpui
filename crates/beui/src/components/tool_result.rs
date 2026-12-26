//! What a tool printed or answered.

#[cfg(test)]
mod tests;

pub use crate::shared::agent::CodeLanguage;

use crate::{
    action_swap::{ActionSwapText, SwapContent},
    interaction::focus_visible,
    motion::SPRING_SWAP,
    palette,
    prelude::*,
    shared::agent::{
        Action, AgentCode, Disclosure, OnCopy, Openness, Toggle, copy_state, icon_swap, scroller,
        spinner,
    },
};
use gpui::{Role, accesskit::Live};
use std::rc::Rc;

/// How the run of a tool went, for [`ToolResult::status`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolResultStatus {
    /// Output is still arriving. The panel follows it.
    #[default]
    Running,
    /// It ended well: a green check.
    Success,
    /// It failed: a red cross.
    Error,
    /// It was stopped before its end: a muted "no entry" sign.
    Cancelled,
}

use ToolResultStatus as Status;

/// Picks the icon of a [`ToolResult`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolResultKind {
    /// A terminal window, for commands.
    Terminal,
    /// Braces, for calls to an API.
    Request,
    /// A wrench, for any other tool.
    #[default]
    Custom,
}

/// The words of a [`ToolResult`].
#[derive(Clone, Debug)]
pub struct ToolResultLabels {
    /// At the end of the row while the tool runs, "Running" by default.
    pub running: SharedString,
    /// At the end of the row after a run that ended well, "Completed" by default.
    pub success: SharedString,
    /// At the end of the row after a failed run, "Failed" by default.
    pub error: SharedString,
    /// At the end of the row after a cancelled run, "Cancelled" by default.
    pub cancelled: SharedString,
    /// Tooltip and name of the copy button, "Copy result" by default.
    pub copy: SharedString,
    /// Tooltip and name of the copy button for a moment after it was used, "Copied" by default.
    pub copied: SharedString,
    /// Tooltip and name of the button for [`ToolResult::on_retry`], "Run again" by default.
    pub retry: SharedString,
}

impl Default for ToolResultLabels {
    fn default() -> Self {
        Self {
            running: "Running".into(),
            success: "Completed".into(),
            error: "Failed".into(),
            cancelled: "Cancelled".into(),
            copy: "Copy result".into(),
            copied: "Copied".into(),
            retry: "Run again".into(),
        }
    }
}

/// The output of a tool under a row that says how the run went and folds it away.
///
/// While it is [`Running`](ToolResultStatus::Running) it scrolls along with its output. It opens
/// when a run starts and folds once it has ended.
///
/// ```
/// # use beui::{prelude::*, tool_result::{ToolResult, ToolResultKind, ToolResultOutput}};
/// ToolResult::new("tests", "terminal.run", "Running tests")
///     .kind(ToolResultKind::Terminal)
///     .child(ToolResultOutput::new("output", "$ cargo test"));
/// ```
#[derive(IntoElement)]
pub struct ToolResult {
    id: ElementId,
    tool: SharedString,
    title: SharedString,
    status: ToolResultStatus,
    kind: ToolResultKind,
    meta: Option<SharedString>,
    icon: Option<AnyElement>,
    openness: Openness,
    collapse_on_complete: bool,
    max_height: f32,
    copy_text: Option<SharedString>,
    on_copy: Option<OnCopy>,
    on_retry: Option<OnCopy>,
    labels: ToolResultLabels,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl ToolResult {
    /// `tool` is its name, in small type after the `title`. A title that changes rolls over.
    pub fn new(
        id: impl Into<ElementId>,
        tool: impl Into<SharedString>,
        title: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            tool: tool.into(),
            title: title.into(),
            status: ToolResultStatus::default(),
            kind: ToolResultKind::default(),
            meta: None,
            icon: None,
            openness: Openness {
                default_open: true,
                ..Openness::default()
            },
            collapse_on_complete: true,
            max_height: 220.,
            copy_text: None,
            on_copy: None,
            on_retry: None,
            labels: ToolResultLabels::default(),
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// How the run went, [`ToolResultStatus::Running`] by default. The output unfolds as it changes
    /// to running, and folds as it changes from that.
    pub fn status(mut self, status: ToolResultStatus) -> Self {
        self.status = status;
        self
    }

    /// Which icon is before the title: a wrench by default, for [`ToolResultKind::Custom`].
    pub fn kind(mut self, kind: ToolResultKind) -> Self {
        self.kind = kind;
        self
    }

    /// A short detail after the title, such as a duration or a count.
    pub fn meta(mut self, meta: impl Into<SharedString>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    /// Replaces the icon of its [`kind`](Self::kind).
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Whether the output shows, for controlled use.
    pub fn open(mut self, open: bool) -> Self {
        self.openness.open = Some(open);
        self
    }

    /// Whether the output shows at first when this keeps that state itself. It does by default.
    pub fn default_open(mut self, open: bool) -> Self {
        self.openness.default_open = open;
        self
    }

    /// Called when the output shows or folds, or asks to when controlled.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.openness.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Whether it folds when the run ends. It does by default.
    pub fn collapse_on_complete(mut self, collapse: bool) -> Self {
        self.collapse_on_complete = collapse;
        self
    }

    /// How tall the output gets before it scrolls, in pixels. 220 by default.
    pub fn max_height(mut self, height: impl Into<Pixels>) -> Self {
        self.max_height = f32::from(height.into()).max(0.);
        self
    }

    /// Shows a button that copies this, unless it is empty.
    pub fn copy_text(mut self, text: impl Into<SharedString>) -> Self {
        self.copy_text = Some(text.into()).filter(|text: &SharedString| !text.is_empty());
        self
    }

    /// Called when the copy button is pressed, in place of copying the
    /// [`copy_text`](Self::copy_text). It also shows that button when there is no such text.
    pub fn on_copy(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_copy = Some(Rc::new(handler));
        self
    }

    /// Called when the button to run the tool again is pressed, which is only there when this is
    /// set.
    pub fn on_retry(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_retry = Some(Rc::new(handler));
        self
    }

    /// Replaces the texts that this brings along, which are English by default.
    pub fn labels(mut self, labels: ToolResultLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl ParentElement for ToolResult {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ToolResult {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Text that a tool printed, with syntax colors, for inside a [`ToolResult`]. Only the lines in
/// view are laid out, so long output stays cheap.
#[derive(IntoElement)]
pub struct ToolResultOutput(AgentCode);

impl ToolResultOutput {
    /// `output` is all of the text so far, with lines that wrap. `id` is unique in the
    /// [`ToolResult`].
    pub fn new(id: impl Into<ElementId>, output: impl Into<SharedString>) -> Self {
        Self(AgentCode::new(id, output).wrap())
    }

    /// The language whose syntax to color, [`CodeLanguage::Bash`] by default.
    pub fn language(self, language: CodeLanguage) -> Self {
        Self(self.0.language(language))
    }

    /// Whether long lines wrap, which they do by default, or scroll sideways.
    pub fn wrap(self, wrap: bool) -> Self {
        Self(if wrap { self.0.wrap() } else { self.0.nowrap() })
    }
}

impl Styled for ToolResultOutput {
    fn style(&mut self) -> &mut StyleRefinement {
        self.0.style()
    }
}

impl RenderOnce for ToolResultOutput {
    fn render(mut self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = alpha(cx.theme().foreground, 0.8);
        self.0.style().text.color.get_or_insert(color);
        self.0
    }
}

impl RenderOnce for ToolResult {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let collapse = self.collapse_on_complete;
            let toggle = std::mem::take(&mut self.openness).follow(
                &self.status,
                self.status,
                |before, now| match (before, now) {
                    (_, Status::Running) => Some(true),
                    (Status::Running, _) if collapse => Some(false),
                    _ => None,
                },
                window,
                cx,
            );
            let trigger = self.trigger(&toggle, window, cx);
            let panel = self.panel(&toggle, window, cx);
            let mut root = div().id(id).w_full().type_sm();
            root.style().refine(&self.style);
            root.child(trigger).child(
                Disclosure::new("content", toggle.open)
                    .region(self.title.clone())
                    .child(div().pl_6().pt_1p5().child(panel)),
            )
        })
    }
}

/// Text that rolls over when it changes, in a box that shrinks and cuts it.
fn rolling(id: &'static str, content: &SharedString) -> ActionSwapText {
    ActionSwapText::new(id, content.clone(), SwapContent::from(content.clone())).roll()
}

impl ToolResult {
    fn trigger(
        &mut self,
        toggle: &Toggle,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let shade =
            |light: gpui::Rgba, dark: gpui::Rgba| Hsla::from(if theme.dark { dark } else { light });
        let (status, label, color) = match self.status {
            Status::Running => (
                "running",
                &self.labels.running,
                shade(palette::BLUE_600, palette::BLUE_400),
            ),
            Status::Success => (
                "success",
                &self.labels.success,
                shade(palette::EMERALD_600, palette::EMERALD_400),
            ),
            Status::Error => (
                "error",
                &self.labels.error,
                shade(palette::ROSE_600, palette::ROSE_400),
            ),
            Status::Cancelled => ("cancelled", &self.labels.cancelled, theme.muted_foreground),
        };
        let status_icon = icon_swap(
            "status-icon",
            status,
            window,
            cx,
            |key, window, cx| match key {
                "running" => spinner(12., window, cx).into_any_element(),
                "success" => lucide::CIRCLE_CHECK.size_3().into_any_element(),
                "error" => lucide::CIRCLE_X.size_3().into_any_element(),
                _ => lucide::BAN.size_3().into_any_element(),
            },
        );
        let icon = self.icon.take().unwrap_or_else(|| {
            let icon = match self.kind {
                ToolResultKind::Terminal => lucide::SQUARE_TERMINAL,
                ToolResultKind::Request => lucide::BRACES,
                ToolResultKind::Custom => lucide::WRENCH,
            };
            icon.size_4().into_any_element()
        });
        let pointer = pointer("trigger-pointer", window, cx);
        let chevron = if pointer.hovered {
            theme.muted_foreground
        } else {
            alpha(theme.muted_foreground, 0.5)
        };
        let chevron = animated("chevron-color", chevron, Transition::CSS, window, cx);
        let turn = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            SPRING_SWAP
        };
        let turned = if toggle.open { 180. } else { 0. };
        // It also turns as it appears, because beUI gives it no first angle.
        let turned = animated_from("chevron", 0., turned, turn, window, cx);
        let focus = window.use_keyed_state("trigger-focus", cx, |_, cx| {
            cx.focus_handle().tab_stop(true)
        });
        let focus = focus.read(cx).clone();
        let ringed = focus_visible("trigger-ring", &focus, window, cx);
        let name = [
            Some(&self.title),
            self.meta.as_ref(),
            Some(&self.tool),
            Some(label),
        ];
        let name: Vec<&str> = name
            .into_iter()
            .flatten()
            .map(|part| part.as_ref())
            .collect();
        // `text-[11px]` keeps the line height ratio of `text-sm`.
        let small = |this: gpui::Div| this.type_px(11., 11. * 20. / 14.);
        let toggle = toggle.clone();
        pointer
            .track(div().id("trigger"))
            .track_focus(&focus)
            .role(Role::Button)
            .aria_label(name.join(" "))
            .aria_expanded(toggle.open)
            .relative()
            .flex()
            .min_h_9()
            .w_full()
            .items_center()
            .gap_2()
            .rounded_full()
            .py_1()
            .cursor_pointer()
            .on_click(move |_, window, cx| toggle.toggle(window, cx))
            .when(ringed, |this| {
                let rings = [ring(2., theme.background), ring(4., theme.ring)];
                this.child(box_shadow(px(99.), rings))
            })
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size_4()
                    .text_color(theme.muted_foreground)
                    .child(icon),
            )
            .child(
                div()
                    .flex()
                    .min_w_0()
                    .flex_1()
                    // On one baseline. GPUI's own way takes the bottom of these boxes for it.
                    .items_start()
                    .gap_2()
                    .child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .medium()
                            .text_color(alpha(theme.foreground, 0.9))
                            .child(rolling("title", &self.title)),
                    )
                    .children(self.meta.as_ref().map(|meta| {
                        div()
                            .flex_none()
                            .mt(px(3.))
                            .type_xs()
                            .text_color(alpha(theme.muted_foreground, 0.6))
                            .child(rolling("meta", meta))
                    }))
                    .child(
                        small(div())
                            .mt(px(3.5))
                            .min_w_0()
                            .overflow_hidden()
                            .mono()
                            .text_color(alpha(theme.muted_foreground, 0.55))
                            .child(rolling("tool", &self.tool)),
                    ),
            )
            .child(
                small(div())
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap_1()
                    .medium()
                    .text_color(color)
                    .child(status_icon)
                    .child(ActionSwapText::new("status", status, label.clone()).roll()),
            )
            .child(
                lucide::CHEVRON_DOWN
                    .size_3p5()
                    .rotate(turned)
                    .text_color(chevron),
            )
    }

    fn panel(
        &mut self,
        toggle: &Toggle,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let running = toggle.open && self.status == Status::Running;
        let scroller = scroller(running, window, cx);
        let output = div().p_3().children(self.children.drain(..));
        let busy = self.status == Status::Running;
        let viewport = div().id("viewport").role(Role::Log).child(output);
        let viewport = viewport.aria(move |node| {
            node.set_live(Live::Polite);
            if busy {
                node.set_busy();
            }
        });
        let panel = div()
            .bg(alpha(cx.theme().muted, 0.8))
            .child(scroller.wrap(viewport, self.max_height))
            .children(self.actions(toggle.opened, window, cx));
        effect(panel).rounded(px(12.)).clip()
    }

    fn actions(
        &mut self,
        opened: usize,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<impl IntoElement + use<>> {
        // Folded content never hears the pointer leave, so its state goes with it.
        let id = ("actions", opened);
        let (copy, retry) = window.with_id(id, |window| {
            (self.copy_button(window, cx), self.retry_button(window, cx))
        });
        (copy.is_some() || retry.is_some()).then(|| {
            div()
                .id(id)
                .flex()
                .items_center()
                .gap_0p5()
                .px_2()
                .pb_1p5()
                .children(copy)
                .children(retry)
        })
    }

    fn copy_button(&mut self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        let on_copy = self.on_copy.take();
        if self.copy_text.is_none() && on_copy.is_none() {
            return None;
        }
        let state = copy_state(window, cx);
        let (key, label) = if state.copied {
            ("copied", self.labels.copied.clone())
        } else {
            ("copy", self.labels.copy.clone())
        };
        let icon = icon_swap("copy-icon", key, window, cx, |key, _, _| {
            if key == "copied" {
                lucide::CHECK.size_3p5()
            } else {
                lucide::COPY.size_3p5()
            }
        });
        let text = self.copy_text.clone();
        let copy = move |window: &mut Window, cx: &mut App| {
            state.copy(text.as_ref(), on_copy.as_ref(), window, cx);
        };
        Some(Action::new("copy", label).render(icon, copy, window, cx))
    }

    fn retry_button(&mut self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        let on_retry = self.on_retry.take()?;
        Some(Action::new("retry", self.labels.retry.clone()).render(
            lucide::ROTATE_CCW.size_3p5(),
            move |window, cx| on_retry(window, cx),
            window,
            cx,
        ))
    }
}
