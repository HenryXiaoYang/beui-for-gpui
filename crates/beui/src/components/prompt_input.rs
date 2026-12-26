//! Prompt Input.

mod commands;
mod controls;
#[cfg(test)]
mod tests;

use crate::{
    field::{Field, OnText, Watched, field},
    prelude::*,
};
use commands::Slash;
use gpui::{ClipboardEntry, ExternalPaths, FocusHandle, Role, ScrollHandle};
use gpui::{Entity, EntityInputHandler as _, Focusable as _, KeyDownEvent, MouseButton};
use std::{path::PathBuf, rc::Rc};

/// The height of a line of the prompt.
const LINE: f32 = 24.;
/// The space above the first line, which scrolls with the text.
const TOP: f32 = 6.;

type OnValue = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type OnSubmit = Rc<dyn Fn(&str, Option<&SharedString>, &mut Window, &mut App)>;
type OnStop = Rc<dyn Fn(&mut Window, &mut App)>;
type OnAttach = Rc<dyn Fn(&[PromptAttachment], &mut Window, &mut App)>;

/// An icon in the prompt input's menus: one of Lucide's, or anything else through
/// [`draw`](Self::draw).
#[derive(Clone)]
pub struct PromptIcon(Mark);

#[derive(Clone)]
enum Mark {
    Lucide(Icon),
    Drawn(Rc<dyn Fn() -> AnyElement>),
}

impl PromptIcon {
    /// Something of your own, such as a logo. It should be 16px in size.
    pub fn draw<E: IntoElement>(draw: impl Fn() -> E + 'static) -> Self {
        Self(Mark::Drawn(Rc::new(move || draw().into_any_element())))
    }

    /// `size` is for Lucide's.
    fn element(&self, size: f32) -> AnyElement {
        match &self.0 {
            Mark::Lucide(icon) => icon.px(size).into_any_element(),
            Mark::Drawn(draw) => draw(),
        }
    }
}

impl From<Icon> for PromptIcon {
    fn from(icon: Icon) -> Self {
        Self(Mark::Lucide(icon))
    }
}

/// A model that can answer the prompt.
#[derive(Clone)]
pub struct PromptModel {
    value: SharedString,
    label: SharedString,
    icon: Option<PromptIcon>,
    disabled: bool,
}

impl PromptModel {
    /// `value` is what the handlers get.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            disabled: false,
        }
    }

    /// Shown before the name, in the menu and while the model is selected.
    pub fn icon(mut self, icon: impl Into<PromptIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Stops the model from being picked.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Something the add menu does, such as attaching a file.
#[derive(Clone)]
pub struct PromptAction {
    value: SharedString,
    label: SharedString,
    description: Option<SharedString>,
    icon: Option<PromptIcon>,
    disabled: bool,
}

impl PromptAction {
    /// `value` is what [`PromptInput::on_action`] gets.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            icon: None,
            disabled: false,
        }
    }

    /// A muted line under the label.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Shown before the label in the add menu. None by default.
    pub fn icon(mut self, icon: impl Into<PromptIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Stops the action from being chosen.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A command that a slash finds.
#[derive(Clone)]
pub struct PromptCommand {
    value: SharedString,
    label: SharedString,
    description: Option<SharedString>,
    icon: Option<PromptIcon>,
}

impl PromptCommand {
    /// Typing `/value`, or part of it or of the label, finds the command. Picking it writes
    /// `/value ` into the prompt.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            icon: None,
        }
    }

    /// Muted text beside the label.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Shown before the label in the list of commands. None by default.
    pub fn icon(mut self, icon: impl Into<PromptIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }
}

/// Something that was dropped on the prompt input or pasted into it.
#[derive(Clone, Debug, PartialEq)]
pub enum PromptAttachment {
    /// The path of a file or a folder, which isn't read.
    File(PathBuf),
    /// A picture without a file, such as a screenshot.
    Image(gpui::Image),
}

/// The prompt input's own texts, for translation.
#[derive(Clone, Debug, PartialEq)]
pub struct PromptInputLabels {
    /// Shown while the prompt is empty, "Ask the agent to do something…" by default.
    pub placeholder: SharedString,
    /// Names the text field for assistive technology, "Prompt" by default.
    pub label: SharedString,
    /// Tooltip and name of the plus that opens the add menu, "Add to prompt" by default.
    pub add_to_prompt: SharedString,
    /// On the button of the model menu while no model is selected, "Choose model" by default.
    pub choose_model: SharedString,
    /// Tooltip and name of the send button, "Send prompt" by default.
    pub send: SharedString,
    /// Tooltip and name of the button that replaces send while [`loading`](PromptInput::loading),
    /// "Stop generating" by default.
    pub stop: SharedString,
    /// Names the list of slash commands for assistive technology, "Commands" by default.
    pub commands: SharedString,
}

impl Default for PromptInputLabels {
    fn default() -> Self {
        Self {
            placeholder: "Ask the agent to do something…".into(),
            label: "Prompt".into(),
            add_to_prompt: "Add to prompt".into(),
            choose_model: "Choose model".into(),
            send: "Send prompt".into(),
            stop: "Stop generating".into(),
            commands: "Commands".into(),
        }
    }
}

/// Where a prompt to an agent is written. It grows with its text, sends on Enter and breaks the
/// line on Shift+Enter, and can have a menu of things to add, one of models, and slash commands.
///
/// `Styled` applies to the box.
///
/// ```
/// # use beui::{prelude::*, prompt_input::*};
/// # let answering = false;
/// PromptInput::new("prompt")
///     .actions([PromptAction::new("file", "Attach file").icon(lucide::PAPERCLIP)])
///     .models([PromptModel::new("fast", "Fast"), PromptModel::new("smart", "Smart")])
///     .loading(answering)
///     .on_submit(|prompt, model, _, _| println!("{model:?}: {prompt}"))
///     .on_stop(|_, _| println!("stop"));
/// ```
///
/// It keeps its text itself and empties it when that is sent. To read or change the text at any
/// time, or to focus the input from code, keep a [`Field`] and hand it over with
/// [`field`](Self::field):
///
/// ```
/// # use beui::{field::Field, prelude::*, prompt_input::PromptInput};
/// # struct Chat { prompt: gpui::Entity<Field> }
/// # impl Chat {
/// fn new(window: &mut Window, cx: &mut gpui::Context<Self>) -> Self {
///     Self { prompt: cx.new(|cx| Field::new(window, cx)) }
/// }
/// fn suggest(&self, prompt: &str, cx: &mut App) {
///     self.prompt.update(cx, |field, cx| field.set_text(prompt, cx));
/// }
/// fn composer(&self) -> PromptInput {
///     PromptInput::new("prompt").field(&self.prompt)
/// }
/// # }
/// ```
#[derive(IntoElement)]
pub struct PromptInput {
    id: ElementId,
    text: Watched,
    models: Vec<PromptModel>,
    model: Option<SharedString>,
    default_model: Option<SharedString>,
    on_model_change: Option<OnValue>,
    actions: Vec<PromptAction>,
    on_action: Option<OnValue>,
    commands: Vec<PromptCommand>,
    on_command: Option<OnValue>,
    on_submit: Option<OnSubmit>,
    loading: bool,
    on_stop: Option<OnStop>,
    on_attach: Option<OnAttach>,
    min_rows: usize,
    max_rows: usize,
    leading_action: Option<AnyElement>,
    labels: PromptInputLabels,
    disabled: bool,
    style: StyleRefinement,
}

impl PromptInput {
    /// `id` is unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            text: Watched::default(),
            models: Vec::new(),
            model: None,
            default_model: None,
            on_model_change: None,
            actions: Vec::new(),
            on_action: None,
            commands: Vec::new(),
            on_command: None,
            on_submit: None,
            loading: false,
            on_stop: None,
            on_attach: None,
            min_rows: 2,
            max_rows: 8,
            leading_action: None,
            labels: PromptInputLabels::default(),
            disabled: false,
            style: StyleRefinement::default(),
        }
    }

    /// Shows and edits this field instead of one of its own. It becomes
    /// [`multiline`](Field::multiline), and its placeholder is that of the [`labels`](Self::labels).
    pub fn field(mut self, field: &Entity<Field>) -> Self {
        self.text.field = Some(field.clone());
        self
    }

    /// The text, for controlled use: it changes only when this does, also when it is sent.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.text.value = Some(value.into());
        self
    }

    /// The text to start with when it isn't controlled. A [`field`](Self::field) has its own.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.text.default_value = value.into();
        self
    }

    /// Called with the new text on every edit, but not when sending empties it.
    pub fn on_change(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        let handler: OnText = Rc::new(handler);
        self.text.on_change = Some(handler);
        self
    }

    /// The choices of the model menu, which only shows when there are any. Replaces the ones from
    /// before.
    pub fn models(mut self, models: impl IntoIterator<Item = PromptModel>) -> Self {
        self.models = models.into_iter().collect();
        self
    }

    /// The selected model's value, for controlled use.
    pub fn model(mut self, model: impl Into<SharedString>) -> Self {
        self.model = Some(model.into());
        self
    }

    /// The model selected at first when it isn't controlled. Otherwise that is the first one.
    pub fn default_model(mut self, model: impl Into<SharedString>) -> Self {
        self.default_model = Some(model.into());
        self
    }

    /// Called with the model's value when one is picked.
    pub fn on_model_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_model_change = Some(Rc::new(handler));
        self
    }

    /// Adds one row to the add menu, which only shows when there are any.
    pub fn action(self, action: PromptAction) -> Self {
        self.actions([action])
    }

    /// Adds rows to the add menu, which only shows when there are any.
    pub fn actions(mut self, actions: impl IntoIterator<Item = PromptAction>) -> Self {
        self.actions.extend(actions);
        self
    }

    /// Called with the action's value when one is chosen from the add menu.
    pub fn on_action(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_action = Some(Rc::new(handler));
        self
    }

    /// Adds one command to those that are listed while a word that starts with a slash is typed.
    pub fn command(self, command: PromptCommand) -> Self {
        self.commands([command])
    }

    /// Adds commands, which are listed above the input while a word that starts with a slash is
    /// typed.
    pub fn commands(mut self, commands: impl IntoIterator<Item = PromptCommand>) -> Self {
        self.commands.extend(commands);
        self
    }

    /// Called with the command's value when one is picked, after it was written into the prompt.
    pub fn on_command(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_command = Some(Rc::new(handler));
        self
    }

    /// Called with the trimmed prompt and the selected model on Enter or the send button. The
    /// text is empty by then, unless it is controlled. [`Field::set_text`] in the handler puts
    /// something else there.
    pub fn on_submit(
        mut self,
        handler: impl Fn(&str, Option<&SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_submit = Some(Rc::new(handler));
        self
    }

    /// Shows a stop button in place of send, and sends nothing meanwhile. The button is off without
    /// an [`on_stop`](Self::on_stop), and so are the menus.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Called when the stop button is pressed, which only shows while [`loading`](Self::loading).
    pub fn on_stop(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_stop = Some(Rc::new(handler));
        self
    }

    /// Called with files that are dropped on the input, and with files and pictures pasted into
    /// it. Show what is attached with [`leading_action`](Self::leading_action) or around the
    /// input.
    pub fn on_attach(
        mut self,
        handler: impl Fn(&[PromptAttachment], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_attach = Some(Rc::new(handler));
        self
    }

    /// The height of the empty input in lines, 2 by default.
    pub fn min_rows(mut self, rows: usize) -> Self {
        self.min_rows = rows;
        self
    }

    /// How many lines the input grows to before it scrolls, 8 by default.
    pub fn max_rows(mut self, rows: usize) -> Self {
        self.max_rows = rows;
        self
    }

    /// More controls, between the add menu and the model menu.
    pub fn leading_action(mut self, action: impl IntoElement) -> Self {
        self.leading_action = Some(action.into_any_element());
        self
    }

    /// Shown while the prompt is empty, "Ask the agent to do something…" by default. Set it after
    /// [`labels`](Self::labels), which replaces it.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.labels.placeholder = placeholder.into();
        self
    }

    /// The input's texts in another language, with the placeholder. English by default.
    pub fn labels(mut self, labels: PromptInputLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Fades the input, and takes no text and no files. Its own menus and buttons are off.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Styled for PromptInput {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Sends the prompt, from Enter or the button.
#[derive(Clone)]
struct Submit {
    field: Entity<Field>,
    model: Option<SharedString>,
    on_submit: Option<OnSubmit>,
    blocked: bool,
    controlled: bool,
}

impl Submit {
    fn run(&self, window: &mut Window, cx: &mut App) {
        let prompt = self.field.read(cx).text().trim().to_string();
        if self.blocked || prompt.is_empty() {
            return;
        }
        if !self.controlled {
            self.field.update(cx, |field, cx| field.set_text("", cx));
        }
        self.field.focus_handle(cx).focus(window, cx);
        if let Some(on_submit) = &self.on_submit {
            on_submit(&prompt, self.model.as_ref(), window, cx);
        }
    }
}

impl RenderOnce for PromptInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id;
        let locked = self.disabled || self.loading;
        let on_attach = self.on_attach.filter(|_| !self.disabled);
        window.with_id(id.clone(), |window| {
            let controlled = self.text.value.is_some();
            let state = self.text.field(window, cx);
            state.update(cx, |field, cx| {
                field.set_multiline(cx);
                field.set_disabled(self.disabled, cx);
                field.set_placeholder(self.labels.placeholder.clone(), cx);
            });
            let first = self.models.first().map(|model| model.value.clone());
            let own_model =
                window.use_keyed_state("model", cx, |_, _| self.default_model.clone().or(first));
            let model = self.model.clone().or_else(|| own_model.read(cx).clone());
            let actions_open = window.use_keyed_state("actions-open", cx, |_, _| false);
            let models_open = window.use_keyed_state("models-open", cx, |_, _| false);
            let submit = Submit {
                field: state.clone(),
                model: model.clone(),
                on_submit: self.on_submit.clone(),
                blocked: locked,
                controlled,
            };
            let slash = Slash {
                commands: self.commands.into(),
                field: state.clone(),
                state: window.use_keyed_state("slash", cx, |_, _| Default::default()),
                on_command: self.on_command.clone(),
                disabled: self.disabled,
            };

            // The menus' panels hold the focus while they are open, and aren't in beUI's form.
            let within = window.use_keyed_state("within", cx, |_, cx| cx.focus_handle());
            let within: FocusHandle = within.read(cx).clone();
            let menu_open = *actions_open.read(cx) || *models_open.read(cx);
            let border = if within.contains_focused(window, cx) && !menu_open {
                alpha(theme.foreground, 0.25)
            } else {
                alpha(theme.border, 0.8)
            };
            let border = animated("border", border, Transition::CSS, window, cx);

            let commands = slash.list(self.labels.commands.clone(), window, cx);
            let prompt = prompt(
                &state,
                (self.min_rows, self.max_rows),
                self.labels.label.clone(),
                window,
                cx,
            );
            let keys = (slash, submit.clone(), on_attach.clone());
            let prompt = div()
                .child(prompt)
                .capture_key_down(move |event, window, cx| {
                    let (slash, submit, on_attach) = &keys;
                    if key(event, slash, submit, on_attach.as_ref(), window, cx) {
                        cx.stop_propagation();
                    }
                });

            let add = (!self.actions.is_empty()).then(|| {
                let label = self.labels.add_to_prompt.clone();
                controls::add_menu(
                    &self.actions,
                    self.on_action,
                    actions_open,
                    label,
                    locked,
                    cx,
                )
            });
            let picker = (!self.models.is_empty()).then(|| {
                let own = self.model.is_none().then_some(own_model);
                controls::ModelMenu {
                    models: self.models,
                    selected: model,
                    own,
                    on_change: self.on_model_change,
                    open: models_open,
                    placeholder: self.labels.choose_model.clone(),
                    disabled: locked,
                }
                .element(window, cx)
            });
            let send = controls::Send {
                ready: !locked && !state.read(cx).text().trim().is_empty(),
                loading: self.loading,
                submit,
                on_stop: self.on_stop,
                label: if self.loading {
                    self.labels.stop
                } else {
                    self.labels.send
                },
            };
            let toolbar = div()
                .mt_1()
                .flex()
                .min_h_8()
                .items_center()
                .gap_1()
                .children(add)
                .children(self.leading_action)
                .children(picker)
                .child(send.element(window, cx));
            let mut root = div()
                .id(id)
                .role(Role::Form)
                .relative()
                .w_full()
                .rounded_3xl()
                .border_1()
                .border_color(border)
                .bg(theme.background)
                .p_2()
                .track_focus(&within)
                // A press between the controls takes the focus away, as on a page.
                .on_mouse_down(MouseButton::Left, |_, window, cx| {
                    if !window.default_prevented() {
                        window.blur(cx);
                        window.prevent_default();
                    }
                })
                .child(prompt)
                .child(toolbar)
                .children(commands);
            root.style().refine(&self.style);
            if let Some(on_attach) = on_attach {
                root = root.on_drop(move |paths: &ExternalPaths, window, cx| {
                    let files = paths.paths().iter().cloned().map(PromptAttachment::File);
                    on_attach(&files.collect::<Vec<_>>(), window, cx);
                });
            }
            effect(root).opacity(if self.disabled { 0.6 } else { 1. })
        })
    }
}

/// Handles a key before the field gets it, and says whether it used it.
fn key(
    event: &KeyDownEvent,
    slash: &Slash,
    submit: &Submit,
    on_attach: Option<&OnAttach>,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let field = &submit.field;
    let composing = field.update(cx, |field, cx| {
        field.marked_text_range(window, cx).is_some()
    });
    let keys = event.keystroke.modifiers;
    let key = event.keystroke.key.as_str();
    if composing {
        // It confirms the word that an input method is writing, and does nothing else.
        return key == "enter";
    }
    if slash.key(key, keys.shift, window, cx) {
        return true;
    }
    match key {
        "enter" if !keys.shift => {
            submit.run(window, cx);
            true
        }
        "v" if keys.secondary(cx) => on_attach.is_some_and(|on_attach| {
            let pasted = pasted(cx);
            let any = !pasted.is_empty();
            if any {
                on_attach(&pasted, window, cx);
            }
            any
        }),
        _ => false,
    }
}

/// What the clipboard has that isn't text.
fn pasted(cx: &App) -> Vec<PromptAttachment> {
    let Some(item) = cx.read_from_clipboard() else {
        return Vec::new();
    };
    // Office apps put a picture of what was copied beside the text.
    let written = item.text().is_some_and(|text| !text.is_empty());
    let mut attachments = Vec::new();
    for entry in item.into_entries() {
        match entry {
            ClipboardEntry::ExternalPaths(paths) => {
                attachments.extend(paths.0.into_iter().map(PromptAttachment::File));
            }
            ClipboardEntry::Image(image) if !written => {
                attachments.push(PromptAttachment::Image(image));
            }
            _ => {}
        }
    }
    attachments
}

/// The text, which scrolls once it has more than `max` lines.
fn prompt(
    state: &Entity<Field>,
    (min, max): (usize, usize),
    label: SharedString,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let scroll = window.use_keyed_state("scroll", cx, |_, _| ScrollHandle::new());
    let scroll = scroll.read(cx).clone();
    let clicked = state.clone();
    div().relative().child(
        div()
            .id("prompt")
            .min_h(px(LINE * min as f32))
            .max_h(px(LINE * max.max(min) as f32))
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .cursor_text()
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                // The field itself is only as large as its text.
                if window.default_prevented() {
                    return;
                }
                window.prevent_default();
                clicked.update(cx, |field, cx| field.press(event, window, cx));
            })
            .child(
                // beUI's height leaves the space above the text out.
                div()
                    .mb(px(-TOP))
                    .px_2()
                    .pt(px(TOP))
                    .type_px(14., LINE)
                    .text_color(theme.foreground)
                    .child(
                        field(state)
                            .aria_label(label)
                            .keep_caret_in_view(&scroll)
                            .placeholder_color(alpha(theme.muted_foreground, 0.55)),
                    ),
            ),
    )
}
