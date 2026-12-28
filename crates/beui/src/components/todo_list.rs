//! Todo List.

use crate::{
    Transform,
    action_swap::ActionSwapText,
    aria::announcement,
    format::NumberFormat,
    in_sight::in_sight,
    interaction::focus_visible,
    motion::{SPRING_LAYOUT, SPRING_LAYOUT_FROM_REST, SPRING_SWAP},
    palette,
    prelude::*,
    shared::agent::{Openness, ResizeFrame, scroller, use_lasting_state},
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::Role;
use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

const CHECK: &str = "M7.5 12.25 10.5 15.25 16.75 8.75";
const CROSS: &str = "M8.5 8.5 15.5 15.5M15.5 8.5 8.5 15.5";
/// The status ring, from the top.
const RING: &str = "M12 3a9 9 0 1 1 0 18a9 9 0 1 1 0-18";
/// The same from the right, where an SVG circle starts, for dashes.
const CIRCLE: &str = "M21 12a9 9 0 1 1-18 0a9 9 0 1 1 18 0";
/// Every row is as high.
const ROW: f32 = 36.;

/// How far a task of a [`TodoList`] is, which its mark shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TodoItemStatus {
    /// Not started: a dashed ring.
    #[default]
    Pending,
    /// Under way: a ring that turns, or shows the [`progress`](TodoItem::progress).
    InProgress,
    /// Done: a check, and a line through the title.
    Completed,
    /// Given up: a cross. It doesn't count as completed, so a list with one never folds by itself.
    Cancelled,
}

/// A task of a [`TodoList`].
#[derive(Clone, Debug, PartialEq)]
pub struct TodoItem {
    id: SharedString,
    title: SharedString,
    status: TodoItemStatus,
    progress: Option<f32>,
    detail: Option<SharedString>,
}

impl TodoItem {
    /// `id` tells the task from the others when the list changes.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            status: TodoItemStatus::default(),
            progress: None,
            detail: None,
        }
    }

    /// How far the task is, [`TodoItemStatus::Pending`] by default.
    pub fn status(mut self, status: TodoItemStatus) -> Self {
        self.status = status;
        self
    }

    /// How far a task in progress has come, from 0 to 100. Without it part of a ring turns, and
    /// with another status it doesn't show.
    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = Some(progress);
        self
    }

    /// Muted text at the end of the row, such as a time or a count.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

/// The list's own texts, for translation.
#[derive(Clone, Debug, PartialEq)]
pub struct TodoListLabels {
    /// Heading of a list without a [`title`](TodoList::title), "To-dos" by default.
    pub title: SharedString,
    /// Name of the list for screen readers, "Agent task list" by default.
    pub label: SharedString,
    /// Read out with the heading, "{completed} of {total} tasks completed" by default.
    pub progress: SharedString,
    /// Shown while there are no tasks, "No tasks yet" by default.
    pub empty: SharedString,
    /// Read out before the title of a pending task, "Pending" by default.
    pub pending: SharedString,
    /// Read out before the title of a task under way, "In progress" by default.
    pub in_progress: SharedString,
    /// Read out before the title of a completed task, "Completed" by default.
    pub completed: SharedString,
    /// Read out before the title of a cancelled task, "Cancelled" by default.
    pub cancelled: SharedString,
}

impl Default for TodoListLabels {
    fn default() -> Self {
        Self {
            title: "To-dos".into(),
            label: "Agent task list".into(),
            progress: "{completed} of {total} tasks completed".into(),
            empty: "No tasks yet".into(),
            pending: "Pending".into(),
            in_progress: "In progress".into(),
            completed: "Completed".into(),
            cancelled: "Cancelled".into(),
        }
    }
}

impl TodoListLabels {
    fn status(&self, status: TodoItemStatus) -> &SharedString {
        match status {
            TodoItemStatus::Pending => &self.pending,
            TodoItemStatus::InProgress => &self.in_progress,
            TodoItemStatus::Completed => &self.completed,
            TodoItemStatus::Cancelled => &self.cancelled,
        }
    }

    /// What a task is for assistive technology.
    fn spoken(&self, item: &TodoItem) -> String {
        let detail = item.detail.as_ref().map(|detail| format!(" {detail}"));
        let detail = detail.unwrap_or_default();
        format!("{}: {}{detail}", self.status(item.status), item.title)
    }

    fn progress(&self, completed: usize, total: usize) -> String {
        self.progress
            .replace("{completed}", &completed.to_string())
            .replace("{total}", &total.to_string())
    }
}

/// An agent's plan: tasks whose marks change with their status, under a header that counts them
/// and folds the list.
///
/// It folds by itself once every task is completed, and opens again when there is more to do.
/// `Styled` applies to the card.
///
/// ```
/// # use beui::{prelude::*, todo_list::*};
/// TodoList::new("plan").title("Implementation plan").items([
///     TodoItem::new("read", "Read the code").status(TodoItemStatus::Completed),
///     TodoItem::new("write", "Write the fix")
///         .status(TodoItemStatus::InProgress)
///         .progress(40.)
///         .detail("40%"),
///     TodoItem::new("test", "Run the tests"),
/// ]);
/// ```
#[derive(IntoElement)]
pub struct TodoList {
    id: ElementId,
    items: Vec<TodoItem>,
    title: Option<SharedString>,
    openness: Openness,
    collapse_on_complete: bool,
    max_height: Pixels,
    labels: TodoListLabels,
    style: StyleRefinement,
}

impl TodoList {
    /// An unfolded list without tasks. `id` is unique among its siblings, as whether it is folded
    /// is kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            title: None,
            openness: Openness {
                default_open: true,
                ..Openness::default()
            },
            collapse_on_complete: true,
            max_height: px(248.),
            labels: TodoListLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// One of the [`items`](Self::items).
    pub fn item(self, item: TodoItem) -> Self {
        self.items([item])
    }

    /// Adds tasks below the ones before them.
    pub fn items(mut self, items: impl IntoIterator<Item = TodoItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// The heading beside the count. "To-dos" by default, from the [`labels`](Self::labels).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Whether the list is unfolded, for controlled use.
    pub fn open(mut self, open: bool) -> Self {
        self.openness.open = Some(open);
        self
    }

    /// Whether it starts unfolded when it isn't controlled, which it does by default.
    pub fn default_open(mut self, open: bool) -> Self {
        self.openness.default_open = open;
        self
    }

    /// Called with the new state when the list folds or unfolds, or asks to when controlled.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.openness.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Whether it folds once every task is completed, which it does by default. A cancelled task
    /// isn't completed.
    pub fn collapse_on_complete(mut self, collapse: bool) -> Self {
        self.collapse_on_complete = collapse;
        self
    }

    /// How high the tasks may get before they scroll, 248px by default.
    pub fn max_height(mut self, height: impl Into<Pixels>) -> Self {
        self.max_height = height.into();
        self
    }

    /// Replaces the list's own texts, which are English by default.
    pub fn labels(mut self, labels: TodoListLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for TodoList {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// `from`, or no time at all with reduced motion.
fn unless_reduced(from: Transition, cx: &App) -> Transition {
    if motion::reduced_motion(cx) {
        Transition::NONE
    } else {
        from
    }
}

impl RenderOnce for TodoList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        crate::scope::scoped(self.id.clone(), window, |window| {
            let total = self.items.len();
            let done = |item: &&TodoItem| item.status == TodoItemStatus::Completed;
            let completed = self.items.iter().filter(done).count();
            let complete = total > 0 && completed == total;
            let fold = self.collapse_on_complete;
            let toggle = self.openness.follow(
                &complete,
                false,
                |before, now| match (before, now) {
                    (true, false) => Some(true),
                    (false, true) if fold => Some(false),
                    _ => None,
                },
                window,
                cx,
            );
            let open = toggle.open;

            let hover = pointer("header-pointer", window, cx);
            let focus = window
                .use_keyed_state("header-focus", cx, |_, cx| cx.focus_handle().tab_stop(true));
            let focus = focus.read(cx).clone();
            let ringed = focus_visible("header-ring", &focus, window, cx);
            let turn = if open { 180. } else { 0. };
            let turn = animated("turn", turn, unless_reduced(SPRING_SWAP, cx), window, cx);
            let chevron = if hover.hovered {
                theme.muted_foreground
            } else {
                alpha(theme.muted_foreground, 0.5)
            };
            let chevron = animated("chevron", chevron, Transition::CSS, window, cx);
            let count_color = match (complete, theme.dark) {
                (true, false) => palette::EMERALD_600.into(),
                (true, true) => palette::EMERALD_400.into(),
                _ => theme.muted_foreground,
            };
            let number = |count: usize| NumberFormat::new().format(count as f64);
            let title = self.title.unwrap_or(self.labels.title.clone());
            let header = hover
                .track(div().id("header"))
                .relative()
                .flex()
                .h_11()
                .w_full()
                .items_center()
                .gap_2p5()
                .rounded_2xl()
                .px_3p5()
                .cursor_pointer()
                .role(Role::Button)
                .aria_label(title.clone())
                .aria_description(self.labels.progress(completed, total))
                .aria_expanded(open)
                .track_focus(&focus)
                .on_click(move |_, window, cx| toggle.toggle(window, cx))
                .when(ringed, |this| {
                    this.child(box_shadow(px(16.), [ring(2., theme.ring)]))
                })
                .child(header_icon(complete, window, cx))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .font_family(crate::font::DISPLAY)
                        .type_sm()
                        .medium()
                        .text_color(alpha(theme.foreground, 0.9))
                        .child(text(title).truncate()),
                )
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .type_xs()
                        .medium()
                        .text_color(count_color)
                        .child(
                            ActionSwapText::new("count", completed.to_string(), number(completed))
                                .roll()
                                .tabular(),
                        )
                        .child(text(format!("/{}", number(total))).tabular().nowrap()),
                )
                .child(
                    lucide::CHEVRON_DOWN
                        .size_3p5()
                        .text_color(chevron)
                        .rotate(turn),
                );

            let (enter, exit) = (
                Transition::tween(0.2, Ease::OUT),
                Transition::tween(0.14, Ease::OUT),
            );
            let follow = follows(total, open, window, cx);
            let present: &[()] = if open { &[()] } else { &[] };
            let present = motion::presence_list("list", present, enter, exit, window, cx);
            let body = present.into_iter().next().map(|list| {
                // What folds away looks as it did before, also when it does so because of a change.
                let kept = window.use_keyed_state("kept", cx, |_, _| Vec::new());
                let items = kept.update(cx, |kept, _| {
                    if open {
                        kept.clone_from(&self.items);
                    }
                    kept.clone()
                });
                let shown = if list.initial && open {
                    1.
                } else {
                    list.presence.progress
                };
                let tasks = tasks(items, self.max_height, follow, &self.labels, window, cx);
                div()
                    .w_full()
                    // On its way out it no longer takes any room.
                    .when(!open, |this| this.absolute().top_11().left_0())
                    .child(effect(tasks).opacity(shown))
            });
            let content = div()
                .id("region")
                .role(Role::Region)
                .aria_label(self.labels.label.clone())
                .relative()
                .w_full()
                .child(header)
                .children(body);
            let mut frame = ResizeFrame::new(self.id, content).w_full();
            frame.style().refine(&self.style);
            frame
        })
    }
}

/// Whether to keep the last task in view: from the first time on, and after unfolding from the
/// next time that the number of tasks changes.
fn follows(count: usize, open: bool, window: &mut Window, cx: &mut App) -> bool {
    let seen = use_lasting_state("seen-count", window, cx, |_, _| (None, false));
    seen.update(cx, |(seen, follows), _| {
        *follows = open && (*follows || *seen != Some(count));
        *seen = Some(count);
        *follows
    })
}

/// A list on its card, or a check once all is done.
fn header_icon(complete: bool, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let swap = unless_reduced(SPRING_SWAP, cx);
    let draw = unless_reduced(Transition::tween(0.24, Ease::OUT), cx);
    let icons = window.with_id("header-icon", |window| {
        let present = motion::presence_list("icons", &[complete], swap, swap, window, cx);
        let icons = present.into_iter().map(|icon| {
            let open = icon.presence.open;
            let first = icon.initial && open;
            let shown = if first { 1. } else { icon.presence.progress };
            let slot = div().cover().flex().items_center().justify_center();
            if !icon.key {
                // It grows from less far away than it shrinks to.
                let scale = if first { 1. } else { 0.8 };
                let goal = if open { 1. } else { 0.72 };
                let scale = animated_from("todo-scale", scale, goal, swap, window, cx);
                let mark = lucide::LIST_TODO
                    .size_4()
                    .text_color(theme.muted_foreground);
                return effect(slot.child(mark))
                    .opacity(shown)
                    .transform(Transform::new().scale(scale));
            }
            let start = if first { 1. } else { 0. };
            let drawn = animated_from("check", start, 1., draw, window, cx);
            let scale = if first { 1. } else { 0.72 };
            let scale = animated_from("check-scale", scale, 1., swap, window, cx);
            let mark = drawing(move |bounds, window, _| {
                let at = Placement::fit(bounds, 24., 24.);
                SvgPath::parse(CIRCLE).fill(at, palette::EMERALD_500, window);
                let stroke = Stroke::round(2.25).trim(0., drawn);
                SvgPath::parse(CHECK).stroke(stroke, at, gpui::white(), window);
            });
            effect(slot.child(mark.size(px(22.))))
                .opacity(shown)
                .transform(Transform::new().scale(scale))
        });
        icons.collect::<Vec<_>>()
    });
    div().relative().flex_none().size_6().children(icons)
}

/// The mark before a task. Its parts draw themselves as the status changes.
fn status_icon(
    status: TodoItemStatus,
    progress: Option<f32>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let active = status == TodoItemStatus::InProgress;
    let color: Hsla = match (status, theme.dark) {
        (TodoItemStatus::InProgress, _) => theme.foreground,
        (TodoItemStatus::Cancelled, false) => palette::ROSE_600.into(),
        (TodoItemStatus::Cancelled, true) => palette::ROSE_400.into(),
        _ => theme.muted_foreground,
    };
    let is = |wanted: TodoItemStatus| if status == wanted { 1. } else { 0. };
    let ring = unless_reduced(SPRING_LAYOUT, cx);
    let arc = progress.map_or(0.68, |progress| progress.clamp(0., 100.) / 100.);
    let arc = if active { arc } else { 0. };
    let arc = animated("arc", arc, ring, window, cx);
    let ring = animated("ring", is(TodoItemStatus::InProgress), ring, window, cx);
    let turns = active && progress.is_none() && !motion::reduced_motion(cx);
    let turn = if turns {
        let turns = motion::elapsed_exact("turn", (), Some(0.), window, cx) / 1.1;
        turns.fract() as f32
    } else {
        0.
    };
    let tween = |seconds: f32, cx: &App| unless_reduced(Transition::tween(seconds, Ease::OUT), cx);
    let done = is(TodoItemStatus::Completed);
    let fill = tween(0.18, cx);
    let fill = animated("fill", 0.06 * done, fill, window, cx);
    let draw = tween(0.24, cx);
    let check = animated("check", done, draw, window, cx);
    let draw = tween(0.2, cx);
    let cross = animated("cross", is(TodoItemStatus::Cancelled), draw, window, cx);
    let mark = drawing(move |bounds, window, _| {
        // Most tasks of a long plan are out of sight.
        if !bounds.intersects(&window.content_mask().bounds) {
            return;
        }
        let at = Placement::fit(bounds, 24., 24.);
        let circle = SvgPath::parse(CIRCLE);
        circle.fill(at, alpha(color, fill), window);
        let outline = match status {
            TodoItemStatus::Pending => Stroke::round(1.5).dash(2., 3., 0.),
            _ => Stroke::round(1.5),
        };
        let faint = if active { 0.2 } else { 1. };
        circle.stroke(outline, at, alpha(color, faint), window);
        let mut part = |path, shown: f32, drawn: f32, turns: f32| {
            if shown > 0. {
                let stroke = Stroke::round(2.).trim(0., drawn);
                let at = at.rotated(360. * turns);
                SvgPath::parse(path).stroke(stroke, at, alpha(color, shown.min(1.)), window);
            }
        };
        part(RING, ring, arc, turn);
        part(CHECK, check, check, 0.);
        // A dash starts anew in each of its two strokes, which have half of the length each.
        part(CROSS, cross, 2. * cross, 0.);
    })
    .flex_none()
    .mx_0p5()
    .size_5();
    in_sight(turns, mark)
}

fn tasks(
    items: Vec<TodoItem>,
    max_height: Pixels,
    follow: bool,
    labels: &TodoListLabels,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    window.with_id("tasks", |window| {
        let scroller = scroller(follow, window, cx);
        let content = if items.is_empty() {
            div()
                .px_1p5()
                .py_2()
                .type_sm()
                .text_color(cx.theme().muted_foreground)
                .child(text(labels.empty.clone()).id("empty"))
                .into_any_element()
        } else {
            rows(items, labels, window, cx)
        };
        let viewport = div().id("viewport").px_2().pb_2().child(content);
        scroller
            .wrap(viewport, f32::from(max_height))
            .into_any_element()
    })
}

/// The tasks, where the ones that leave stay behind and the others slide to their new places.
fn rows(
    items: Vec<TodoItem>,
    labels: &TodoListLabels,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let fade = unless_reduced(Transition::tween(0.18, Ease::OUT), cx);
    let (rise, slide) = (
        unless_reduced(SPRING_LAYOUT, cx),
        unless_reduced(SPRING_LAYOUT_FROM_REST, cx),
    );
    let height = ROW * items.len() as f32;
    let keys: Vec<_> = items.iter().map(|item| item.id.clone()).collect();
    let present = motion::presence_list("rows", &keys, fade, fade, window, cx);
    // The last of each task and its place, for the ones that are gone.
    let known = window.use_keyed_state("known", cx, |_, _| {
        (
            HashMap::<_, (TodoItem, usize)>::new(),
            SharedString::default(),
        )
    });
    let (known, news) = known.update(cx, |(known, news), _| {
        // Tasks that are new or have changed are read out, but not a plan that has just appeared.
        let words = |item: &TodoItem| (item.status, item.title.clone(), item.detail.clone());
        let changed = items.iter().filter(|item| {
            let before = known.get(&item.id);
            before.is_none_or(|(before, _)| words(before) != words(item))
        });
        let changed: Vec<_> = changed.map(|item| labels.spoken(item)).collect();
        if !known.is_empty() && !changed.is_empty() {
            *news = changed.join(". ").into();
        }
        let items = items.into_iter().enumerate();
        known.extend(items.map(|(i, item)| (item.id.clone(), (item, i))));
        let shown: HashSet<_> = present.iter().map(|row| &row.key).collect();
        known.retain(|id, _| shown.contains(id));
        (known.clone(), news.clone())
    });
    let mut rows = Vec::with_capacity(present.len());
    for row in present {
        let Some((item, place)) = known.get(&row.key) else {
            continue;
        };
        let open = row.presence.open;
        let first = row.initial && open;
        let shown = if first { 1. } else { row.presence.progress };
        rows.push(crate::scope::scoped(
            ElementId::from(row.key.clone()),
            window,
            |window| {
                let top = animated("top", *place as f32 * ROW, slide, window, cx);
                let from = if row.initial { 0. } else { 6. };
                let to = if open { 0. } else { -3. };
                let y = animated_from("y", from, to, rise, window, cx);
                let y = if motion::reduced_motion(cx) { 0. } else { y };
                let task = task(item, labels, window, cx);
                div().absolute().left_0().right_0().top(px(top)).child(
                    effect(task)
                        .opacity(shown)
                        .transform(Transform::new().translate(0., y)),
                )
            },
        ));
    }
    let list = div()
        .id("rows")
        .role(Role::List)
        .relative()
        .h(px(height))
        .children(rows);
    let news = (!news.is_empty()).then(|| announcement("news", news));
    div()
        .relative()
        .child(list)
        .children(news)
        .into_any_element()
}

fn task(
    item: &TodoItem,
    labels: &TodoListLabels,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let color = match item.status {
        TodoItemStatus::Pending => alpha(theme.muted_foreground, 0.65),
        TodoItemStatus::InProgress => theme.foreground,
        TodoItemStatus::Completed => alpha(theme.muted_foreground, 0.6),
        TodoItemStatus::Cancelled => alpha(theme.muted_foreground, 0.55),
    };
    let struck = if item.status == TodoItemStatus::Completed {
        1.
    } else {
        0.
    };
    let strike = unless_reduced(Transition::tween(0.28, Ease::OUT).delay(0.06), cx);
    let strike = animated("strike", struck, strike, window, cx);
    div()
        .id("task")
        .role(Role::ListItem)
        .aria_label(labels.spoken(item))
        .flex()
        .h(px(ROW))
        .items_center()
        .gap_2p5()
        .px_1p5()
        .type_sm()
        .child(status_icon(item.status, item.progress, window, cx))
        .child(
            // A title that is too long is cut without dots, as in Chrome.
            div().min_w_0().flex_1().flex().overflow_hidden().child(
                div()
                    .relative()
                    .min_w_0()
                    .max_w_full()
                    .text_color(color)
                    .child(text(item.title.clone()).nowrap())
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .top(px(10.))
                            .h(px(1.))
                            .w(gpui::relative(strike))
                            .bg(alpha(color, strike)),
                    ),
            ),
        )
        .children(item.detail.clone().map(|detail| {
            div()
                .flex_none()
                .text_color(alpha(theme.muted_foreground, 0.55))
                .child(text(detail).nowrap())
        }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::agent::stage::{change, click, frames, stage};

    #[test]
    fn progress_is_said_in_words() {
        let mut labels = TodoListLabels::default();
        assert_eq!(labels.progress(2, 3), "2 of 3 tasks completed");
        labels.progress = "{total}: {completed}".into();
        assert_eq!(labels.progress(0, 1), "1: 0");
    }

    #[derive(Clone, Default)]
    struct Plan {
        done: usize,
        total: usize,
        heard: Vec<bool>,
    }

    impl gpui::Global for Plan {}

    fn page(plan: &Plan, _: &mut Window, _: &mut App) -> AnyElement {
        let item = |i: usize| {
            TodoItem::new(format!("{i}"), format!("Task {i}")).status(if i < plan.done {
                TodoItemStatus::Completed
            } else {
                TodoItemStatus::Pending
            })
        };
        let list = TodoList::new("plan")
            .items((0..plan.total).map(item))
            .on_open_change(|open, _, cx| change(cx, |plan: &mut Plan| plan.heard.push(open)));
        let after = div().h(px(1.)).debug_selector(|| "after".into());
        div()
            .w(px(300.))
            .child(list)
            .child(after)
            .into_any_element()
    }

    #[gpui::test]
    fn it_folds_when_all_is_done_and_opens_for_more(cx: &mut gpui::TestAppContext) {
        let plan = Plan {
            total: 2,
            ..Plan::default()
        };
        let cx = stage(plan, page, cx);
        let state = |cx: &mut gpui::VisualTestContext| {
            frames(cx, 40);
            let height = cx.debug_bounds("after").map(|after| f32::from(after.top()));
            let heard = cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Plan>().heard));
            (height, heard)
        };
        let folded = 2. + 44.;
        let open = |tasks: usize| Some(folded + ROW * tasks as f32 + 8.);
        assert_eq!(state(cx), (open(2), vec![]));
        cx.update(|_, cx| change(cx, |plan: &mut Plan| plan.done = 2));
        assert_eq!(state(cx), (Some(folded), vec![false]));
        cx.update(|_, cx| change(cx, |plan: &mut Plan| plan.total = 3));
        assert_eq!(state(cx), (open(3), vec![true]));
        click(cx, 100., 20.);
        assert_eq!(state(cx), (Some(folded), vec![false]));
        click(cx, 100., 20.);
        cx.update(|_, cx| change(cx, |plan: &mut Plan| plan.total = 20));
        let (height, _) = state(cx);
        assert_eq!(height, Some(folded + 248.), "it scrolls from here on");
    }

    #[gpui::test]
    fn tasks_are_read_and_two_lists_get_along(cx: &mut gpui::TestAppContext) {
        let draw = |plan: &Plan, window: &mut Window, cx: &mut App| {
            let first = page(plan, window, cx);
            let empty = TodoList::new("other");
            let same = TodoList::new("third").items([TodoItem::new("0", "Task 0")]);
            div()
                .children([first, empty.into_any_element(), same.into_any_element()])
                .into_any_element()
        };
        let plan = Plan {
            done: 1,
            total: 4,
            ..Plan::default()
        };
        let cx = stage(plan, draw, cx);
        cx.simulate_accessibility_activation();
        cx.update(|_, cx| change(cx, |plan: &mut Plan| (plan.done, plan.total) = (2, 3)));
        // One task is on its way out.
        frames(cx, 3);
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        for words in [
            "Completed: Task 1",
            "2 of 3 tasks completed",
            "No tasks yet",
        ] {
            assert!(tree.contains(words), "{words}");
        }
        let news = |cx: &mut gpui::VisualTestContext| {
            let tree = crate::aria::testing::tree(cx);
            let news = tree.lines().filter(|line| line.contains("polite"));
            news.map(str::trim).collect::<Vec<_>>().join(", ")
        };
        assert_eq!(news(cx), r#"Label ="Completed: Task 1" polite"#);
    }
}
