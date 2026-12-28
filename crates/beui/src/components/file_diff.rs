//! What an agent changed in a file.

#[cfg(test)]
mod tests;

pub use crate::shared::agent::CodeLanguage;

use crate::{
    Transform,
    interaction::focus_visible,
    motion::{SPRING_PRESS, SPRING_SWAP},
    palette,
    prelude::*,
    shared::agent::{
        CodeLine, CodeRows, Disclosure, OnCopy, Openness, Toggle, copy_state, finished,
        highlight_some, icon_swap, spinner,
    },
    tooltip::Tooltip,
};
use gpui::{Role, ScrollHandle, accesskit::Live};
use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

/// Whether a [`FileDiff`] still gets lines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FileDiffStatus {
    /// Lines are still arriving. The diff scrolls along with them, and a spinner turns in its
    /// header.
    #[default]
    Streaming,
    /// All lines are there. A check replaces the spinner, and a diff that was streaming folds by
    /// default.
    Complete,
}

/// What a change did to a line, which decides its sign and its tint.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FileDiffLineKind {
    /// Has a + and a green tint, and counts as an addition in the header.
    Added,
    /// Has a − and a red tint, and counts as a deletion in the header.
    Removed,
    /// An unchanged line around the changes, without a sign or a tint.
    #[default]
    Context,
}

use FileDiffLineKind as Kind;

/// One line of a [`FileDiff`].
#[derive(Clone, Debug, PartialEq)]
pub struct FileDiffLine {
    id: SharedString,
    kind: Kind,
    old_line: Option<usize>,
    new_line: Option<usize>,
    content: SharedString,
}

impl FileDiffLine {
    /// An unchanged line. `id` must be unique in the diff and stay the same while lines are added.
    /// `content` is the code without a + or − in front.
    pub fn new(id: impl Into<SharedString>, content: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            kind: Kind::Context,
            old_line: None,
            new_line: None,
            content: content.into(),
        }
    }

    /// An added line, with a + and a green tint. Arguments as in [`new`](Self::new).
    pub fn added(id: impl Into<SharedString>, content: impl Into<SharedString>) -> Self {
        Self::new(id, content).kind(Kind::Added)
    }

    /// A removed line, with a − and a red tint. Arguments as in [`new`](Self::new).
    pub fn removed(id: impl Into<SharedString>, content: impl Into<SharedString>) -> Self {
        Self::new(id, content).kind(Kind::Removed)
    }

    /// Whether the line was added, removed or left alone, [`FileDiffLineKind::Context`] by default.
    pub fn kind(mut self, kind: FileDiffLineKind) -> Self {
        self.kind = kind;
        self
    }

    /// Its number in the old file, for the first column, which is empty without it.
    pub fn old_line(mut self, number: usize) -> Self {
        self.old_line = Some(number);
        self
    }

    /// Its number in the new file, for the second column, which is empty without it.
    pub fn new_line(mut self, number: usize) -> Self {
        self.new_line = Some(number);
        self
    }
}

/// The diff's own texts, for translation.
#[derive(Clone, Debug, PartialEq)]
pub struct FileDiffLabels {
    /// Read out after the file's name by screen readers while lines arrive, "Applying changes" by
    /// default.
    pub applying: SharedString,
    /// Read out after the file's name by screen readers once all lines are there, "Changes applied"
    /// by default.
    pub applied: SharedString,
    /// Name of the lines for screen readers, "File changes" by default.
    pub changes: SharedString,
    /// Tooltip and name of the copy button, "Copy diff" by default.
    pub copy: SharedString,
    /// Tooltip and name of the copy button for a moment after it was pressed, "Copied" by default.
    pub copied: SharedString,
}

impl Default for FileDiffLabels {
    fn default() -> Self {
        Self {
            applying: "Applying changes".into(),
            applied: "Changes applied".into(),
            changes: "File changes".into(),
            copy: "Copy diff".into(),
            copied: "Copied".into(),
        }
    }
}

/// The changes to one file, with syntax colors, under a row that counts them and folds them away.
///
/// While it is [`Streaming`](FileDiffStatus::Streaming) it scrolls along with new lines. It opens
/// when streaming starts and folds once it is complete.
///
/// ```
/// # use beui::file_diff::{FileDiff, FileDiffLine, FileDiffStatus};
/// FileDiff::new("runner", "src/runner.ts")
///     .status(FileDiffStatus::Complete)
///     .lines([
///         FileDiffLine::removed("1", "return execute(task);").old_line(19),
///         FileDiffLine::added("2", "return await execute(task);").new_line(19),
///     ]);
/// ```
#[derive(IntoElement)]
pub struct FileDiff {
    id: ElementId,
    file: SharedString,
    lines: Vec<FileDiffLine>,
    status: FileDiffStatus,
    openness: Openness,
    collapse_on_complete: bool,
    max_height: f32,
    language: CodeLanguage,
    copy_text: Option<SharedString>,
    on_copy: Option<OnCopy>,
    labels: FileDiffLabels,
    style: StyleRefinement,
}

impl FileDiff {
    /// `id` is unique among its siblings: whether the diff is open and its scroll position are kept
    /// under it. `file` is the name or path to show.
    pub fn new(id: impl Into<ElementId>, file: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            file: file.into(),
            lines: Vec::new(),
            status: FileDiffStatus::default(),
            openness: Openness {
                default_open: true,
                ..Openness::default()
            },
            collapse_on_complete: true,
            max_height: 220.,
            language: CodeLanguage::Typescript,
            copy_text: None,
            on_copy: None,
            labels: FileDiffLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Adds a line at the bottom.
    pub fn line(self, line: FileDiffLine) -> Self {
        self.lines([line])
    }

    /// Adds lines at the bottom, after those there are.
    pub fn lines(mut self, lines: impl IntoIterator<Item = FileDiffLine>) -> Self {
        self.lines.extend(lines);
        self
    }

    /// [`FileDiffStatus::Streaming`] by default: a finished diff keeps its spinner until this is
    /// [`FileDiffStatus::Complete`].
    pub fn status(mut self, status: FileDiffStatus) -> Self {
        self.status = status;
        self
    }

    /// Makes it controlled: the lines show exactly while this is `true`. Streaming and completing
    /// then only ask through [`on_open_change`](Self::on_open_change).
    pub fn open(mut self, open: bool) -> Self {
        self.openness.open = Some(open);
        self
    }

    /// Whether the lines show at first when the diff keeps that state itself. They do by default.
    pub fn default_open(mut self, open: bool) -> Self {
        self.openness.default_open = open;
        self
    }

    /// Called when the lines show or fold, or ask to when controlled.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.openness.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Whether it folds when it is complete. It does by default.
    pub fn collapse_on_complete(mut self, collapse: bool) -> Self {
        self.collapse_on_complete = collapse;
        self
    }

    /// How tall the lines get before they scroll, in pixels. 220 by default.
    pub fn max_height(mut self, height: impl Into<Pixels>) -> Self {
        self.max_height = f32::from(height.into()).max(0.);
        self
    }

    /// The language that the lines are colored as, [`CodeLanguage::Typescript`] by default.
    pub fn language(mut self, language: CodeLanguage) -> Self {
        self.language = language;
        self
    }

    /// Shows a copy button, while the pointer is over the lines, that puts this on the clipboard.
    pub fn copy_text(mut self, text: impl Into<SharedString>) -> Self {
        self.copy_text = Some(text.into());
        self
    }

    /// Runs when the copy button is pressed, and nothing is copied then. It shows the button also
    /// without a [`copy_text`](Self::copy_text).
    pub fn on_copy(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_copy = Some(Rc::new(handler));
        self
    }

    /// Replaces the diff's own texts, which are in English by default.
    pub fn labels(mut self, labels: FileDiffLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for FileDiff {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for FileDiff {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let collapse = self.collapse_on_complete;
            let toggle = std::mem::take(&mut self.openness).follow(
                &self.status,
                self.status,
                |_, now| match now {
                    FileDiffStatus::Streaming => Some(true),
                    FileDiffStatus::Complete => collapse.then_some(false),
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
                    .region(self.labels.changes.clone())
                    .child(div().pl_6().pt_1p5().child(panel)),
            )
        })
    }
}

const GREEN: [gpui::Rgba; 3] = [
    palette::EMERALD_500,
    palette::EMERALD_600,
    palette::EMERALD_400,
];
const RED: [gpui::Rgba; 3] = [palette::ROSE_500, palette::ROSE_600, palette::ROSE_400];

fn ink([_, light, dark]: [gpui::Rgba; 3], cx: &App) -> gpui::Rgba {
    if cx.theme().dark { dark } else { light }
}

const BLOCKS: usize = 5;

/// How many of the blocks stand for additions.
fn added_blocks(additions: usize, deletions: usize) -> usize {
    let share = additions as f32 / (additions + deletions).max(1) as f32;
    (share * BLOCKS as f32).round() as usize
}

impl FileDiff {
    fn trigger(
        &self,
        toggle: &Toggle,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let count = |kind| self.lines.iter().filter(|line| line.kind == kind).count();
        let (additions, deletions) = (count(Kind::Added), count(Kind::Removed));
        let (status, status_label) = match self.status {
            FileDiffStatus::Streaming => ("applying", &self.labels.applying),
            FileDiffStatus::Complete => ("applied", &self.labels.applied),
        };
        let mut name = self.file.to_string();
        let mut counts = div().flex().flex_none().items_center().gap_2();
        for (sign, number, colors) in [("+", additions, GREEN), ("−", deletions, RED)] {
            if number > 0 {
                let words = format!("{sign}{number}");
                name = format!("{name} {words}");
                counts = counts.child(
                    div()
                        .mono()
                        .type_xs()
                        .text_color(ink(colors, cx))
                        .child(text(words).tabular().nowrap()),
                );
            }
        }
        // Five blocks split between additions and deletions, so that the shape of the change reads
        // at a glance.
        if additions + deletions > 0 {
            let added = added_blocks(additions, deletions);
            let fade = Transition::css(0.2, Ease::TAILWIND);
            counts = counts.child(div().flex().flex_none().gap_0p5().children((0..BLOCKS).map(
                |i| {
                    let [color, ..] = if i < added { GREEN } else { RED };
                    let color = animated(("block", i), Hsla::from(color), fade, window, cx);
                    div().size_1p5().rounded(px(2.)).bg(color)
                },
            )));
        }
        let icon = icon_swap("status", status, window, cx, |key, window, cx| match key {
            "applying" => spinner(14., window, cx).into_any_element(),
            _ => lucide::CHECK.size_3p5().into_any_element(),
        });
        let pointer = pointer("trigger-pointer", window, cx);
        let color = if pointer.hovered {
            theme.muted_foreground
        } else {
            alpha(theme.muted_foreground, 0.45)
        };
        let color = animated("chevron-color", color, Transition::CSS, window, cx);
        let turn = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            SPRING_SWAP
        };
        let turned = if toggle.open { 180. } else { 0. };
        let turned = animated("chevron", turned, turn, window, cx);
        let focus = window.use_keyed_state("trigger-focus", cx, |_, cx| {
            cx.focus_handle().tab_stop(true)
        });
        let focus = focus.read(cx).clone();
        let ringed = focus_visible("trigger-ring", &focus, window, cx);
        let toggle = toggle.clone();
        pointer
            .track(div().id("trigger"))
            .track_focus(&focus)
            .role(Role::Button)
            .aria_label(format!("{name} {status_label}"))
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
                lucide::FILE_CODE_CORNER
                    .size_4()
                    .text_color(theme.muted_foreground),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .mono()
                    .type_xs()
                    .text_color(alpha(theme.foreground, 0.8))
                    .child(text(self.file.clone()).truncate()),
            )
            .child(counts)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size_4()
                    .text_color(alpha(theme.muted_foreground, 0.6))
                    .child(icon),
            )
            .child(
                lucide::CHEVRON_DOWN
                    .size_3p5()
                    .rotate(turned)
                    .text_color(color),
            )
    }

    fn panel(
        &mut self,
        toggle: &Toggle,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let (pointer, button) = window.with_id(("opened", toggle.opened), |window| {
            let pointer = pointer("panel-pointer", window, cx);
            #[cfg(test)]
            tests::HOVERED.set(pointer.hovered);
            let button = (self.copy_text.is_some() || self.on_copy.is_some())
                .then(|| self.copy_button(pointer.hovered, window, cx));
            (pointer, button)
        });
        let viewport = self.viewport(toggle.open, window, cx);
        let panel = pointer
            .track(div().id(("panel", toggle.opened)))
            .relative()
            .bg(alpha(theme.muted, 0.8))
            .child(viewport)
            .children(button);
        effect(panel).rounded(px(12.)).clip()
    }

    fn viewport(
        &mut self,
        open: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let Code {
            lines,
            highlighted,
            version,
            arriving,
        } = code(std::mem::take(&mut self.lines), self.language, window, cx);

        let viewport = window.use_keyed_state("viewport", cx, |_, _| Viewport::default());
        let height = lines.len() as f32 * LINE;
        let end = (height - self.max_height).max(0.);
        let streaming = open && self.status == FileDiffStatus::Streaming;
        let seen = (version, open);
        let (scroll, following) = viewport.update(cx, |viewport, _| {
            let from = f32::from(-viewport.scroll.offset().y);
            if streaming && viewport.seen != seen && from != end {
                viewport.turn += 1;
                viewport.follow = Some(from);
            }
            viewport.seen = seen;
            let following = viewport.follow.map(|from| (viewport.turn, from));
            (viewport.scroll.clone(), following)
        });
        if let Some((turn, from)) = following {
            let glide = if motion::reduced_motion(cx) {
                Transition::NONE
            } else {
                follow_transition(end - from)
            };
            let at = animated_from(("follow", turn), from, end, glide, window, cx);
            scroll.set_offset(point(scroll.offset().x, px(-at)));
            if at == end {
                // From here on the reader can scroll away, until the next line.
                viewport.update(cx, |viewport, _| viewport.follow = None);
            }
        }
        #[cfg(test)]
        tests::SCROLL.set(Some(scroll.clone()));
        let theme = *cx.theme();
        // Tints are as wide as the viewport, and don't grow with longer code.
        let width = f32::from(scroll.bounds().size.width);
        let numbers = number_width(&lines, window);
        let row = move |index: usize, code: AnyElement, cx: &App| {
            let line = &lines[index];
            let colors = match line.kind {
                Kind::Added => Some(GREEN),
                Kind::Removed => Some(RED),
                Kind::Context => None,
            };
            let number = |number: Option<usize>| {
                div()
                    .flex_none()
                    .w(px(numbers))
                    .pr_2()
                    // Four digits are a little wider than their room, and browsers let the end of
                    // text stick out.
                    .map(|this| match number {
                        Some(1000..) if numbers == NUMBERS => this.text_left(),
                        _ => this.text_right(),
                    })
                    .text_color(alpha(theme.muted_foreground, 0.4))
                    .children(number.map(|number| text(number.to_string()).tabular().nowrap()))
            };
            let sign = match line.kind {
                Kind::Added => "+",
                Kind::Removed => "−",
                Kind::Context => "",
            };
            div()
                .id(("line", index))
                .role(Role::Label)
                .aria_value(format!("{sign}{}", line.content))
                .relative()
                .flex()
                .flex_none()
                .h(px(LINE))
                .opacity(arriving.get(&line.id).copied().unwrap_or(1.))
                .when_some(colors, |this, [color, ..]| {
                    this.child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .h_full()
                            .map(|this| {
                                if width > 0. {
                                    this.w(px(width))
                                } else {
                                    this.w_full()
                                }
                            })
                            .bg(alpha(color, 0.1))
                            .child(div().h_full().w(px(2.)).bg(color)),
                    )
                })
                .child(number(line.old_line))
                .child(number(line.new_line))
                .child(
                    div()
                        .flex_none()
                        .w_4()
                        .text_center()
                        .when_some(colors, |this, colors| this.text_color(ink(colors, cx)))
                        .child(text(sign)),
                )
                .child(div().flex_none().px_1p5().child(code))
                .into_any_element()
        };
        div()
            .id("viewport")
            .when(streaming, |this| {
                this.role(Role::Log).aria(|node| {
                    node.set_busy();
                    node.set_live(Live::Polite);
                })
            })
            .track_scroll(&scroll)
            .overflow_scroll()
            .max_h(px(self.max_height))
            .child(CodeRows::new("rows", highlighted).row(2. * numbers + SIGN, row))
    }

    /// Floats in the corner instead of taking a row of its own.
    fn copy_button(
        &self,
        hovered: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        window.with_id("copy", |window| {
            let state = copy_state(window, cx);
            let focus =
                window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true));
            let focus = focus.read(cx).clone();
            let shown = hovered || state.copied || focus.is_focused(window);
            let opacity = if shown { 1. } else { 0. };
            let opacity = animated("opacity", opacity, Transition::CSS, window, cx);
            let pointer = pointer("pointer", window, cx);
            let color = if pointer.hovered {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let color = animated("color", color, Transition::CSS, window, cx);
            let pressed = pointer.pressed && !motion::reduced_motion(cx);
            let scale = if pressed { 0.95 } else { 1. };
            let scale = animated("scale", scale, SPRING_PRESS, window, cx);
            let ringed = focus_visible("ring", &focus, window, cx);
            let label = if state.copied {
                self.labels.copied.clone()
            } else {
                self.labels.copy.clone()
            };
            let icon = state.icon("icon", window, cx);
            let (copy_text, on_copy) = (self.copy_text.clone(), self.on_copy.clone());
            let button = pointer
                .track(div().id("button"))
                .track_focus(&focus)
                .role(Role::Button)
                .aria_label(label.clone())
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .size_7()
                .rounded_full()
                .border_1()
                .border_color(theme.border)
                .bg(theme.background)
                .text_color(color)
                .cursor_pointer()
                .on_click(move |_, window, cx| {
                    state.copy(copy_text.as_ref(), on_copy.as_ref(), window, cx)
                })
                .when(ringed, |this| {
                    this.child(box_shadow(px(14.), [ring(2., theme.ring)]).border(1.))
                })
                .child(icon);
            let button = effect(button).transform(Transform::new().scale(scale));
            let tooltip = Tooltip::new("tip").label(label).child(button);
            div()
                .absolute()
                .top_1p5()
                .right_1p5()
                // Where effects aren't available, one that hides its child also keeps Tab from it.
                .child(effect(div().child(tooltip)).opacity(opacity.max(0.001)))
        })
    }
}

/// The height of a line.
const LINE: f32 = 20.;
/// The width of each column of line numbers, for up to four digits.
const NUMBERS: f32 = 36.;
/// The sign's column and the space around the code.
const SIGN: f32 = 28.;

/// beUI's columns don't grow, so that longer numbers run into each other.
fn number_width(lines: &[FileDiffLine], window: &Window) -> f32 {
    let numbers = lines.iter().flat_map(|line| [line.old_line, line.new_line]);
    let digits = numbers.flatten().max().unwrap_or(0).max(1).ilog10() + 1;
    if digits <= 4 {
        return NUMBERS;
    }
    let texts = window.text_system();
    let font = texts.resolve_font(&gpui::font(crate::font::MONO));
    let digit = texts.em_advance(font, px(12.)).map_or(7.2, f32::from);
    (digits as f32 * digit + 8.).ceil()
}

/// Chrome's smooth scrolling: farther takes longer.
fn follow_transition(distance: f32) -> Transition {
    Transition::tween(distance.abs().sqrt() / 60., Ease::CSS_IN_OUT)
}

#[derive(Default)]
struct Viewport {
    scroll: ScrollHandle,
    /// While it goes after new lines, where it was when it started.
    follow: Option<f32>,
    /// Counts those times.
    turn: usize,
    /// Which lines the last render had, and whether they showed.
    seen: (usize, bool),
}

/// A streamed line settles quickly: lines can arrive many times a second.
const LINE_IN: f32 = 0.18;

/// The lines, and what was made of them when they last changed.
struct Seen {
    lines: Rc<Vec<FileDiffLine>>,
    language: CodeLanguage,
    code: String,
    highlighted: Rc<Vec<CodeLine>>,
    /// Counts the changes.
    version: usize,
    /// When the lines that still fade in came.
    since: HashMap<SharedString, f64>,
}

impl Seen {
    fn new(lines: Vec<FileDiffLine>, language: CodeLanguage, now: f64) -> Self {
        let code = lines.iter().map(|line| line.content.replace('\n', " "));
        let code = code.collect::<Vec<_>>().join("\n");
        Self {
            // No lines at all are still an empty one to split.
            highlighted: if lines.is_empty() {
                Rc::default()
            } else {
                highlight_some(&code, language, now)
            },
            lines: Rc::new(lines),
            language,
            code,
            version: 0,
            since: HashMap::new(),
        }
    }

    /// Takes the lines of a render, which are the same as last time but for a few.
    fn update(&mut self, lines: Vec<FileDiffLine>, language: CodeLanguage, now: f64) {
        if *self.lines != lines || self.language != language {
            // It lets go of the old lines first, which are then not copied.
            self.highlighted = Rc::default();
            let mut next = Self::new(lines, language, now);
            let known: HashSet<_> = self.lines.iter().map(|line| &line.id).collect();
            let new = next.lines.iter().filter(|line| !known.contains(&line.id));
            next.since = std::mem::take(&mut self.since);
            next.since.extend(new.map(|line| (line.id.clone(), now)));
            next.version = self.version + 1;
            *self = next;
        } else if !finished(&self.highlighted) {
            self.highlighted = highlight_some(&self.code, language, now);
        }
        self.since
            .retain(|_, since| now - *since < f64::from(LINE_IN));
    }
}

struct Code {
    lines: Rc<Vec<FileDiffLine>>,
    highlighted: Rc<Vec<CodeLine>>,
    version: usize,
    /// The opacity of each line that fades in. Those that were there from the start don't.
    arriving: HashMap<SharedString, f32>,
}

fn code(
    lines: Vec<FileDiffLine>,
    language: CodeLanguage,
    window: &mut Window,
    cx: &mut App,
) -> Code {
    let now = motion::now(cx);
    let mut lines = Some(lines);
    let seen = window.use_keyed_state("code", cx, |_, _| {
        Seen::new(lines.take().unwrap_or_default(), language, now)
    });
    let code = seen.update(cx, |seen, _| {
        if let Some(lines) = lines {
            seen.update(lines, language, now);
        }
        let opacity = |since: f64| Ease::OUT.at(((now - since) / f64::from(LINE_IN)) as f32);
        let arriving = seen.since.iter();
        let arriving = arriving.map(|(id, &since)| (id.clone(), opacity(since)));
        Code {
            lines: seen.lines.clone(),
            highlighted: seen.highlighted.clone(),
            version: seen.version,
            arriving: arriving.collect(),
        }
    });
    if !code.arriving.is_empty() || !finished(&code.highlighted) {
        window.request_animation_frame();
    }
    code
}
