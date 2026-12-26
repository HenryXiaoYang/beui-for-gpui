//! A block of code, which may still be being written.

#[cfg(test)]
mod tests;

pub use crate::shared::agent::CodeLanguage;

use crate::{
    action_swap::ActionSwapText,
    palette,
    prelude::*,
    shared::agent::{
        Action, CodeRows, OnCopy, copy_state, highlight, icon_swap, scroller, spinner,
    },
};
use gpui::{Role, accesskit::Live};
use std::{collections::HashSet, rc::Rc};

/// Whether the code is still being written. It changes the status in the header and whether the
/// block scrolls along.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CodeBlockStatus {
    /// Code is still arriving. The block follows it.
    Streaming,
    /// All of the code is there. The block stays where the reader scrolled it.
    #[default]
    Complete,
}

/// The words of a [`CodeBlock`].
#[derive(Clone, Debug)]
pub struct CodeBlockLabels {
    /// The status beside the spinner while code is streaming, "Writing" by default.
    pub writing: SharedString,
    /// The status beside the check once the code is complete, "Ready" by default.
    pub ready: SharedString,
    /// Name and tooltip of the copy button, "Copy code" by default.
    pub copy: SharedString,
    /// Name and tooltip of the copy button right after it was pressed, "Copied" by default.
    pub copied: SharedString,
}

impl Default for CodeBlockLabels {
    fn default() -> Self {
        Self {
            writing: "Writing".into(),
            ready: "Ready".into(),
            copy: "Copy code".into(),
            copied: "Copied".into(),
        }
    }
}

/// Code with syntax colors under a row with its file, language, status and a copy button.
///
/// While it is [`Streaming`](CodeBlockStatus::Streaming) it scrolls along with new lines. Only
/// the lines in view are laid out, so long code stays cheap.
///
/// ```
/// # use beui::code_block::{CodeBlock, CodeLanguage};
/// CodeBlock::new("summary", "let total = items.len();")
///     .language(CodeLanguage::Typescript)
///     .filename("summarize.ts")
///     .highlight_lines([1]);
/// ```
#[derive(IntoElement)]
pub struct CodeBlock {
    id: ElementId,
    code: SharedString,
    language: CodeLanguage,
    filename: Option<SharedString>,
    status: CodeBlockStatus,
    line_numbers: bool,
    highlighted: HashSet<usize>,
    max_height: f32,
    wrap: bool,
    copyable: bool,
    on_copy: Option<OnCopy>,
    labels: CodeBlockLabels,
    style: StyleRefinement,
}

impl CodeBlock {
    /// Shows `code` as finished TypeScript with line numbers and a copy button. Scrolling and
    /// copying are kept under `id`, so it must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>, code: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            code: code.into(),
            language: CodeLanguage::Typescript,
            filename: None,
            status: CodeBlockStatus::default(),
            line_numbers: true,
            highlighted: HashSet::new(),
            max_height: 280.,
            wrap: false,
            copyable: true,
            on_copy: None,
            labels: CodeBlockLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// What the code is colored as and called in the header, [`CodeLanguage::Typescript`] by
    /// default.
    pub fn language(mut self, language: CodeLanguage) -> Self {
        self.language = language;
        self
    }

    /// Shown at the start of the header, cut off with an ellipsis if it is too long. It doesn't
    /// pick the language.
    pub fn filename(mut self, filename: impl Into<SharedString>) -> Self {
        self.filename = Some(filename.into());
        self
    }

    /// Whether code is still arriving, [`CodeBlockStatus::Complete`] by default.
    pub fn status(mut self, status: CodeBlockStatus) -> Self {
        self.status = status;
        self
    }

    /// Whether lines are numbered. They are by default.
    pub fn show_line_numbers(mut self, show: bool) -> Self {
        self.line_numbers = show;
        self
    }

    /// A line to tint, counted from 1.
    pub fn highlight_line(self, line: usize) -> Self {
        self.highlight_lines([line])
    }

    /// Lines to tint, counted from 1.
    pub fn highlight_lines(mut self, lines: impl IntoIterator<Item = usize>) -> Self {
        self.highlighted.extend(lines);
        self
    }

    /// How tall the code gets before it scrolls, in pixels. 280 by default.
    pub fn max_height(mut self, height: impl Into<Pixels>) -> Self {
        self.max_height = f32::from(height.into()).max(0.);
        self
    }

    /// Wraps long lines instead of scrolling sideways.
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Whether there is a copy button. There is by default.
    pub fn copyable(mut self, copyable: bool) -> Self {
        self.copyable = copyable;
        self
    }

    /// Runs instead of copying when the copy button is pressed. The button then shows even with
    /// [`copyable(false)`](Self::copyable).
    pub fn on_copy(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_copy = Some(Rc::new(handler));
        self
    }

    /// Replaces the status texts and the names of the copy button, for translation.
    pub fn labels(mut self, labels: CodeBlockLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for CodeBlock {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CodeBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        window.with_id(self.id.clone(), |window| {
            let header = self.header(window, cx);
            let viewport = self.viewport(window, cx);
            let mut root = div()
                .id(self.id)
                .w_full()
                .bg(alpha(cx.theme().muted, 0.8))
                .type_sm();
            root.style().refine(&self.style);
            effect(root.child(header).child(viewport))
                .rounded(px(16.))
                .clip()
        })
    }
}

fn name(language: CodeLanguage) -> &'static str {
    match language {
        CodeLanguage::Bash => "BASH",
        CodeLanguage::Diff => "DIFF",
        CodeLanguage::Json => "JSON",
        CodeLanguage::Text => "TEXT",
        CodeLanguage::Tsx => "TSX",
        CodeLanguage::Typescript => "TYPESCRIPT",
    }
}

impl CodeBlock {
    fn header(&self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let (status, label, color) = match (self.status, theme.dark) {
            (CodeBlockStatus::Streaming, dark) => (
                "writing",
                self.labels.writing.clone(),
                if dark {
                    palette::BLUE_400
                } else {
                    palette::BLUE_600
                },
            ),
            (CodeBlockStatus::Complete, dark) => (
                "ready",
                self.labels.ready.clone(),
                if dark {
                    palette::EMERALD_400
                } else {
                    palette::EMERALD_600
                },
            ),
        };
        let icon = icon_swap(
            "status-icon",
            status,
            window,
            cx,
            |key, window, cx| match key {
                "writing" => spinner(12., window, cx).into_any_element(),
                _ => lucide::CHECK.size_3().into_any_element(),
            },
        );
        // `text-[11px]` keeps the line height ratio of `text-sm`.
        let small = |this: gpui::Div| this.type_px(11., 11. * 20. / 14.).medium();
        div()
            .flex()
            .h_10()
            .items_center()
            .gap_2p5()
            .px_3()
            .child(
                lucide::FILE_CODE_CORNER
                    .size_3p5()
                    .text_color(alpha(theme.muted_foreground, 0.7)),
            )
            .children(self.filename.clone().map(|filename| {
                div()
                    .min_w_0()
                    .mono()
                    .type_xs()
                    .text_color(alpha(theme.foreground, 0.8))
                    .child(text(filename).truncate().id("filename"))
            }))
            .child(
                small(div())
                    .text_color(alpha(theme.muted_foreground, 0.55))
                    .child(
                        text(name(self.language))
                            .tracking(crate::text::tracking::WIDE)
                            .nowrap()
                            .id("language"),
                    ),
            )
            .child(
                small(div())
                    .ml_auto()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap_1()
                    .text_color(color)
                    .child(icon)
                    .child(ActionSwapText::new("status", status, label).roll()),
            )
            .children(self.copy_button(window, cx))
    }

    fn copy_button(&self, window: &mut Window, cx: &mut App) -> Option<impl IntoElement + use<>> {
        if !self.copyable && self.on_copy.is_none() {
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
        let (code, on_copy) = (self.code.clone(), self.on_copy.clone());
        let hover = alpha(cx.theme().background, 0.7);
        Some(Action::new("copy", label).hover(hover).render(
            icon,
            move |window, cx| state.copy(Some(&code), on_copy.as_ref(), window, cx),
            window,
            cx,
        ))
    }

    fn viewport(&self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let streaming = self.status == CodeBlockStatus::Streaming;
        let scroller = scroller(streaming, window, cx);
        let (numbers, highlighted) = (self.line_numbers, self.highlighted.clone());
        // The number, and the padding on both sides of the code.
        let gutter = if numbers { NUMBER + 4. + 16. } else { 32. };
        let wrap = self.wrap;
        let row = move |index: usize, code: AnyElement, _: &App| {
            div()
                .relative()
                .flex()
                .when(highlighted.contains(&(index + 1)), |this| {
                    // A tint alone melts into the panel.
                    let edge = div().absolute().top_0().bottom_0().left_0().w(px(2.));
                    this.bg(alpha(palette::BLUE_500, 0.1))
                        .child(edge.bg(palette::BLUE_500))
                })
                .when(numbers, |this| {
                    let number = text((index + 1).to_string()).tabular().nowrap();
                    this.child(
                        div()
                            .flex_none()
                            .w(px(NUMBER))
                            .pr_3()
                            .text_right()
                            .text_color(alpha(theme.muted_foreground, 0.35))
                            .child(number),
                    )
                })
                .child(
                    div()
                        .pl(px(if numbers { 4. } else { 16. }))
                        .pr_4()
                        .map(|this| {
                            if wrap {
                                this.flex_1().min_w_0()
                            } else {
                                this.flex_none()
                            }
                        })
                        .child(code),
                )
                .into_any_element()
        };
        let lines = highlight(&self.code, self.language);
        let area = div()
            .id("viewport")
            .when(streaming, |this| {
                this.role(Role::Log).aria(|node| {
                    node.set_busy();
                    node.set_live(Live::Polite);
                })
            })
            .py_2()
            .text_color(alpha(theme.foreground, 0.85))
            .child(CodeRows::new("rows", lines).wrap(wrap).row(gutter, row));
        // The line on top is part of the height, and of the box that the focus ring goes around.
        let line = div().absolute().top_0().left_0().right_0().h(px(1.));
        scroller
            .wrap(area, (self.max_height - 1.).max(0.))
            .pt(px(1.))
            .child(line.bg(alpha(theme.foreground, 0.06)))
    }
}

/// How wide the column of line numbers is.
const NUMBER: f32 = 44.;
