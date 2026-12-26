<!-- Written by parity/pages.mjs -->
# Agents and chat

[Motion](motion.md) · [Micro interactions](micro-interactions.md) · [Blocks](blocks.md) · **Agents and chat** · [Charts](charts.md) · [Casino](casino.md) · [Sounds](sounds.md) · [All components by purpose](README.md)

This library is on the left, beUI in Chrome on the right. Click a picture to play it. The numbers are
[explained here](../../README.md#how-close-it-is).

"All options" has everything public in the component's module. Methods return the component unless
something else is written. The [guide](../GUIDE.md) says how to use a value or a handler from your view.

## Agent Activity

What an agent did: thoughts, searches, tools and steps.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/agent-activity.still.webp" width="640" alt="Agent Activity, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/agent-activity.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/agent-activity.webp) · `beui::agent_activity` · feature `agent-activity` · difference 0.19, at worst 1.90

```rust
use beui::agent_activity::*;
AgentActivity::new("activity")
    .item(AgentActivityStep::new("brief", "Reading the brief"))
    .item(AgentActivityTool::new("edit", "edit", "plan.ts").additions(42))
    .status(AgentActivityStatus::Complete);
```

<details><summary>All options</summary>

**`AgentActivity`** Reasoning, searches, tool calls, a trace of a run, or a mix of them, in the order they happen.

While the agent works, the newest rows glide in at the bottom. Then the activity folds into a
row that sums it up and opens it again.

A run that is stopped is `Complete` too: say so with
`summary`, and give its active step another status, or its mark goes on pulsing.

Takes GPUI's style methods.

- `AgentActivity::new(id: impl Into<ElementId>)`: Starts empty and `Working`. `id` must be unique among its siblings.
- `.item(impl Into<AgentActivityItem>)`: Adds a row at the end: a step, text, a search, a tool call or a line of a trace.
- `.items(impl IntoIterator<Item = T>) where T: Into<AgentActivityItem>`: Adds rows at the end. To mix kinds, turn each into an `AgentActivityItem` first.
- `.content_type(AgentActivityKind)`: What to expect, for the header while there are no items yet.
- `.status(AgentActivityStatus)`: Whether the work goes on, `AgentActivityStatus::Working` by default.
- `.duration(Duration)`: How long it took, for the summary of steps and text.
- `.open(bool)`: Whether it is open once the work is complete, for controlled use.
- `.default_open(bool)`: Whether it is open at first, if the work is complete then.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called when it opens or folds, or asks to when controlled.
- `.collapse_on_complete(bool)`: Whether it folds when the work completes. It does by default.
- `.active_label(impl Into<SharedString>)`: What the header says during the work, instead of a phrase that fits the items.
- `.summary(impl Into<SharedString>)`: What the header says afterwards, instead of counting the items.
- `.render_working_status(impl FnOnce(SharedString, Duration, &mut Window, &mut App) -> E) where E: IntoElement`: Draws the header during the work from its label and the `duration`.
- `.render_completed_status(impl FnOnce(SharedString, Duration, &mut Window, &mut App) -> E) where E: IntoElement`: Draws the header afterwards, before its chevron, from the summary and the `duration`.
- `.max_height(impl Into<Pixels>)`: How tall the rows get before they glide or scroll, in pixels. 208 by default.
- `.labels(AgentActivityLabels)`: Replaces the words of the headers and rows, which are in English.

**`ResponseText`** Text with links and code in it, which may be growing. Strings turn into it.

Made from `T` with `.into()`.

- `ResponseText::new()`: Empty. Add parts in reading order with `text`, `code` and `link`.
- `.text(impl AsRef<str>)`: Adds words. They break where they have a line break.
- `.code(impl AsRef<str>)`: Adds a name from code, on a tint.
- `.link(label: impl AsRef<str>, url: impl Into<SharedString>)`: Adds a link that opens `url` in the browser.

**`AgentActivitySearch`** A search and what it found.

- `AgentActivitySearch::new(id: impl Into<SharedString>, query: impl Into<SharedString>)`: `query` shows beside a magnifying glass. `id` must be unique in the activity.
- `.result(AgentSearchResult)`: Adds one page that it found, as `results` does for several.
- `.results(impl IntoIterator<Item = AgentSearchResult>)`: Adds pages that it found, as rows under the query. Their ids must be unique in the search.
- `.more_count(usize)`: How many results there are besides those shown.

**`AgentActivityStep`** A step of a plan, with a mark that shows how far it is.

- `AgentActivityStep::new(id: impl Into<SharedString>, label: impl Into<SharedString>)`: `id` must be unique in the activity, as for every item, and stay the same.
- `.status(AgentStepStatus)`: How far the step is, `AgentStepStatus::Complete` by default.
- `.meta(impl Into<SharedString>)`: A short detail at the end of the row.

**`AgentActivityText`** Reasoning in words. It may grow with every render.

- `AgentActivityText::new(id: impl Into<SharedString>, content: impl Into<ResponseText>)`: `content` is a string, or a `ResponseText` with links and code. `id` must be unique in the activity.

**`AgentActivityTool`** A call of a tool.

- `AgentActivityTool::new(id: impl Into<SharedString>, action: impl Into<SharedString>, target: impl Into<SharedString>)`: `action` is "read", "edit", "write", "run", which have icons of their own, or anything else.
- `.additions(usize)`: How many lines it added.
- `.deletions(usize)`: How many lines it removed.

**`AgentActivityTrace`** A line of a trace.

- `AgentActivityTrace::new(id: impl Into<SharedString>, kind: impl Into<SharedString>, label: impl Into<SharedString>)`: `kind` picks the icon: "thinking", "message", "write", "run" and "read" have their own. The first two count as messages, the others as tool calls.
- `.detail(impl Into<SharedString>)`: Shown after the label in monospaced type, such as a path, and cut to the width that is left.
- `.icon(impl Fn(&mut Window, &mut App) -> E) where E: IntoElement`: Shows this, 16px wide, instead of the icon of its kind.

**`AgentSearchResult`** A page that a search found.

- `AgentSearchResult::new(id: impl Into<SharedString>, title: impl Into<SharedString>)`: `id` must be unique in the search.
- `.domain(impl Into<SharedString>)`: Shown muted after the title, such as "docs.rs". It isn't taken from the `url`.
- `.url(impl Into<SharedString>)`: Makes the row open this page.
- `.icon(impl Fn(&mut Window, &mut App) -> E) where E: IntoElement`: Shows this, 14px wide, instead of a globe.

**`AgentActivityItem`** Something an agent did, or is doing.

Made from `AgentActivityStep`, `AgentActivityText`, `AgentActivitySearch`, `AgentActivityTool`, `AgentActivityTrace` with `.into()`.

- `Step(AgentActivityStep)`: A step of a plan, with a mark for how far it is.
- `Text(AgentActivityText)`: Reasoning in words.
- `Search(AgentActivitySearch)`: A search, with the pages it found.
- `Tool(AgentActivityTool)`: A call of a tool, with how many lines it changed.
- `Trace(AgentActivityTrace)`: A line of a trace: an icon, a label and a detail.

**`AgentActivityKind`** What an `AgentActivity` is made of, which decides what its header says.

- `Step`: Only steps. The header says "Thinking…", then how long that took.
- `Text`: Only text. The header says "Thinking…", then how long that took.
- `Search`: Only searches. The header says "Searching the web…", then "Searched the web".
- `Tool`: Only tool calls. The header says "Running tools…", then how many ran.
- `Trace`: Only lines of a trace. The header says "Working through the run…", then counts them.
- `Mixed` (default): More than one kind. The header says "Working through it…", then how many items there were.

**`AgentStepStatus`** How far an `AgentActivityStep` is, which decides its mark.

- `Pending`: An empty circle and a faded label.
- `Active`: A dot that pulses.
- `Complete` (default): A check mark.

**`AgentActivityStatus`** Whether the agent is still working.

- `Working` (default): The activity is always open, and follows its newest rows.
- `Complete`: The activity folds into a row that sums it up, and a press on that opens it again.

**`AgentActivityLabels`** The words of an `AgentActivity`. `{count}`, `{duration}`, `{seconds}`,
`{minutes}`, `{toolCalls}` and `{messages}` stand for what they say.

- `thinking: SharedString`: Header while there are only steps or text, "Thinking…" by default.
- `searching: SharedString`: Header while there are only searches, "Searching the web…" by default.
- `running_tools: SharedString`: Header while there are only tool calls, "Running tools…" by default.
- `working_trace: SharedString`: Header while there is only a trace, "Working through the run…" by default.
- `working_mixed: SharedString`: Header while items are mixed or yet to come, "Working through it…" by default.
- `thought_for: SharedString`: Header after steps or text, "Thought for {duration}" by default.
- `seconds: SharedString`: How `{duration}` is written below a minute, "{seconds}s" by default.
- `minutes: SharedString`: How `{duration}` is written for whole minutes, "{minutes}m" by default.
- `minutes_seconds: SharedString`: How any other `{duration}` is written, "{minutes}m {seconds}s" by default.
- `searched: SharedString`: Header after searches, "Searched the web" by default.
- `ran_tools_one: SharedString`: Header after one tool call, "Ran {count} tool" by default.
- `ran_tools_other: SharedString`: Header after any other number of tool calls, "Ran {count} tools" by default.
- `trace_summary: SharedString`: Header after a trace, made of the next four texts, "{toolCalls}, {messages}" by default.
- `tool_calls_one: SharedString`: `{toolCalls}` when there is one, "{count} tool call" by default.
- `tool_calls_other: SharedString`: `{toolCalls}` for any other number, "{count} tool calls" by default.
- `messages_one: SharedString`: `{messages}` when there is one, "{count} message" by default.
- `messages_other: SharedString`: `{messages}` for any other number, "{count} messages" by default.
- `completed_steps_one: SharedString`: Header after a mix of one item, "Completed {count} step" by default. A mix has at least two, so it doesn't show.
- `completed_steps_other: SharedString`: Header after a mix of items, "Completed {count} steps" by default.
- `more_results: SharedString`: Row under the results of a search that has a `more_count`, "+{count} more" by default.
- `read: SharedString`: Stands before the target of a tool call whose action is "read", "Read" by default.
- `edit: SharedString`: Stands before the target of a tool call whose action is "edit", "Edit" by default.
- `write: SharedString`: Stands before the target of a tool call whose action is "write", "Write" by default.
- `run: SharedString`: Stands before the target of a tool call whose action is "run", "Run" by default.

</details>

## Agent Loading States

What an agent shows while it works: shimmering text, steps, or phrases in turn.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/loading-states.still.webp" width="640" alt="Agent Loading States, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/loading-states.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/loading-states.webp) · `beui::loading_states` · feature `loading-states` · difference 0.27, at worst 0.67

```rust
use beui::{loading_states::ThinkingShimmer, prelude::*};
use std::time::Duration;
ThinkingShimmer::new("thinking").type_sm();
ThinkingShimmer::new("planning")
    .text("Planning…")
    .duration(Duration::from_millis(2400));
```

<details><summary>All options</summary>

**`AgentProgress`** A pulsing grid, what the agent is doing, and for how long.

```rust
use beui::loading_states::AgentProgress;
AgentProgress::new("progress").label("Reading files");
```

Takes GPUI's style methods.

- `AgentProgress::new(id: impl Into<ElementId>)`: Says "Churning" and counts from 0 seconds. `id` is unique among its siblings, and the count is kept under it.
- `.label(impl Into<SharedString>)`: What the agent is doing, shown between the grid and the time. "Churning" by default.
- `.aria_label(impl Into<SharedString>)`: Its name for assistive technology, which is "Churning, in progress" for example.
- `.elapsed(Duration)`: The time to show, for controlled use: it doesn't count then. Otherwise it counts by itself.
- `.default_elapsed(Duration)`: Where its own count starts.
- `.running(bool)`: Whether it counts, which it does by default. Turned on again it starts over. The grid pulses either way, and `elapsed` makes this do nothing.

**`ReasoningText`** Shimmering phrases that take turns while an agent works.

```rust
use beui::loading_states::{ReasoningText, ReasoningTextVariant};
ReasoningText::new("reasoning")
    .phrases(["Searching", "Reading", "Composing"])
    .variant(ReasoningTextVariant::Swap);
```

Takes GPUI's style methods.

- `ReasoningText::new(id: impl Into<ElementId>)`: Takes turns with four phrases of its own, the first of which is "Thinking", until it gets others. `id` is unique among its siblings, and which phrase is on is kept under it.
- `.phrase(impl Into<SharedString>)`: Adds one phrase after those that are there, as `phrases` does.
- `.phrases(impl IntoIterator<Item = P>) where P: Into<SharedString>`: What to say in place of its own phrases, unless there are none. An ellipsis is added to each.
- `.variant(ReasoningTextVariant)`: How one phrase turns into the next, `ReasoningTextVariant::Cascade` by default.
- `.interval(Duration)`: How long each phrase shows: 1.8 seconds by default, and at least 0.6.
- `.shimmer_duration(Duration)`: How long one sweep of the highlight takes: 2.2 seconds by default.
- `.indicator(impl IntoElement)`: Replaces the loader in front of the phrase. It goes into a box of 12px.

**`ThinkingShimmer`** "Thinking…", with a highlight that keeps sweeping over it.

Takes GPUI's style methods.

- `ThinkingShimmer::new(id: impl Into<ElementId>)`: Says "Thinking…" with a sweep every 1.8 seconds. `id` is unique among its siblings.
- `.text(impl Into<SharedString>)`: The text the highlight sweeps over. "Thinking…" by default.
- `.duration(Duration)`: How long one sweep takes: 1.8 seconds by default.

**`ReasoningTextVariant`** How one phrase of a `ReasoningText` turns into the next.

- `Cascade` (default): Letter by letter.
- `Swap`: A quick crossfade.
- `Scramble`: Through random letters.

</details>

## AI Sidebar

A tree of folders, projects, files and bookmarks for a chat app, with renaming and moving.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/ai-sidebar.still.webp" width="640" alt="AI Sidebar, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/ai-sidebar.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/ai-sidebar.webp) · `beui::ai_sidebar` · feature `ai-sidebar` · difference 0.17, at worst 1.33

```rust
use beui::ai_sidebar::{AiSidebar, SidebarResource};
AiSidebar::new("resources")
    .default_items([
        SidebarResource::project("site", "Website")
            .children([SidebarResource::file("brief", "Launch brief")]),
        SidebarResource::bookmark("docs", "Platform docs"),
    ])
    .default_expanded(["site"])
    .default_active("brief")
    .on_active_change(|id, _, _| println!("opened {id}"));
```

> AI Sidebar's "Move to top level" box takes what is dropped on it. In beUI it lights up but refuses the drop.

> AI Sidebar keeps the active row when another is moved from its menu. beUI makes the moved row active, probably because the click passes from the menu to the row through the portal.

<details><summary>All options</summary>

**`AiSidebar`** The folders, projects, files and bookmarks of a workspace, for a sidebar.

Folders and projects open and close when pressed, and files and bookmarks are selected.
Everything can be dragged to another place, or moved and renamed by the menu of its row. A
double click renames files too. A name that is too long runs past while the pointer is on it.

Tab reaches one row, and the arrow keys go on from there: up and down, and in and out of
folders. With Alt and Shift they move the row itself. F2 renames, Shift+F10 opens the menu.

It scrolls with what it is in, which `track_scroll` tells it about. In an
`AnimatedSidebarContent` it knows, and it hides while that sidebar is collapsed.

It keeps the tree and the selection itself, unless you pass `items` or
`active`.

Takes GPUI's style methods.

- `AiSidebar::new(id: impl Into<ElementId>)`: Starts with no resources. `id` must be unique among its siblings.
- `.items(impl IntoIterator<Item = SidebarResource>)`: The resources, for controlled use. A move or a new name shows at once, on top of these, until you pass others.
- `.default_items(impl IntoIterator<Item = SidebarResource>)`: The resources it starts with when it keeps its own state.
- `.on_items_change(impl Fn(&[SidebarResource], &mut Window, &mut App))`: Called with all resources after a move or a new name, and when one of them is undone.
- `.on_move(impl Fn(&SidebarResourceMove, &mut Window, &mut App) -> Task<Result<()>>)`: Called when a resource has been moved. An error takes it back to where it was, and leaves alone what else has changed since. Until it is done nothing else can be moved.
- `.on_move_error(impl Fn(&dyn Error, &SidebarResourceMove, &mut Window, &mut App))`: Called with the error of `on_move`, once the move is undone.
- `.on_rename(impl Fn(&SidebarResource, &SharedString, &mut Window, &mut App) -> Task<Result<()>>)`: Called with a resource, as it was, and its new name. An error undoes it.
- `.active(Option<impl Into<SharedString>>)`: The id of the selected resource, or none, for controlled use.
- `.default_active(impl Into<SharedString>)`: The id of the resource that is selected at first when it keeps its own state.
- `.on_active_change(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the id of a file or bookmark that was selected.
- `.default_expanded(impl IntoIterator<Item = impl Into<SharedString>>)`: The ids of the folders and projects that are open at first.
- `.icon(impl Fn(&SidebarResource, &mut Window, &mut App) -> E) where E: IntoElement`: Draws the icon of a row, in a box of 20px.
- `.menu(impl Fn(&SidebarResource, &SidebarResourceMenu, &mut Window, &mut App) -> E) where E: IntoElement`: Draws what is in the menu of a row.
- `.aria_label(impl Into<SharedString>)`: Names the tree for assistive technology.
- `.labels(AiSidebarLabels)`: Replaces the texts of the menus and what screen readers hear, which are in English.
- `.track_scroll(&ScrollHandle)`: The handle of the box around it that scrolls, so that it can show the row that the arrow keys go to, and scroll while something is dragged near an edge.

**`SidebarResourceMenu`** Works the menu of one resource, for a menu of your own. Clone it into listeners.

- `.close(window: &mut Window, cx: &mut App)`: Closes the menu. The focus goes back to the row.
- `.rename(window: &mut Window, cx: &mut App)`: Closes the menu and lets the resource be given a new name in its row.
- `.can_move(SidebarMoveDirection) -> bool`: Whether the resource can move that way from where it is.
- `.move_into_label() -> Option<SharedString>`: The name of the folder or project that `SidebarMoveDirection::Into` leads to.
- `.go(direction: SidebarMoveDirection, window: &mut Window, cx: &mut App)`: Closes the menu and moves the resource, if it can go that way.

**`SidebarResource`** An entry of an `AiSidebar`, with those inside it.

- `id: SharedString`: Tells it from all others, wherever they are.
- `label: SharedString`: Its name in the row, which the user can change.
- `kind: SidebarResourceKind`: What it is: its icon, and whether it opens or is selected when pressed.
- `children: Vec<SidebarResource>`: What is inside it, in order. They only show in a folder or project that is open.
- `disabled: bool`: Dims it. It then can't be opened, selected, renamed, moved or dropped into.
- `SidebarResource::new(id: impl Into<SharedString>, label: impl Into<SharedString>, kind: SidebarResourceKind)`: `id` must be unique in the whole tree, at every depth.
- `SidebarResource::folder(id: impl Into<SharedString>, label: impl Into<SharedString>)`: A folder, which opens and closes and can hold others. `id` must be unique in the whole tree.
- `SidebarResource::project(id: impl Into<SharedString>, label: impl Into<SharedString>)`: A project, which works and looks like a folder. `id` must be unique in the whole tree.
- `SidebarResource::file(id: impl Into<SharedString>, label: impl Into<SharedString>)`: A file, which is selected when pressed. `id` must be unique in the whole tree.
- `SidebarResource::bookmark(id: impl Into<SharedString>, label: impl Into<SharedString>)`: A bookmark, which is selected when pressed. `id` must be unique in the whole tree.
- `.child(SidebarResource)`: Puts one more inside it, as `children` does for several.
- `.children(impl IntoIterator<Item = SidebarResource>)`: Puts these inside it.
- `.disabled(bool)`: Dims it, and stops it from being opened, selected, renamed, moved or dropped into.

**`SidebarResourceMove`** A resource that goes to another place.

- `item_id: SharedString`: The resource that moves.
- `target_id: Option<SharedString>`: The one it goes next to or into. `None` for the end of the list.
- `position: SidebarDropPosition`: Where it goes from the target. Always `SidebarDropPosition::After` when there is none.

**`SidebarMoveDirection`** A way a resource can move from where it is, by its menu or with Alt, Shift and an arrow key.

- `Up`: Above the row before it.
- `Down`: Below the row after it.
- `Into`: Into the folder or project above it.
- `Out`: Out of its folder, just after it.

**`SidebarDropPosition`** Where a resource goes, from the one it is dropped on.

- `Before`: Just above it, in the same list.
- `Inside`: Into it, after everything in there. Only for folders and projects that aren't disabled.
- `After`: Just below it, in the same list.

**`SidebarResourceKind`** What a resource is, which decides its icon. Folders and projects can hold others.

- `Folder`: Opens and closes, and shows a folder.
- `Project`: Works and looks like a folder. `AiSidebar::icon` can tell them apart.
- `File`: Can be selected, and shows a page of text.
- `Bookmark`: Can be selected, and shows a bookmark.

**`AiSidebarLabels`** What an `AiSidebar` says. `{item}` and `{target}` are the names of resources.

- `label: SharedString`: Name of the tree for screen readers when it has no `aria_label`, "Resources" by default.
- `rename: SharedString`: Entry in the menu of a row that starts renaming it, "Rename" by default.
- `rename_item: SharedString`: Name of the field for a new name, for screen readers, "Rename {item}" by default.
- `actions: SharedString`: Name and tooltip of the button with the dots in a row, "Actions for {item}" by default.
- `move_up: SharedString`: Entry in the menu of a row that moves it above the one before it, "Move up" by default.
- `move_down: SharedString`: Entry in the menu of a row that moves it below the one after it, "Move down" by default.
- `move_into: SharedString`: Entry in the menu of a row just below a folder or project, "Move into {target}" by default.
- `move_out: SharedString`: Entry in the menu of a row inside a folder or project, "Move out" by default.
- `move_to_top: SharedString`: Text of the place to drop at below the rows, "Move to top level" by default. It shows during a drag.
- `move_pending: SharedString`: Read out when a move is tried during the last one, "Wait for the current move to finish." by default.
- `moved_before: SharedString`: Read out after a move to above `{target}`, "Moved {item} before {target}." by default.
- `moved_inside: SharedString`: Read out after a move into `{target}`, "Moved {item} inside {target}." by default.
- `moved_after: SharedString`: Read out after a move to below `{target}`, "Moved {item} after {target}." by default.
- `moved_to_top: SharedString`: Read out after a drop below all rows, "Moved {item} to the top level." by default.
- `move_failed: SharedString`: Read out when `on_move` ends in an error, "Move failed. {item} was restored." by default.
- `rename_failed: SharedString`: Read out when `on_rename` ends in an error, "Rename failed. {item} was restored." by default.

</details>

## Approval Card

Asks the user to approve a plan or to answer questions.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/approval-card.still.webp" width="640" alt="Approval Card, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/approval-card.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/approval-card.webp) · `beui::approval_card` · feature `approval-card` · difference 0.17, at worst 1.31

```rust
use beui::{approval_card::*, prelude::*};
ApprovalCard::new("deploy")
    .title("Deploy to production?")
    .on_approve(|_, _| println!("go"))
    .on_reject(|_, _| println!("stop"));

ApprovalCard::new("setup")
    .questions([
        ApprovalQuestion::new("size", "How large should it be?").options([
            ApprovalOption::new("s", "Small"),
            ApprovalOption::new("l", "Large"),
        ]),
        ApprovalQuestion::new("notes", "Anything else?").allow_custom(true),
    ])
    .on_submit(|answers, _, _| println!("{:?}", answers["size"].selected));
```

<details><summary>All options</summary>

**`ApprovalCard`** Where an agent waits for a person: to approve something, or to answer questions one step at a
time. Once the caller sets a settled `status`, the form folds away and the
result takes its place.

Children go between the description and the buttons of a card without questions. `Styled`
applies to the card.

Takes GPUI's style methods and children.

- `ApprovalCard::new(id: impl Into<ElementId>)`: Starts with the heading "Approval required" and a button to approve. `id` must be unique among its siblings.
- `.title(impl Into<SharedString>)`: The heading of a card without questions.
- `.description(impl Into<SharedString>)`: Text under the heading of a card without questions.
- `.question(ApprovalQuestion)`: Adds one question, as `questions` does for several.
- `.questions(impl IntoIterator<Item = ApprovalQuestion>)`: Questions to answer, in place of the buttons to approve and reject. Their ids must be unique.
- `.status(ApprovalStatus)`: Where the decision stands, `ApprovalStatus::Pending` by default. The buttons don't change it: set it yourself after their handlers have run.
- `.answers(ApprovalAnswers)`: All answers, for controlled use.
- `.default_answers(ApprovalAnswers)`: The answers it starts with when they aren't controlled.
- `.on_answers_change(impl Fn(&ApprovalAnswers, &mut Window, &mut App))`: Called with all answers when one changes.
- `.step(usize)`: The index of the question to show, for controlled use.
- `.default_step(usize)`: The question it starts with when that isn't controlled.
- `.on_step_change(impl Fn(usize, &mut Window, &mut App))`: Called with the index of the next question to show.
- `.on_submit(impl Fn(&ApprovalAnswers, &mut Window, &mut App))`: Called with all answers when the last question is submitted.
- `.on_approve(impl Fn(&mut Window, &mut App))`: Called when Approve is pressed. The button shows without this too, but not in a card with questions.
- `.on_reject(impl Fn(&mut Window, &mut App))`: Adds a button to reject.
- `.on_request_changes(impl Fn(&mut Window, &mut App))`: Adds a button to ask for changes.
- `.on_dismiss(impl Fn(&mut Window, &mut App))`: Adds a button that closes the card, which is up to the handler.
- `.approve_label(impl Into<SharedString>)`: The text of the button that approves.
- `.submit_label(impl Into<SharedString>)`: The text of the button that submits the last question.
- `.result(impl Into<SharedString>)`: What takes the place of the form once the card is settled, instead of the status.
- `.labels(ApprovalCardLabels)`: Replaces the card's own texts, which are in English. It also undoes an earlier `approve_label` or `submit_label`.

**`ApprovalOption`** A choice of an `ApprovalQuestion`.

- `ApprovalOption::new(value: impl Into<SharedString>, label: impl Into<SharedString>)`: `value` is what the answer holds when this is picked.
- `.description(impl Into<SharedString>)`: Supporting text under the label.
- `.disabled(bool)`: Stops the option from being picked.

**`ApprovalQuestion`** A step of an `ApprovalCard`.

- `ApprovalQuestion::new(id: impl Into<SharedString>, title: impl Into<SharedString>)`: The answer is stored under `id`. The title is the card's heading on this step.
- `.description(impl Into<SharedString>)`: Muted text between the title and the options.
- `.option(ApprovalOption)`: Adds one choice, as `options` does for several.
- `.options(impl IntoIterator<Item = ApprovalOption>)`: Adds choices, of which one can be picked unless it takes `multiple`. A question without any needs `allow_custom`, or it can't be answered.
- `.multiple(bool)`: Takes any number of options, shown as checkboxes, instead of one.
- `.auto_advance(bool)`: Whether picking the one option goes on to the next question, which it does by default.
- `.allow_custom(bool)`: Adds a text field for an answer in the reader's own words. Unless the question takes `multiple`, typing takes back the pick, and picking empties the field.
- `.custom_placeholder(impl Into<SharedString>)`: What the text field says while it is empty.

**`ApprovalAnswer`** What was answered to one question.

- `selected: Vec<SharedString>`: The values of the picked options.
- `custom: SharedString`: What was typed.
- `ApprovalAnswer::new(selected: impl IntoIterator<Item = impl Into<SharedString>>)`: The values of the picked options.
- `.custom(impl Into<SharedString>)`: Adds what was typed.

**`ApprovalAnswers`** is `BTreeMap<SharedString, ApprovalAnswer>`: Answers by the id of their question.

**`ApprovalStatus`** Where a decision stands.

- `Pending` (default): Waits for an answer.
- `Submitting`: The answer is on its way. The form shows, but takes no input.
- `Approved`: Settled, with a green badge and a check mark.
- `Rejected`: Settled, with a red badge and a cross.
- `ChangesRequested`: Settled, with an amber badge and a check mark.
- `Answered`: Settled, with a green badge that says "Response submitted" and a check mark.

**`ApprovalCardLabels`** The card's own texts, for translation.

- `title: SharedString`: Heading of a card that has neither a title nor questions, "Approval required" by default.
- `approve: SharedString`: Text of the button that approves, "Approve" by default.
- `submit: SharedString`: Text of the button that submits the last question, "Submit response" by default.
- `request_changes: SharedString`: Text of the button from `on_request_changes`, "Request changes" by default.
- `reject: SharedString`: Text of the button from `on_reject`, "Reject" by default.
- `dismiss: SharedString`: Name and tooltip of the cross from `on_dismiss`, "Dismiss" by default.
- `previous_question: SharedString`: Name and tooltip of the arrow back, "Previous question" by default.
- `next_question: SharedString`: Name and tooltip of the arrow forward, "Next question" by default.
- `custom_placeholder: SharedString`: Shown in an empty text field, "Add another response…" by default. A question can have its own.
- `question_progress: SharedString`: Read out for the row of dots, "Question {current} of {total}" by default.
- `step_count: SharedString`: Count at the top of a card with more than one question, "{current}/{total}" by default.
- `input_required: SharedString`: Badge of a card without questions while it waits, "Input required" by default.
- `submitting: SharedString`: Badge of a card without questions while the answer is on its way, "Submitting" by default.
- `approved: SharedString`: Badge of an approved card, and its text unless it has a `result`, "Approved" by default.
- `rejected: SharedString`: Badge of a rejected card, and its text unless it has a `result`, "Rejected" by default.
- `changes_requested: SharedString`: Badge once changes are requested, and the text without a `result`, "Changes requested" by default.
- `answered: SharedString`: Badge once questions are answered, and the text without a `result`, "Response submitted" by default.

</details>

## Chat App

A whole chat with an agent, put together from the parts below.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/chat-app.still.webp" width="640" alt="Chat App, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/chat-app.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/chat-app.webp) · `beui::chat_app` · feature `chat-app` · difference 0.31, at worst 10.81

```rust
use beui::{animated_sidebar::*, chat_app::ChatApp, message::*, prelude::*, prompt_input::*};
type Said = (usize, MessageFrom, SharedString);
fn app(messages: std::rc::Rc<Vec<Said>>) -> impl IntoElement {
    let ids: Vec<_> = messages.iter().map(|(id, ..)| *id).collect();
    ChatApp::new("chat")
        .h_full()
        .child(
            AnimatedSidebar::new()
                .collapsible(SidebarCollapsible::Offcanvas)
                .child(AnimatedSidebarContent::new().child(text("Conversations"))),
        )
        .child(
            AnimatedSidebarInset::new()
                .child(AnimatedSidebarTrigger::new("toggle").child(lucide::PANEL_LEFT))
                .child(MessageScroller::new("messages").flex_1().messages(
                    ids,
                    move |index, _, _| {
                        let (_, from, words) = &messages[index];
                        Message::new("message", *from).child(
                            MessageContent::new()
                                .child(MessageBubble::new("bubble").child(text(words.clone()))),
                        )
                    },
                ))
                .child(
                    PromptInput::new("prompt")
                        .on_submit(|prompt, _, _, _| println!("{prompt}")),
                ),
        )
}
```

> Chat App's page and sidebar are as high as the chat. In beUI they are as high as the window unless the app restyles them, which pushes the prompt out of a smaller chat.

<details><summary>All options</summary>

**`ChatApp`** The frame of a chat with an agent: a rounded box with a sidebar and the conversation beside it,
made of the parts of an `AnimatedSidebarProvider`.

While the box itself is narrower than 600px the sidebar folds away, and it comes back once there
is room. The user can still open or fold it at either size. In a window narrower than 768px the
sidebar is a sheet, as `AnimatedSidebarProvider` says.

It is as wide as its parent and as high as its content; give it a height. The sidebar and the
page fill it.

Give the `MessageScroller` another id for each
conversation, such as `("messages", conversation)`, so that each opens at its end.

Takes GPUI's style methods and children.

- `ChatApp::new(id: impl Into<ElementId>)`: An empty box with a border, whose children are the parts of an `AnimatedSidebarProvider`. Whether the sidebar is open is kept under `id`, so it must be unique among its siblings.
- `.sidebar_width(impl Into<Pixels>)`: The width of the sidebar, 272px by default.
- `.sidebar_icon_width(impl Into<Pixels>)`: The width of the sidebar as a rail of icons, 68px by default.
- `.sidebar_mobile_width(impl Into<Pixels>)`: The width of the sheet of a narrow window, 288px by default.
- `.collapse_sidebar_below(impl Into<Pixels>)`: The box folds the sidebar away while it is narrower than this, 600px by default. It never does while `open` is given.
- `.open(bool)`: Whether the sidebar is expanded, for controlled use.
- `.default_open(bool)`: Whether the sidebar starts expanded, which it does by default if there is room.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when the user or the width of the box expands or collapses the sidebar.
- `.open_mobile(bool)`: Whether the sheet of a narrow window is open, for controlled use.
- `.default_open_mobile(bool)`: Whether the sheet of a narrow window starts open.
- `.on_open_mobile_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when the user opens or closes the sheet of a narrow window.
- `.labels(AnimatedSidebarLabels)`: Replaces the names that the parts have for assistive technology.

</details>

## Citations

Numbers in the text and the list of sources they stand for.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/citations.still.webp" width="640" alt="Citations, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/citations.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/citations.webp) · `beui::citations` · feature `citations` · difference 0.09, at worst 0.60

```rust
use beui::citations::Citation;
Citation::new("first", 1).source("answer-1", "motion");
```

<details><summary>All options</summary>

**`Citations`** Sources under a button that counts them and folds them away.

```rust
use beui::citations::{Citation, CitationItem, Citations, CitedText};
CitedText::new("answer-1")
    .text("Springs carry their speed along ")
    .citation(Citation::new("1", 1).source("answer-1", "motion"))
    .text(".");
Citations::new("sources")
    .id_prefix("answer-1")
    .citation(CitationItem::new("motion", "Motion docs").url("https://motion.dev/docs"));
```

Takes GPUI's style methods.

- `Citations::new(id: impl Into<ElementId>)`: An empty list, folded under its button. Whether it is open is kept under `id`, so it must be unique among its siblings. Markers use `id_prefix` instead.
- `.citation(CitationItem)`: Adds a source. They are numbered from 1.
- `.citations(impl IntoIterator<Item = CitationItem>)`: Adds sources, numbered on from those that are already there.
- `.title(impl Into<SharedString>)`: What the button says, "Sources" by default.
- `.open(bool)`: Whether the list shows, for controlled use.
- `.default_open(bool)`: Whether the list shows at first when it keeps that state itself.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called when the list opens or closes, or asks to when controlled.
- `.id_prefix(impl Into<SharedString>)`: What `Citation`s call this list by. Must be unique in the app.
- `.scroll_area(&ScrollHandle)`: The scroll area this is in, so that a marker can bring its row into view.

**`CitedText`** A paragraph with `Citation`s between its words. It wraps like any text.

```rust
use beui::{
    citations::{Citation, CitedText},
    prelude::*,
};
CitedText::new("answer-1")
    .type_sm()
    .text("It keeps its speed ")
    .citation(Citation::new("1", 1).source("answer-1", "motion"))
    .text(" when interrupted.");
```

Takes GPUI's style methods.

- `CitedText::new(id: impl Into<ElementId>)`: An empty paragraph; add its parts in reading order. `id` lets a screen reader read the text, and must be unique among its siblings. It doesn't cover the markers, whose own ids must differ from those in the paragraphs beside it.
- `.text(impl Into<SharedString>)`: Adds words. Put a space before a marker, as around any word.
- `.citation(Citation)`: Adds a marker after the parts so far. A full stop right after it stays on the marker's line.

**`CitationFavicon`** The icon of a page's site, or a globe while there is none to show.

Takes GPUI's style methods.

- `CitationFavicon::new(url: Option<SharedString>)`: The icon at `/favicon.ico` of the site `url` belongs to, 16px in a 20px slot. A globe for `None`, an address that isn't on the web, or an app without an HTTP client.
- `.icon(Icon)`: Shows this icon instead of the site's or the globe.

**`CitationList`** The list of a `Citations` by itself, always open.

```rust
use beui::citations::{CitationItem, CitationList};
CitationList::new("sources")
    .id_prefix("answer-1")
    .citations([CitationItem::new("handbook", "Design handbook")]);
```

Takes GPUI's style methods.

- `CitationList::new(id: impl Into<ElementId>)`: An empty list. Which source is lit is kept under `id`, so it must be unique among its siblings. Markers use `id_prefix` instead.
- `.citation(CitationItem)`: Adds one source, with the next number.
- `.citations(impl IntoIterator<Item = CitationItem>)`: Adds sources, which are numbered from 1.
- `.id_prefix(impl Into<SharedString>)`: What `Citation`s call this list by. Must be unique in the app.
- `.highlighted(impl Into<SharedString>)`: Lights the row of this source, instead of the one a marker led to.
- `.scroll_area(&ScrollHandle)`: The scroll area this is in, so that a marker can bring its row into view.

**`CitationStack`** The icons of some sources, overlapping.

Takes GPUI's style methods.

- `CitationStack::new(citations: impl IntoIterator<Item = CitationItem>)`: One icon for each source, in their order, up to `limit`. They can't be clicked and say nothing to screen readers.
- `.limit(usize)`: The most icons to show, 3 by default.

**`Citation`** A number in an answer that leads to its source. Pressing it opens the `Citations` with the
same prefix and lights the row. Put it in a `CitedText` to have it flow with the words.

Takes GPUI's style methods.

- `Citation::new(id: impl Into<ElementId>, index: usize)`: `index` is the number it shows: the place of its source in the list, from 1.
- `.source(id_prefix: impl Into<SharedString>, citation_id: impl Into<SharedString>)`: Where it leads: the `Citations::id_prefix` of the list and the id of the item.
- `.aria_label(impl Into<SharedString>)`: Names it for assistive technology, "View citation 1" by default. Include the number, so that people can say what they see.

**`CitationItem`** A source.

- `CitationItem::new(id: impl Into<SharedString>, title: impl Into<SharedString>)`: `id` must be unique in the list. Markers name it to lead here.
- `.domain(impl Into<SharedString>)`: Muted text after the title, such as the site's host.
- `.url(impl Into<SharedString>)`: Makes the row open this page, and shows its site's icon if the app has an HTTP client. Only `http`, `https` and `mailto` addresses open.
- `.icon(Icon)`: Shows this instead of the site's icon, such as a document for what isn't on the web.

</details>

## Code Block

Code with syntax colors, which may still be growing.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/code-block.still.webp" width="640" alt="Code Block, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/code-block.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/code-block.webp) · `beui::code_block` · feature `code-block` · difference 0.12, at worst 2.92

```rust
use beui::code_block::{CodeBlock, CodeLanguage};
CodeBlock::new("summary", "let total = items.len();")
    .language(CodeLanguage::Typescript)
    .filename("summarize.ts")
    .highlight_lines([1]);
```

> Code Block wraps with wrap. In beUI min-w-max keeps the lines long, against its own description.

<details><summary>All options</summary>

**`CodeBlock`** Code with syntax colors under a row with its file, language, status and a copy button.

While it is `Streaming` it scrolls along with new lines. Only
the lines in view are laid out, so long code stays cheap.

Takes GPUI's style methods.

- `CodeBlock::new(id: impl Into<ElementId>, code: impl Into<SharedString>)`: Shows `code` as finished TypeScript with line numbers and a copy button. Scrolling and copying are kept under `id`, so it must be unique among its siblings.
- `.language(CodeLanguage)`: What the code is colored as and called in the header, `CodeLanguage::Typescript` by default.
- `.filename(impl Into<SharedString>)`: Shown at the start of the header, cut off with an ellipsis if it is too long. It doesn't pick the language.
- `.status(CodeBlockStatus)`: Whether code is still arriving, `CodeBlockStatus::Complete` by default.
- `.show_line_numbers(bool)`: Whether lines are numbered. They are by default.
- `.highlight_line(usize)`: A line to tint, counted from 1.
- `.highlight_lines(impl IntoIterator<Item = usize>)`: Lines to tint, counted from 1.
- `.max_height(impl Into<Pixels>)`: How tall the code gets before it scrolls, in pixels. 280 by default.
- `.wrap(bool)`: Wraps long lines instead of scrolling sideways.
- `.copyable(bool)`: Whether there is a copy button. There is by default.
- `.on_copy(impl Fn(&mut Window, &mut App))`: Runs instead of copying when the copy button is pressed. The button then shows even with `copyable(false)`.
- `.labels(CodeBlockLabels)`: Replaces the status texts and the names of the copy button, for translation.

**`CodeLanguage`** What a piece of code is written in, for its colors.

- `Bash` (default): Shell commands.
- `Diff`: A patch, whose added and removed lines have their own colors.
- `Json`: JSON.
- `Text`: No colors.
- `Tsx`: TypeScript with JSX, also for plain JavaScript.
- `Typescript`: TypeScript.

**`CodeBlockStatus`** Whether the code is still being written. It changes the status in the header and whether the
block scrolls along.

- `Streaming`: Code is still arriving. The block follows it.
- `Complete` (default): All of the code is there. The block stays where the reader scrolled it.

**`CodeBlockLabels`** The words of a `CodeBlock`.

- `writing: SharedString`: The status beside the spinner while code is streaming, "Writing" by default.
- `ready: SharedString`: The status beside the check once the code is complete, "Ready" by default.
- `copy: SharedString`: Name and tooltip of the copy button, "Copy code" by default.
- `copied: SharedString`: Name and tooltip of the copy button right after it was pressed, "Copied" by default.

</details>

## Context Meter

How much of a model's context is used, and by what.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/context-meter.still.webp" width="640" alt="Context Meter, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/context-meter.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/context-meter.webp) · `beui::context_meter` · feature `context-meter` · difference 0.84, at worst 1.41

```rust
use beui::{
    context_meter::{ContextMeter, ContextSegment},
    prelude::*,
};
ContextMeter::new("context", 200_000)
    .segment(ContextSegment::new("system", "System prompt", 6_200))
    .segment(ContextSegment::new("messages", "Messages", 84_000))
    .on_compact(|_, _| println!("summarize the conversation"));
```

> Context Meter counts its tokens up when it opens. beUI wants that, but its number is set at once because an effect runs again.

> Context Meter shows no label again after compacting while the pointer rests on the button. beUI shows it again.

<details><summary>All options</summary>

**`ContextMeter`** A pill with a ring that shows how much of a model's context window a chat uses. Pressed, the
pill itself grows into a breakdown of what fills it, over what is around it.

The app counts the tokens: pass the segments in, and shrink them when it compacts.

Takes GPUI's style methods.

- `ContextMeter::new(id: impl Into<ElementId>, limit: u64)`: `limit` is the size of the context window in tokens.
- `.segment(ContextSegment)`: Adds one part of what fills the context window, after those that are already there.
- `.segments(impl IntoIterator<Item = ContextSegment>)`: What fills the context window, in the order it is shown. The meter shows the sum.
- `.warn_at(f32)`: The share of the window, from 0 to 1, from where it has the warning color. 0.8 by default.
- `.danger_at(f32)`: The share of the window, from 0 to 1, from where it has the danger color. 0.95 by default.
- `.on_compact(impl Fn(&mut Window, &mut App))`: Adds a button to the panel, which calls this to make room.
- `.compacting(bool)`: Whether room is being made: the button spins and takes no press. Shows nothing without `on_compact`.
- `.format_tokens(impl Fn(u64) -> S) where S: Into<SharedString>`: Writes a number of tokens. 42.1k by default.
- `.side(Side)`: Which way it opens: up with `Side::Top`, the default, and down with `Side::Bottom`.
- `.align(Align)`: The edge of the pill that stays in place as it grows: the left one by default, and the right one with `Align::End`.
- `.labels(ContextMeterLabels)`: Replaces every text of the pill and its panel, for translation. The names of the segments come with the segments.

**`ContextSegment`** A part of what fills the context window.

- `ContextSegment::new(key: impl Into<SharedString>, label: impl Into<SharedString>, tokens: u64)`: `key` tells the segment from the others and stays the same while its size changes.

**`Align`** How a panel lines up with its anchor along that side: at its left or top end, in the middle, or at
its right or bottom end.

- `Start` (default), `Center`, `End`

**`Side`** The side of an anchor a panel goes on.

- `Top`, `Right`, `Bottom` (default), `Left`

**`ContextMeterLabels`** The texts of a `ContextMeter`. `{percent}`, `{used}` and `{limit}` stand for its numbers.

- `trigger: SharedString`: Names the pill for assistive technology. "Context window: {percent}% used, {used} of {limit} tokens" by default.
- `collapse: SharedString`: Names the header of the open panel, which closes it. "Hide context breakdown" by default.
- `tokens: SharedString`: Goes after the number of tokens used. "/ {limit} tokens" by default.
- `free: SharedString`: Last in the panel's list, for what is left of the limit, "Free" by default.
- `warning: SharedString`: Shown at the bottom of the panel in the warning color, "Nearing the limit. Compact to free up space." by default.
- `danger: SharedString`: Takes the warning's place in the danger color, "Almost full. Older messages may be dropped." by default.
- `warning_reached: SharedString`: Read out when the warning or danger color is reached. "Context window {percent}% full" by default.
- `compact: SharedString`: Name and tooltip of the button of `on_compact`, "Compact" by default.
- `compacting: SharedString`: Name and tooltip of the compact button while `compacting` is on, "Compacting" by default.

</details>

## File Diff

The changes to a file, line by line.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/file-diff.still.webp" width="640" alt="File Diff, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/file-diff.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/file-diff.webp) · `beui::file_diff` · feature `file-diff` · difference 0.05, at worst 0.72

```rust
use beui::file_diff::{FileDiff, FileDiffLine, FileDiffStatus};
FileDiff::new("runner", "src/runner.ts")
    .status(FileDiffStatus::Complete)
    .lines([
        FileDiffLine::removed("1", "return execute(task);").old_line(19),
        FileDiffLine::added("2", "return await execute(task);").new_line(19),
    ]);
```

> File Diff makes room for line numbers of five digits and more. In beUI they run into each other.

<details><summary>All options</summary>

**`FileDiff`** The changes to one file, with syntax colors, under a row that counts them and folds them away.

While it is `Streaming` it scrolls along with new lines. It opens
when streaming starts and folds once it is complete.

Takes GPUI's style methods.

- `FileDiff::new(id: impl Into<ElementId>, file: impl Into<SharedString>)`: `id` is unique among its siblings: whether the diff is open and its scroll position are kept under it. `file` is the name or path to show.
- `.line(FileDiffLine)`: Adds a line at the bottom.
- `.lines(impl IntoIterator<Item = FileDiffLine>)`: Adds lines at the bottom, after those there are.
- `.status(FileDiffStatus)`: `FileDiffStatus::Streaming` by default: a finished diff keeps its spinner until this is `FileDiffStatus::Complete`.
- `.open(bool)`: Makes it controlled: the lines show exactly while this is `true`. Streaming and completing then only ask through `on_open_change`.
- `.default_open(bool)`: Whether the lines show at first when the diff keeps that state itself. They do by default.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called when the lines show or fold, or ask to when controlled.
- `.collapse_on_complete(bool)`: Whether it folds when it is complete. It does by default.
- `.max_height(impl Into<Pixels>)`: How tall the lines get before they scroll, in pixels. 220 by default.
- `.language(CodeLanguage)`: The language that the lines are colored as, `CodeLanguage::Typescript` by default.
- `.copy_text(impl Into<SharedString>)`: Shows a copy button, while the pointer is over the lines, that puts this on the clipboard.
- `.on_copy(impl Fn(&mut Window, &mut App))`: Runs when the copy button is pressed, and nothing is copied then. It shows the button also without a `copy_text`.
- `.labels(FileDiffLabels)`: Replaces the diff's own texts, which are in English by default.

**`FileDiffLine`** One line of a `FileDiff`.

- `FileDiffLine::new(id: impl Into<SharedString>, content: impl Into<SharedString>)`: An unchanged line. `id` must be unique in the diff and stay the same while lines are added. `content` is the code without a + or − in front.
- `FileDiffLine::added(id: impl Into<SharedString>, content: impl Into<SharedString>)`: An added line, with a + and a green tint. Arguments as in `new`.
- `FileDiffLine::removed(id: impl Into<SharedString>, content: impl Into<SharedString>)`: A removed line, with a − and a red tint. Arguments as in `new`.
- `.kind(FileDiffLineKind)`: Whether the line was added, removed or left alone, `FileDiffLineKind::Context` by default.
- `.old_line(usize)`: Its number in the old file, for the first column, which is empty without it.
- `.new_line(usize)`: Its number in the new file, for the second column, which is empty without it.

**`CodeLanguage`** What a piece of code is written in, for its colors.

- `Bash` (default): Shell commands.
- `Diff`: A patch, whose added and removed lines have their own colors.
- `Json`: JSON.
- `Text`: No colors.
- `Tsx`: TypeScript with JSX, also for plain JavaScript.
- `Typescript`: TypeScript.

**`FileDiffStatus`** Whether a `FileDiff` still gets lines.

- `Streaming` (default): Lines are still arriving. The diff scrolls along with them, and a spinner turns in its header.
- `Complete`: All lines are there. A check replaces the spinner, and a diff that was streaming folds by default.

**`FileDiffLineKind`** What a change did to a line, which decides its sign and its tint.

- `Added`: Has a + and a green tint, and counts as an addition in the header.
- `Removed`: Has a − and a red tint, and counts as a deletion in the header.
- `Context` (default): An unchanged line around the changes, without a sign or a tint.

**`FileDiffLabels`** The diff's own texts, for translation.

- `applying: SharedString`: Read out after the file's name by screen readers while lines arrive, "Applying changes" by default.
- `applied: SharedString`: Read out after the file's name by screen readers once all lines are there, "Changes applied" by default.
- `changes: SharedString`: Name of the lines for screen readers, "File changes" by default.
- `copy: SharedString`: Tooltip and name of the copy button, "Copy diff" by default.
- `copied: SharedString`: Tooltip and name of the copy button for a moment after it was pressed, "Copied" by default.

</details>

## Image Generation

A picture that is being made, from the wait to the result.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/image-generation.still.webp" width="640" alt="Image Generation, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/image-generation.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/image-generation.webp) · `beui::image_generation` · feature `image-generation` · difference 0.17, at worst 0.22

```rust
use beui::{image_generation::*, prelude::*};
ImageGeneration::new("cover")
    .prompt("a quiet mountain landscape at sunset")
    .status(ImageGenerationStatus::Refining)
    .child(gpui::img("preview.png").size_full());
```

<details><summary>All options</summary>

**`ImageGeneration`** A place for a picture that is being made. It has its final size from the start, shows a field
of drifting dots that follow the pointer, lets the picture come through as it is refined, and
says below how far it is.

The child is the picture. It should fill its place: `gpui::img(..).size_full()` with
`object_fit(ObjectFit::Cover)`. `Styled` applies to the whole component.

Takes GPUI's style methods and children.

- `ImageGeneration::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: the state of its animations is kept under it. Add the picture as a child.
- `.status(ImageGenerationStatus)`: How far the picture is, `ImageGenerationStatus::Generating` by default.
- `.aria_label(impl Into<SharedString>)`: Describes the picture to assistive technology, instead of the status and the prompt.
- `.prompt(impl Into<SharedString>)`: The prompt, shown in quotes under the status.
- `.resolution(impl Into<SharedString>)`: The badge in the corner, "1024 × 1024" by default. Nothing shows for an empty text.
- `.aspect_ratio(f32)`: Width divided by height, 1 by default.
- `.fluid(bool)`: Fills its container instead of being at most 208px wide.
- `.interactive(bool)`: Whether the dots follow the pointer, which they do by default.
- `.status_text(impl Into<SharedString>)`: What it says instead of the name of the current status.
- `.show_status(bool)`: Whether the status shows under the picture, which it does by default.
- `.on_retry(impl Fn(&mut Window, &mut App))`: Adds a button to try again, which shows when the status is an error.
- `.labels(ImageGenerationLabels)`: Replaces the texts for each status, which are in English by default. `status_text` wins over them.

**`ImageGenerationStatus`** How far a picture has come.

- `Queued`: Waits for its turn. Looks like `Generating` but for the text.
- `Generating` (default): Drifting dots hide the picture.
- `Refining`: The picture shows through the dots, still blurred.
- `Complete`: The picture alone, sharp and at full strength, with a check at the status.
- `Error`: The picture faded and without dots, a red status, and a retry button if there is an `on_retry`.

**`ImageGenerationLabels`** The component's own texts, for translation.

- `queued: SharedString`: Shown under the picture while it is queued, "Waiting to generate" by default.
- `generating: SharedString`: Shown under the picture while it is generated, "Generating image" by default.
- `refining: SharedString`: Shown under the picture while it is refined, "Refining details" by default.
- `complete: SharedString`: Shown under the picture once it is complete, "Image ready" by default.
- `error: SharedString`: Shown in red under the picture when it failed, "Generation failed" by default.
- `label_with_prompt: SharedString`: Names the picture for screen readers if it has a prompt and no `aria_label`, "{status}: {prompt}" by default.
- `quoted_prompt: SharedString`: Writes the prompt under the status, "“{prompt}”" by default.
- `retry: SharedString`: Text of the button that `on_retry` adds, "Try again" by default.

</details>

## Message

A row of a conversation: avatar, bubble, header and footer, on the side of who wrote it.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/message.still.webp" width="640" alt="Message, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/message.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/message.webp) · `beui::message` · feature `message` · difference 0.33, at worst 0.51

```rust
use beui::{
    message::{Message, MessageBubble, MessageContent, MessageFrom},
    prelude::*,
};
Message::new("question", MessageFrom::User).child(
    MessageContent::new()
        .child(MessageBubble::new("bubble").child(text("What comes first?").id("text"))),
);
```

<details><summary>All options</summary>

**`Message`** A row of a conversation: an optional `MessageAvatar` and a `MessageContent` with a
`MessageBubble`, which is the one of `message_bubble`. Rows of the
user are at the end of the line and those of the assistant at the start, and the bubbles,
headers and footers in them go along. One that is removed is gone at once, as in beUI without an
`AnimatePresence` around it.

Takes GPUI's style methods and children.

- `Message::new(id: impl Into<ElementId>, from: MessageFrom)`: `from` decides its side of the row and its name for assistive technology. `id` is unique among its siblings and stays with the message.
- `.animate_in(bool)`: Rises into place once, when it first appears.
- `.continued(bool)`: Whether it follows a message of the same speaker, which tightens the corner between their bubbles so that both read as one turn. A `MessageGroup` sees to that itself.
- `.aria_label(impl Into<SharedString>)`: Its name for assistive technology. "user message" or "assistant message" by default.

**`MessageGroup`** Messages under each other. For a conversation that scrolls, give them to a `MessageScroller`
instead, which draws only those in view.

```rust
use beui::{
    message::{Message, MessageFrom, MessageGroup, MessageSpacing},
    prelude::*,
};
MessageGroup::new()
    .spacing(MessageSpacing::Default)
    .message(Message::new("question", MessageFrom::User).child(text("What comes first?")));
```

Takes GPUI's style methods and children.

- `MessageGroup::new()`: An empty group with 6px between its messages.
- `.spacing(MessageSpacing)`: The space between messages: 6px for `Compact`, which it is by default, and 16px for `Default`.
- `.message(Message)`: Adds a message under the others. One of the same speaker as the last reads as part of the same turn, as with `Message::continued`.
- `.messages(impl IntoIterator<Item = Message>)`: Adds many messages, each as `message` does.

**`MessageAvatar`** A round picture or icon beside a message. Icons in it are usually 14px, `.size_3p5()`.

```rust
use beui::{message::MessageAvatar, prelude::*};
MessageAvatar::new().child(lucide::BOT.size_3p5());
```

Takes GPUI's style methods and children.

- `MessageAvatar::new()`: An empty circle of 28px in the muted color. Give it an `image`, or an icon or initials as a child.
- `.hidden(bool)`: Keeps its place but shows nothing, so that messages of one turn stay in line.
- `.image(impl Into<ImageSource>)`: A picture that fills the circle.

**`MessageContent`** The column beside the avatar: a header, one or more bubbles, and a footer.

Takes GPUI's style methods and children.

- `MessageContent::new()`: Starts out empty. It shows the children it is given.

**`MessageHeader`** Small text over a bubble, such as the speaker's name and the time.

Takes GPUI's style methods and children.

- `MessageHeader::new()`: Starts out empty. It shows the children it is given.

**`MessageFooter`** Small text under a bubble, such as whether it was delivered.

Takes GPUI's style methods and children.

- `MessageFooter::new()`: Starts out empty. It shows the children it is given.

**`MessageMarker`** A note between messages, such as a date.

Takes GPUI's style methods and children.

- `MessageMarker::new()`: Starts out empty. It shows the children it is given.

**`MessageTyping`** Three dots that bob while a reply is on its way.

```rust
use beui::message::MessageTyping;
MessageTyping::new("typing");
```

- `MessageTyping::new(id: impl Into<ElementId>)`: Three small dots in the text color, for a bubble or a row of their own. `id` is unique among its siblings.
- `.aria_label(impl Into<SharedString>)`: What assistive technology reads for the dots. "Responding" by default.

**`MessageSide`** Which side of a conversation a message is on.

- `Start` (default): On the left: the other side, such as the assistant.
- `End`: On the right: the user of the app.

Also `MessageBubble`, `MessageBubbleCollapsible`, `MessageBubbleGroup`, `MessageBubbleVariant`, `MessageSpacing`: see [Message Bubble](agents.md#message-bubble).

Also `MessageFrom`, `MessageScroller`, `TranscriptEntry`: see [Message Scroller](agents.md#message-scroller).

</details>

## Message Bubble

The bubble alone, for a chat with a layout of its own. `message` has it too.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/message-bubble.still.webp" width="640" alt="Message Bubble, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/message-bubble.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/message-bubble.webp) · `beui::message_bubble` · feature `message-bubble` · difference 0.28, at worst 0.33

```rust
use beui::{
    message_bubble::{MessageBubble, MessageBubbleVariant, MessageSide},
    prelude::*,
};
MessageBubble::new("question")
    .variant(MessageBubbleVariant::Solid)
    .align(MessageSide::End)
    .child(text("What should the first release include?").id("text"));
```

> Source links in a message look as they do elsewhere. In beUI a stylesheet rule of the bubble for links also underlines the titles and numbers of sources.

<details><summary>All options</summary>

**`MessageBubble`** What somebody said, on a surface as wide as its text.

For a row with an avatar, a header or a footer, put it in a `Message` of `beui::message`, which
exports this type again. The bubble is then on the side of who wrote it by itself.

Give its `text` an `id`, or assistive technology won't read it. Its styles apply to that
surface. It is a button with `on_click` and a link
with `href`.

Takes GPUI's style methods and children.

- `MessageBubble::new(id: impl Into<ElementId>)`: A bubble without content, up to 82% as wide as its parent. `id` is unique among its siblings.
- `.variant(MessageBubbleVariant)`: The fill, border and text color, `MessageBubbleVariant::Soft` by default.
- `.align(MessageSide)`: The side it is on. By default that of the message around it, or the start.
- `.animate_in(bool)`: Pops in once, when it first appears.
- `.continued(bool)`: Whether it follows a bubble of the same speaker, which tightens the corner between them. A `MessageBubbleGroup` sees to that itself.
- `.href(impl Into<SharedString>)`: Makes it a link, which opens in the system's browser unless there is an `on_click`. Only `http`, `https` and `mailto` addresses open.
- `.on_click(impl Fn(&ClickEvent, &mut Window, &mut App))`: Makes it a button, and is called when it is clicked or Enter or Space is pressed. With an `href` it stays a link, which this handles instead of the browser.
- `.aria_label(impl Into<SharedString>)`: Names a button or a link for assistive technology. Does nothing without `on_click` or `href`.

**`MessageBubbleCollapsible`** Long text that is cut after a few lines until it is asked for in full.

Give it plain text with `paragraph`, which it cuts with an ellipsis. It can
have children instead, which it cuts at the same height.

```rust
use beui::{message_bubble::MessageBubbleCollapsible, prelude::*};
MessageBubbleCollapsible::new("summary")
    .collapsed_lines(3)
    .paragraph(text("The release is ready for a focused rollout."))
    .paragraph(text(
        "Before publishing, run the accessibility suite once more.",
    ));
```

Takes GPUI's style methods and children.

- `MessageBubbleCollapsible::new(id: impl Into<ElementId>)`: Shows four lines and a button for the rest, which is there also when the text fits. `id` is unique among its siblings, and whether it is open is kept under it.
- `.open(bool)`: Makes it controlled: the full text shows exactly while this is `true`.
- `.default_open(bool)`: Whether the full text shows at first.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when the button is pressed.
- `.collapsed_lines(usize)`: Lines shown while collapsed. 4 by default.
- `.paragraph(Text)`: Adds a paragraph of text. All paragraphs share the lines that show while collapsed.
- `.paragraphs(impl IntoIterator<Item = Text>)`: Adds many paragraphs, each as `paragraph` does.
- `.paragraph_gap(impl Into<Pixels>)`: The space between paragraphs. 8px by default.
- `.more_label(impl Into<SharedString>)`: The button's text while collapsed. "Show more" by default.
- `.less_label(impl Into<SharedString>)`: The button's text while expanded. "Show less" by default.

**`MessageBubbleGroup`** Bubbles under each other. One that follows a bubble on the same side reads as part of the same
turn: the corner between them is tight.

```rust
use beui::{
    message_bubble::{MessageBubble, MessageBubbleGroup},
    prelude::*,
};
MessageBubbleGroup::new()
    .bubble(MessageBubble::new("first").child(text("Done.")))
    .bubble(MessageBubble::new("second").child(text("Anything else?")));
```

Takes GPUI's style methods.

- `MessageBubbleGroup::new()`: An empty group with 6px between its bubbles.
- `.spacing(MessageSpacing)`: The space between bubbles: 6px for `Compact`, which it is by default, and 12px for `Default`.
- `.bubble(MessageBubble)`: Adds a bubble under the others. After one on the same side its near corner is tight.
- `.bubbles(impl IntoIterator<Item = MessageBubble>)`: Adds many bubbles, each as `bubble` does.

**`MessageSide`** Which side of a conversation a message is on.

- `Start` (default): On the left: the other side, such as the assistant.
- `End`: On the right: the user of the app.

**`MessageBubbleVariant`** The fill, border and text color of a `MessageBubble`.

- `Solid`: The primary color, with text in its foreground color.
- `Soft` (default): The muted color, without a border.
- `Tint`: Looks the same as `Soft`.
- `Outline`: The color of the page inside a thin border.
- `Ghost`: No surface: the text stands on the page, as wide as there is room.
- `Danger`: Red text on a faint red, for a message that failed.

**`MessageSpacing`** The gap between the bubbles of a `MessageBubbleGroup` or the messages of a group.

- `Compact` (default): 6px.
- `Default`: 12px between bubbles and 16px between messages.

</details>

## Message Scroller

The conversation, which stays at the end while an answer streams in.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/message-scroller.still.webp" width="640" alt="Message Scroller, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/message-scroller.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/message-scroller.webp) · `beui::message_scroller` · feature `message-scroller` · difference 0.24, at worst 0.37

```rust
use beui::{message_scroller::MessageScroller, prelude::*};
struct ChatMessage {
    id: usize,
    text: SharedString,
}
fn conversation(messages: std::rc::Rc<Vec<ChatMessage>>) -> impl IntoElement {
    let ids: Vec<_> = messages.iter().map(|message| message.id).collect();
    MessageScroller::new("conversation")
        .messages(ids, move |index, _, _| {
            let message = &messages[index];
            div().child(text(message.text.clone()))
        })
        .gap(px(16.))
        .padding(px(12.), px(16.))
}
```

> Message Scroller stays at the end when the view itself gets smaller, and starts there. beUI loses the end when the prompt grows and shows the top for one frame.

> Message Scroller marks the last tick after "jump to latest", and keeps the place of the reader. beUI leaves the old tick marked; there, rows that grow above the view push what is being read, and fast output outruns the scroll.

<details><summary>All options</summary>

**`MessageScroller`** A conversation that scrolls. It stays at the end while messages stream in, stops following when
the reader scrolls up, and offers a button back to the latest message then.

It draws only the messages in view, so it takes thousands of them. What a reader unfolded stays
so while the message exists, and entrances don't play again. In messages you draw yourself, keep
such state with `use_message_state`. GPUI forgets other keyed state once a message is far out
of view.

It fills its parent, or takes the size it is given. Use another id for another conversation.
Unlike a browser it has no scrollbar.

New messages at the end are read out by assistive technology, those with `text(..).id(..)`. The
last one waits while it is `busy`, so set that while an answer streams in.

Takes GPUI's style methods.

- `MessageScroller::new(id: impl Into<ElementId>)`: A conversation without messages that follows its end. `id` is unique among its siblings, and the scroll position and what the messages remember are kept under it.
- `.messages(ids: impl IntoIterator<Item = impl Into<ElementId>>, render: impl Fn(usize, &mut Window, &mut App) -> E) where E: IntoElement`: The messages, as an id for each and a function that draws the one at an index. Ids must be unique and stay with their message, also when older ones are loaded in front.
- `.gap(impl Into<Pixels>)`: The space between messages, none by default.
- `.padding(x: impl Into<Pixels>, y: impl Into<Pixels>)`: The space around the messages, which scrolls along: left and right, and over and under.
- `.follow_output(bool)`: Keeps streamed output in view while the reader is near the end. On by default.
- `.follow_threshold(impl Into<Pixels>)`: The distance from the end that still counts as following. 56px by default.
- `.smooth(bool)`: Whether to scroll to growing content smoothly rather than at once. On by default.
- `.on_follow_change(impl Fn(bool, &mut Window, &mut App))`: Called with whether it follows new messages, when the reader leaves the end or comes back to it.
- `.aria_label(impl Into<SharedString>)`: Names the conversation for assistive technology. "Conversation" by default.
- `.busy(bool)`: Whether more of the last message is on its way. Assistive technology reads it out after that, rather than again with every word.
- `.rail(impl Fn(usize) -> TranscriptEntry)`: Adds a rail with a tick for each message, to preview it and to go there. `transcript` says who sent the message at an index, and what it says.
- `.rail_room(impl Into<Pixels>)`: The space for the rail on the right of the messages, in place of the padding there. 40px by default.
- `.navigation_label(impl Into<SharedString>)`: Names the rail for assistive technology. "Message navigation" by default.
- `.jump_button(bool)`: Whether to show a button back to the latest message once the reader has scrolled up. On by default.
- `.jump_label(impl Into<SharedString>)`: The tooltip and name of that button. "Jump to latest" by default.

**`TranscriptEntry`** What the rail of a `MessageScroller` shows of a message.

- `TranscriptEntry::new(from: MessageFrom, text: impl Into<SharedString>)`: `text` is the whole message as plain text. The preview takes about 56 characters of it as a title, with the answer or what follows under it.
- `TranscriptEntry::note(text: impl Into<SharedString>)`: Something that nobody said, such as a date between the messages.
- `use_message_state(key: impl Into<ElementId>, window: &mut Window, cx: &mut App, init: impl FnOnce(&mut Window, &mut Context<'_, S>) -> S) -> Entity<S>`: `Window::use_keyed_state` for a message of a `MessageScroller`, that lasts until the message is removed, also while it is out of view. Elsewhere it is the same.

**`MessageFrom`** Who sent a message.

- `User`: The person who uses the app. Their messages stand at the end of the line.
- `Assistant`: The model or anyone else who answers. Their messages stand at the start of the line.

</details>

## Prompt Input

The field for the prompt, with files, models, commands, send and stop.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/prompt-input.still.webp" width="640" alt="Prompt Input, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/prompt-input.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/prompt-input.webp) · `beui::prompt_input` · feature `prompt-input` · difference 0.06, at worst 1.27

```rust
use beui::{prelude::*, prompt_input::*};
let answering = false;
PromptInput::new("prompt")
    .actions([PromptAction::new("file", "Attach file").icon(lucide::PAPERCLIP)])
    .models([
        PromptModel::new("fast", "Fast"),
        PromptModel::new("smart", "Smart"),
    ])
    .loading(answering)
    .on_submit(|prompt, model, _, _| println!("{model:?}: {prompt}"))
    .on_stop(|_, _| println!("stop"));
```

<details><summary>All options</summary>

**`PromptInput`** Where a prompt to an agent is written. It grows with its text, sends on Enter and breaks the
line on Shift+Enter, and can have a menu of things to add, one of models, and slash commands.

`Styled` applies to the box.

It keeps its text itself and empties it when that is sent. To read or change the text at any
time, or to focus the input from code, keep a `Field` and hand it over with
`field`:

```rust
use beui::{field::Field, prelude::*, prompt_input::PromptInput};
struct Chat {
    prompt: gpui::Entity<Field>,
}
impl Chat {
    fn new(window: &mut Window, cx: &mut gpui::Context<Self>) -> Self {
        Self {
            prompt: cx.new(|cx| Field::new(window, cx)),
        }
    }
    fn suggest(&self, prompt: &str, cx: &mut App) {
        self.prompt
            .update(cx, |field, cx| field.set_text(prompt, cx));
    }
    fn composer(&self) -> PromptInput {
        PromptInput::new("prompt").field(&self.prompt)
    }
}
```

Takes GPUI's style methods.

- `PromptInput::new(id: impl Into<ElementId>)`: `id` is unique among its siblings.
- `.field(&Entity<Field>)`: Shows and edits this field instead of one of its own. It becomes `multiline`, and its placeholder is that of the `labels`.
- `.value(impl Into<SharedString>)`: The text, for controlled use: it changes only when this does, also when it is sent.
- `.default_value(impl Into<SharedString>)`: The text to start with when it isn't controlled. A `field` has its own.
- `.on_change(impl Fn(&str, &mut Window, &mut App))`: Called with the new text on every edit, but not when sending empties it.
- `.models(impl IntoIterator<Item = PromptModel>)`: The choices of the model menu, which only shows when there are any. Replaces the ones from before.
- `.model(impl Into<SharedString>)`: The selected model's value, for controlled use.
- `.default_model(impl Into<SharedString>)`: The model selected at first when it isn't controlled. Otherwise that is the first one.
- `.on_model_change(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the model's value when one is picked.
- `.action(PromptAction)`: Adds one row to the add menu, which only shows when there are any.
- `.actions(impl IntoIterator<Item = PromptAction>)`: Adds rows to the add menu, which only shows when there are any.
- `.on_action(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the action's value when one is chosen from the add menu.
- `.command(PromptCommand)`: Adds one command to those that are listed while a word that starts with a slash is typed.
- `.commands(impl IntoIterator<Item = PromptCommand>)`: Adds commands, which are listed above the input while a word that starts with a slash is typed.
- `.on_command(impl Fn(&SharedString, &mut Window, &mut App))`: Called with the command's value when one is picked, after it was written into the prompt.
- `.on_submit(impl Fn(&str, Option<&SharedString>, &mut Window, &mut App))`: Called with the trimmed prompt and the selected model on Enter or the send button. The text is empty by then, unless it is controlled. `Field::set_text` in the handler puts something else there.
- `.loading(bool)`: Shows a stop button in place of send, and sends nothing meanwhile. The button is off without an `on_stop`, and so are the menus.
- `.on_stop(impl Fn(&mut Window, &mut App))`: Called when the stop button is pressed, which only shows while `loading`.
- `.on_attach(impl Fn(&[PromptAttachment], &mut Window, &mut App))`: Called with files that are dropped on the input, and with files and pictures pasted into it. Show what is attached with `leading_action` or around the input.
- `.min_rows(usize)`: The height of the empty input in lines, 2 by default.
- `.max_rows(usize)`: How many lines the input grows to before it scrolls, 8 by default.
- `.leading_action(impl IntoElement)`: More controls, between the add menu and the model menu.
- `.placeholder(impl Into<SharedString>)`: Shown while the prompt is empty, "Ask the agent to do something…" by default. Set it after `labels`, which replaces it.
- `.labels(PromptInputLabels)`: The input's texts in another language, with the placeholder. English by default.
- `.disabled(bool)`: Fades the input, and takes no text and no dropped files. Its own menus and buttons are off.

**`PromptIcon`** An icon in the prompt input's menus: one of Lucide's, or anything else through
`draw`.

Made from `Icon` with `.into()`.

- `PromptIcon::draw(draw: impl Fn() -> E) where E: IntoElement`: Something of your own, such as a logo. It should be 16px in size.

**`PromptModel`** A model that can answer the prompt.

- `PromptModel::new(value: impl Into<SharedString>, label: impl Into<SharedString>)`: `value` is what the handlers get.
- `.icon(impl Into<PromptIcon>)`: Shown before the name, in the menu and while the model is selected.
- `.disabled(bool)`: Stops the model from being picked.

**`PromptAction`** Something the add menu does, such as attaching a file.

- `PromptAction::new(value: impl Into<SharedString>, label: impl Into<SharedString>)`: `value` is what `PromptInput::on_action` gets.
- `.description(impl Into<SharedString>)`: A muted line under the label.
- `.icon(impl Into<PromptIcon>)`: Shown before the label in the add menu. None by default.
- `.disabled(bool)`: Stops the action from being chosen.

**`PromptCommand`** A command that a slash finds.

- `PromptCommand::new(value: impl Into<SharedString>, label: impl Into<SharedString>)`: Typing `/value`, or part of it or of the label, finds the command. Picking it writes `/value ` into the prompt.
- `.description(impl Into<SharedString>)`: Muted text beside the label.
- `.icon(impl Into<PromptIcon>)`: Shown before the label in the list of commands. None by default.

**`PromptAttachment`** Something that was dropped on the prompt input or pasted into it.

- `File(PathBuf)`: The path of a file or a folder, which isn't read.
- `Image(Image)`: A picture without a file, such as a screenshot.

**`PromptInputLabels`** The prompt input's own texts, for translation.

- `placeholder: SharedString`: Shown while the prompt is empty, "Ask the agent to do something…" by default.
- `label: SharedString`: Names the text field for assistive technology, "Prompt" by default.
- `add_to_prompt: SharedString`: Tooltip and name of the plus that opens the add menu, "Add to prompt" by default.
- `choose_model: SharedString`: On the button of the model menu while no model is selected, "Choose model" by default.
- `send: SharedString`: Tooltip and name of the send button, "Send prompt" by default.
- `stop: SharedString`: Tooltip and name of the button that replaces send while `loading`, "Stop generating" by default.
- `commands: SharedString`: Names the list of slash commands for assistive technology, "Commands" by default.

</details>

## Streaming Response

An answer that is being written, then with copy, retry, rating and sources.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/streaming-response.still.webp" width="640" alt="Streaming Response, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/streaming-response.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/streaming-response.webp) · `beui::streaming_response` · feature `streaming-response` · difference 0.01, at worst 0.15

```rust
use beui::streaming_response::{ResponseText, StreamingResponse, StreamingResponseStatus};
StreamingResponse::new("answer")
    .status(StreamingResponseStatus::Complete)
    .paragraph("A list keeps its shape:")
    .list([
        "First".into(),
        ResponseText::new().text("then ").code("second"),
        ResponseText::new()
            .text("and ")
            .link("a page", "https://beui.dev"),
    ])
    .code_block("let done = true;")
    .copy_text("A list keeps its shape: ..");
```

<details><summary>All options</summary>

**`StreamingResponse`** An answer, with buttons to copy, retry and rate it and its sources once it is complete.

Give it the whole answer so far on every render. Only the lines that changed are laid out, and
only those in view are drawn, so long answers stay cheap.

Set `status` to `Streaming` while text comes in and to `Complete` after it. The
[guide](https://github.com/HenryXiaoYang/beui-for-gpui/blob/HEAD/docs/GUIDE.md#a-chat-that-streams)
has a whole chat with a task that writes the answer and a button that stops it.

Takes GPUI's style methods and children.

- `StreamingResponse::new(id: impl Into<ElementId>)`: `id` is unique among its siblings: the rating is kept under it. It is empty and streaming, without buttons.
- `.paragraph(impl Into<ResponseText>)`: Adds a paragraph. Children come after everything that is added like this.
- `.list(impl IntoIterator<Item = ResponseText>)`: Adds a list with bullets.
- `.numbered_list(impl IntoIterator<Item = ResponseText>)`: Adds a list numbered from 1.
- `.code_block(impl Into<SharedString>)`: Adds plain code in a box. For colors, add a `CodeBlock` as a child.
- `.status(StreamingResponseStatus)`: How far the answer has come. `StreamingResponseStatus::Streaming` by default, which hides the buttons and sources, so set it for an old answer too.
- `.copy_text(impl Into<SharedString>)`: Shows a button that copies this, unless it is empty.
- `.on_copy(impl Fn(&mut Window, &mut App))`: Called when the copy button is pressed, in place of copying the `copy_text`. Shows that button too.
- `.on_retry(impl Fn(&mut Window, &mut App))`: Called when the retry button is pressed, which only shows with this.
- `.source(CitationItem)`: Adds one source, which a button counts and unfolds.
- `.sources(impl IntoIterator<Item = CitationItem>)`: Adds sources, which a button counts and unfolds.
- `.sources_open(bool)`: Whether the sources show, for controlled use.
- `.default_sources_open(bool)`: Whether the sources show at first when this keeps that state itself.
- `.on_sources_open_change(impl Fn(bool, &mut Window, &mut App))`: Called when the sources show or fold, or ask to when controlled.
- `.source_id_prefix(impl Into<SharedString>)`: What `Citation`s in the text call the sources by. Must be unique in the app.
- `.feedback(Option<ResponseFeedback>)`: The rating, for controlled use.
- `.default_feedback(ResponseFeedback)`: The rating at first when this keeps it itself.
- `.on_feedback_change(impl Fn(Option<ResponseFeedback>, &mut Window, &mut App))`: Called with the new rating, or `None` when it is taken back.
- `.announce(bool)`: Whether assistive technology reads the answer out once it is complete. It does by default, if it saw it being written. A `MessageScroller` around it decides that instead.
- `.show_actions(bool)`: Whether the buttons and sources show once it is no longer streaming. They do by default.
- `.labels(StreamingResponseLabels)`: The names of the buttons in another language. English by default.

**`ResponseText`** Text with links and code in it, which may be growing. Strings turn into it.

Made from `T` with `.into()`.

- `ResponseText::new()`: Empty. Add parts in reading order with `text`, `code` and `link`.
- `.text(impl AsRef<str>)`: Adds words. They break where they have a line break.
- `.code(impl AsRef<str>)`: Adds a name from code, on a tint.
- `.link(label: impl AsRef<str>, url: impl Into<SharedString>)`: Adds a link that opens `url` in the browser.

**`StreamingResponseStatus`** How far a `StreamingResponse` has come, which decides which buttons it shows.

- `Streaming` (default): More is coming. The actions wait for the end.
- `Complete`: All of it is there. It can be copied, tried again and rated.
- `Error`: It stopped early. It can be copied and tried again, but not rated.

**`ResponseFeedback`** What a reader thinks of an answer.

- `Up`: A thumb up: it helped.
- `Down`: A thumb down: it didn't help.

**`StreamingResponseLabels`** The words of a `StreamingResponse`. `{count}` stands for the number of sources.

- `copy: SharedString`: Name of the copy button for screen readers, "Copy response" by default.
- `copied: SharedString`: Name of the copy button for screen readers just after a press, "Copied" by default.
- `retry: SharedString`: Name of the retry button for screen readers, "Retry response" by default.
- `helpful: SharedString`: Name of the thumb up for screen readers, "Helpful" by default.
- `not_helpful: SharedString`: Name of the thumb down for screen readers, "Not helpful" by default.
- `source: SharedString`: On the button that unfolds a single source, "{count} source" by default.
- `sources: SharedString`: On the button that unfolds more than one source, "{count} sources" by default.

Also `CitationItem`: see [Citations](agents.md#citations).

</details>

## Todo List

The tasks of an agent and how far they are.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/todo-list.still.webp" width="640" alt="Todo List, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/todo-list.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/todo-list.webp) · `beui::todo_list` · feature `todo-list` · difference 0.07, at worst 1.15

```rust
use beui::{prelude::*, todo_list::*};
TodoList::new("plan").title("Implementation plan").items([
    TodoItem::new("read", "Read the code").status(TodoItemStatus::Completed),
    TodoItem::new("write", "Write the fix")
        .status(TodoItemStatus::InProgress)
        .progress(40.)
        .detail("40%"),
    TodoItem::new("test", "Run the tests"),
]);
```

<details><summary>All options</summary>

**`TodoList`** An agent's plan: tasks whose marks change with their status, under a header that counts them
and folds the list.

It folds by itself once every task is completed, and opens again when there is more to do.
`Styled` applies to the card.

Takes GPUI's style methods.

- `TodoList::new(id: impl Into<ElementId>)`: An unfolded list without tasks. `id` is unique among its siblings, as whether it is folded is kept under it.
- `.item(TodoItem)`: One of the `items`.
- `.items(impl IntoIterator<Item = TodoItem>)`: Adds tasks below the ones before them.
- `.title(impl Into<SharedString>)`: The heading beside the count. "To-dos" by default, from the `labels`.
- `.open(bool)`: Whether the list is unfolded, for controlled use.
- `.default_open(bool)`: Whether it starts unfolded when it isn't controlled, which it does by default.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called with the new state when the list folds or unfolds, or asks to when controlled.
- `.collapse_on_complete(bool)`: Whether it folds once every task is completed, which it does by default. A cancelled task isn't completed.
- `.max_height(impl Into<Pixels>)`: How high the tasks may get before they scroll, 248px by default.
- `.labels(TodoListLabels)`: Replaces the list's own texts, which are English by default.

**`TodoItem`** A task of a `TodoList`.

- `TodoItem::new(id: impl Into<SharedString>, title: impl Into<SharedString>)`: `id` tells the task from the others when the list changes.
- `.status(TodoItemStatus)`: How far the task is, `TodoItemStatus::Pending` by default.
- `.progress(f32)`: How far a task in progress has come, from 0 to 100. Without it part of a ring turns, and with another status it doesn't show.
- `.detail(impl Into<SharedString>)`: Muted text at the end of the row, such as a time or a count.

**`TodoItemStatus`** How far a task of a `TodoList` is, which its mark shows.

- `Pending` (default): Not started: a dashed ring.
- `InProgress`: Under way: a ring that turns, or shows the `progress`.
- `Completed`: Done: a check, and a line through the title.
- `Cancelled`: Given up: a cross. It doesn't count as completed, so a list with one never folds by itself.

**`TodoListLabels`** The list's own texts, for translation.

- `title: SharedString`: Heading of a list without a `title`, "To-dos" by default.
- `label: SharedString`: Name of the list for screen readers, "Agent task list" by default.
- `progress: SharedString`: Read out with the heading, "{completed} of {total} tasks completed" by default.
- `empty: SharedString`: Shown while there are no tasks, "No tasks yet" by default.
- `pending: SharedString`: Read out before the title of a pending task, "Pending" by default.
- `in_progress: SharedString`: Read out before the title of a task under way, "In progress" by default.
- `completed: SharedString`: Read out before the title of a completed task, "Completed" by default.
- `cancelled: SharedString`: Read out before the title of a cancelled task, "Cancelled" by default.

</details>

## Tool Approval

Asks whether an agent may use a tool.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/tool-approval.still.webp" width="640" alt="Tool Approval, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/tool-approval.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/tool-approval.webp) · `beui::tool_approval` · feature `tool-approval` · difference 0.04, at worst 0.23

```rust
use beui::{
    prelude::*,
    tool_approval::{ToolApproval, ToolApprovalCode, ToolParameter},
};
ToolApproval::new("tests", "terminal.run")
    .description("The agent wants to run the project's tests.")
    .parameter(
        ToolParameter::new("command", "Command").value(ToolApprovalCode::new("bun test")),
    )
    .on_approve(|_, _| println!("run it"))
    .on_deny(|_, _| println!("don't"));
```

<details><summary>All options</summary>

**`ToolApproval`** A card that asks whether an agent may use a tool, and then follows what comes of it.

You keep the `status` and change it from the callbacks. The details fold once
the request is answered.

Takes GPUI's style methods.

- `ToolApproval::new(id: impl Into<ElementId>, tool: impl Into<SharedString>)`: `tool` is its name, shown in monospace.
- `.title(impl Into<SharedString>)`: The heading. "Allow this tool to run?" by default.
- `.description(impl Into<SharedString>)`: What the tool will do, in a sentence.
- `.parameter(ToolParameter)`: Adds an argument to the details, which can be opened when there are any.
- `.parameters(impl IntoIterator<Item = ToolParameter>)`: Adds arguments to the details, below the ones before them.
- `.status(ToolApprovalStatus)`: How far the request has come, `ToolApprovalStatus::Pending` by default. It sets the icon and the badge, and only a pending request has buttons.
- `.open(bool)`: Whether the details show, for controlled use.
- `.default_open(bool)`: Whether the details show at first when the card keeps that state itself.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called when the details open or close, or ask to when controlled.
- `.on_approve(impl Fn(&mut Window, &mut App))`: Called when "Allow once" is pressed. The button is there without it too, but does nothing.
- `.on_always_allow(impl Fn(&mut Window, &mut App))`: Called when "Always allow" is pressed. The button is only there when this is set.
- `.on_deny(impl Fn(&mut Window, &mut App))`: Called when "Deny" is pressed. The button is there without it too, but does nothing.
- `.labels(ToolApprovalLabels)`: Replaces the card's own texts, which are English by default.

**`ToolApprovalCode`** Code with syntax colors, wrapped rather than scrolled, for the value of a `ToolParameter`.

Takes GPUI's style methods.

- `ToolApprovalCode::new(code: impl Into<SharedString>)`: Shows all of `code`, however long. Give a parameter only one of these, as they all have the same id.
- `.language(CodeLanguage)`: The language whose syntax to color, `CodeLanguage::Bash` by default.

**`ToolParameter`** An argument of the tool, listed in the details.

- `ToolParameter::new(id: impl Into<ElementId>, label: impl Into<SharedString>)`: `id` must be unique among the tool's parameters.
- `.text(impl Into<SharedString>)`: Its value as text, in monospace.
- `.value(impl IntoElement)`: Any value, such as a `ToolApprovalCode`.

**`CodeLanguage`** What a piece of code is written in, for its colors.

- `Bash` (default): Shell commands.
- `Diff`: A patch, whose added and removed lines have their own colors.
- `Json`: JSON.
- `Text`: No colors.
- `Tsx`: TypeScript with JSX, also for plain JavaScript.
- `Typescript`: TypeScript.

**`ToolApprovalStatus`** How far a request has come.

- `Pending` (default): Waits for an answer. Only now the buttons show.
- `Approving`: The answer is being passed on: a spinner and a blue badge.
- `Approved`: Allowed, but not running yet: a check and a green badge.
- `Denied`: Refused: a cross and a red badge.
- `Running`: The tool is at work: a spinner and a blue badge.
- `Complete`: The tool has finished: a check and a green badge.
- `Error`: The tool has failed: an alert mark and a red badge.

**`ToolApprovalLabels`** The card's own texts, for translation.

- `title: SharedString`: The heading, unless `ToolApproval::title` says otherwise. "Allow this tool to run?" by default.
- `view_details: SharedString`: On the button that opens the parameters, "View details" by default.
- `allow_once: SharedString`: On the button for `ToolApproval::on_approve`, "Allow once" by default.
- `always_allow: SharedString`: On the button for `ToolApproval::on_always_allow`, "Always allow" by default.
- `deny: SharedString`: On the button for `ToolApproval::on_deny`, "Deny" by default.
- `pending: SharedString`: On the badge while the request waits, "Approval required" by default.
- `approving: SharedString`: On the badge while the answer is passed on, "Approving" by default.
- `approved: SharedString`: On the badge of an allowed request, "Approved" by default.
- `denied: SharedString`: On the badge of a refused request, "Denied" by default.
- `running: SharedString`: On the badge while the tool runs, "Running" by default.
- `complete: SharedString`: On the badge of a finished tool, "Completed" by default.
- `error: SharedString`: On the badge of a failed tool, "Failed" by default.

</details>

## Tool Result

What a command or a request gave back.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/tool-result.still.webp" width="640" alt="Tool Result, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/tool-result.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/tool-result.webp) · `beui::tool_result` · feature `tool-result` · difference 0.07, at worst 0.54

```rust
use beui::{
    prelude::*,
    tool_result::{ToolResult, ToolResultKind, ToolResultOutput},
};
ToolResult::new("tests", "terminal.run", "Running tests")
    .kind(ToolResultKind::Terminal)
    .child(ToolResultOutput::new("output", "$ cargo test"));
```

<details><summary>All options</summary>

**`ToolResult`** The output of a tool under a row that says how the run went and folds it away.

While it is `Running` it scrolls along with its output. It opens
when a run starts and folds once it has ended.

Takes GPUI's style methods and children.

- `ToolResult::new(id: impl Into<ElementId>, tool: impl Into<SharedString>, title: impl Into<SharedString>)`: `tool` is its name, in small type after the `title`. A title that changes rolls over.
- `.status(ToolResultStatus)`: How the run went, `ToolResultStatus::Running` by default. The output unfolds as it changes to running, and folds as it changes from that.
- `.kind(ToolResultKind)`: Which icon is before the title: a wrench by default, for `ToolResultKind::Custom`.
- `.meta(impl Into<SharedString>)`: A short detail after the title, such as a duration or a count.
- `.icon(impl IntoElement)`: Replaces the icon of its `kind`.
- `.open(bool)`: Whether the output shows, for controlled use.
- `.default_open(bool)`: Whether the output shows at first when this keeps that state itself. It does by default.
- `.on_open_change(impl Fn(bool, &mut Window, &mut App))`: Called when the output shows or folds, or asks to when controlled.
- `.collapse_on_complete(bool)`: Whether it folds when the run ends. It does by default.
- `.max_height(impl Into<Pixels>)`: How tall the output gets before it scrolls, in pixels. 220 by default.
- `.copy_text(impl Into<SharedString>)`: Shows a button that copies this, unless it is empty.
- `.on_copy(impl Fn(&mut Window, &mut App))`: Called when the copy button is pressed, in place of copying the `copy_text`. It also shows that button when there is no such text.
- `.on_retry(impl Fn(&mut Window, &mut App))`: Called when the button to run the tool again is pressed, which is only there when this is set.
- `.labels(ToolResultLabels)`: Replaces the texts that this brings along, which are English by default.

**`ToolResultOutput`** Text that a tool printed, with syntax colors, for inside a `ToolResult`. Only the lines in
view are laid out, so long output stays cheap.

Takes GPUI's style methods.

- `ToolResultOutput::new(id: impl Into<ElementId>, output: impl Into<SharedString>)`: `output` is all of the text so far, with lines that wrap. `id` is unique in the `ToolResult`.
- `.language(CodeLanguage)`: The language whose syntax to color, `CodeLanguage::Bash` by default.
- `.wrap(bool)`: Whether long lines wrap, which they do by default, or scroll sideways.

**`CodeLanguage`** What a piece of code is written in, for its colors.

- `Bash` (default): Shell commands.
- `Diff`: A patch, whose added and removed lines have their own colors.
- `Json`: JSON.
- `Text`: No colors.
- `Tsx`: TypeScript with JSX, also for plain JavaScript.
- `Typescript`: TypeScript.

**`ToolResultStatus`** How the run of a tool went, for `ToolResult::status`.

- `Running` (default): Output is still arriving. The panel follows it.
- `Success`: It ended well: a green check.
- `Error`: It failed: a red cross.
- `Cancelled`: It was stopped before its end: a muted "no entry" sign.

**`ToolResultKind`** Picks the icon of a `ToolResult`.

- `Terminal`: A terminal window, for commands.
- `Request`: Braces, for calls to an API.
- `Custom` (default): A wrench, for any other tool.

**`ToolResultLabels`** The words of a `ToolResult`.

- `running: SharedString`: At the end of the row while the tool runs, "Running" by default.
- `success: SharedString`: At the end of the row after a run that ended well, "Completed" by default.
- `error: SharedString`: At the end of the row after a failed run, "Failed" by default.
- `cancelled: SharedString`: At the end of the row after a cancelled run, "Cancelled" by default.
- `copy: SharedString`: Tooltip and name of the copy button, "Copy result" by default.
- `copied: SharedString`: Tooltip and name of the copy button for a moment after it was used, "Copied" by default.
- `retry: SharedString`: Tooltip and name of the button for `ToolResult::on_retry`, "Run again" by default.

</details>

## Voice Note

Records a voice message.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/voice-note.still.webp" width="640" alt="Voice Note, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/voice-note.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/voice-note.webp) · `beui::voice_note` · feature `voice-note` · difference 0.06, at worst 0.28

```rust
use beui::{prelude::*, voice_note::VoiceNote};
let level = 0.4;
VoiceNote::new("note")
    .level(level)
    .on_record_start(|_, _| println!("start the recorder"))
    .on_send(|length, _, _| println!("send {} ms", length.as_millis()));
```

<details><summary>All options</summary>

**`VoiceNote`** A mic button that opens into a recording bar with a timer, a live waveform, and buttons to
discard and send. The bar springs out of the mic to both sides and folds back into it.

It never opens the microphone: start and stop your recorder in the handlers, and pass the input
level in on every render. It asks for one each frame while it records. It takes the width of
its parent.

Takes GPUI's style methods.

- `VoiceNote::new(id: impl Into<ElementId>)`: A mic that isn't recording. `id` is unique among its siblings, as the recording is kept under it.
- `.level(f32)`: The input level while recording, from 0 to 1. Without it the waveform idles softly.
- `.on_record_start(impl Fn(&mut Window, &mut App))`: Called when recording starts.
- `.on_discard(impl Fn(&mut Window, &mut App))`: Called when the recording is thrown away, with the button or Escape.
- `.on_send(impl Fn(Duration, &mut Window, &mut App))`: Called with the length of the recording when it is sent.
- `.max_duration(Duration)`: Stops and sends once the recording is this long. There is no limit by default.
- `.disabled(bool)`: Blocks starting a recording. One that is going on continues.
- `.labels(VoiceNoteLabels)`: Replaces the names of the buttons and what is read out, which are English by default.

**`VoiceNoteLabels`** The names of the buttons of a `VoiceNote`, which their tooltips show too.

- `record: SharedString`: Tooltip and name of the mic, "Record voice note" by default.
- `send: SharedString`: Tooltip and name of the button that sends the recording, "Send voice note" by default.
- `discard: SharedString`: Tooltip and name of the button that throws it away, "Discard recording" by default.
- `recording: SharedString`: Read out as recording starts, "Recording" by default.
- `sent: SharedString`: Read out once the note is sent, "Voice note sent" by default.

</details>

## Voice Orb

A ball that moves with a voice.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/voice-orb.still.webp" width="640" alt="Voice Orb, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/voice-orb.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/voice-orb.webp) · `beui::voice_orb` · feature `voice-orb` · difference 0.09, at worst 0.11

```rust
use beui::{prelude::*, voice_orb::VoiceOrb};
VoiceOrb::new("orb")
    .activity(0.4)
    .aria_label("The assistant is speaking");
```

<details><summary>All options</summary>

**`VoiceOrb`** A grainy liquid sphere whose surface and silhouette respond to voice activity.

It listens to nothing itself: the app says how loud the voice is, as often as it likes. It
stops drawing while it is out of sight.

Takes GPUI's style methods.

- `VoiceOrb::new(id: impl Into<ElementId>)`: An orb at rest, 256px wide. `id` is unique among its siblings, as its movement is kept under it.
- `.activity(impl Into<Activity>)`: The level of the voice from 0 to 1, or an `Entity<f32>` that holds it. `audio_level` measures it.
- `.colors([impl Into<Rgba>; 3])`: The three colors of the material: base pigment, highlight and shadow. Orange, cream and dark green by default. Their alpha is ignored.
- `.paused(bool)`: Stops the material where it is, at rest.
- `.speed(f32)`: How fast the material flows, 1 by default. 0 holds it still.
- `.aria_label(impl Into<SharedString>)`: What it is, for assistive technology. Without it the orb is only decoration.
- `.unavailable_label(impl Into<SharedString>)`: Shown on a plain circle where shaders can't be drawn, "Orb rendering unavailable" by default.
- `audio_level(samples: &[f32]) -> f32`: How active a stretch of audio is, from 0 to 1, for `VoiceOrb::activity`. The samples are from -1 to 1, and about 2048 of the latest ones give the orb a natural pace.

**`Activity`** How loud the voice is, for `VoiceOrb::activity`.

Made from `f32`, `Entity<f32>` with `.into()`.

- `Level(f32)`: The level itself, from 0 to 1.
- `Shared(Entity<f32>)`: Where the app keeps the level. An app that writes it many times a second needn't render the view with the orb for it: a moving orb looks in every frame.

</details>
