use beui::{
    action_swap::{ActionSwapIcon, SwapContent},
    agent_activity::{
        AgentActivity, AgentActivitySearch, AgentActivityStatus, AgentActivityText,
        AgentActivityTool, AgentSearchResult,
    },
    ai_sidebar::{AiSidebar, SidebarResource},
    animated_sidebar::*,
    approval_card::{ApprovalCard, ApprovalOption, ApprovalQuestion, ApprovalStatus},
    chat_app::ChatApp,
    code_block::{CodeBlock, CodeLanguage},
    file_diff::{FileDiff, FileDiffLine},
    image_generation::{ImageGeneration, ImageGenerationStatus},
    interaction::focus_visible,
    loading_states::ThinkingShimmer,
    message::*,
    overlay::{Side, overlay},
    palette,
    prelude::*,
    prompt_input::{PromptAction, PromptInput, PromptModel},
    streaming_response::{CitationItem, StreamingResponse, StreamingResponseStatus},
    todo_list::{TodoItem, TodoItemStatus, TodoList},
    tool_approval::{ToolApproval, ToolApprovalCode, ToolApprovalStatus, ToolParameter},
    tool_result::{ToolResult, ToolResultKind, ToolResultOutput, ToolResultStatus},
    tooltip::Tooltip,
};
use gpui::{
    Context, Entity, Image, ImageFormat, ObjectFit, Role, Task, deferred, linear_color_stop,
    linear_gradient,
};
use std::{rc::Rc, sync::Arc, time::Duration};

const REPLY: &str = "I’ll keep the patch focused, preserve the current checkout layout, and run the same validation path before preparing the release.";
const CHARACTERS_PER_SECOND: f64 = 92.;

fn resources() -> Vec<SidebarResource> {
    vec![
        SidebarResource::project("release", "Release workspace").children([
            SidebarResource::file("checkout", "Checkout audit"),
            SidebarResource::file("release-notes", "Release notes"),
            SidebarResource::bookmark("references", "Research sources"),
        ]),
        SidebarResource::folder("design", "Design system").children([
            SidebarResource::file("tokens", "Motion tokens"),
            SidebarResource::file("components", "Component inventory"),
        ]),
        SidebarResource::folder("archive", "Archived runs"),
    ]
}

#[derive(Clone)]
struct Added {
    id: usize,
    from: MessageFrom,
    content: SharedString,
    streaming: bool,
}

struct Demo {
    items: Vec<SidebarResource>,
    active: SharedString,
    tool: ToolApprovalStatus,
    tool_timer: Option<Task<()>>,
    approval: ApprovalStatus,
    approval_timer: Option<Task<()>>,
    messages: Vec<Added>,
    next: usize,
    /// Waits before the answer, while the agent seems to think.
    pending: Option<Task<()>>,
    /// When the last message started to be written.
    writing: Option<f64>,
}

impl Demo {
    fn busy(&self) -> bool {
        self.pending.is_some() || self.writing.is_some()
    }

    fn approve(&mut self, cx: &mut Context<Self>) {
        self.tool = ToolApprovalStatus::Approving;
        self.tool_timer = Some(cx.spawn(async move |demo, cx| {
            for (wait, status) in [
                (450, ToolApprovalStatus::Approved),
                (400, ToolApprovalStatus::Running),
                (800, ToolApprovalStatus::Complete),
            ] {
                let wait = Duration::from_millis(wait);
                cx.background_executor().timer(wait).await;
                demo.update(cx, |demo, cx| {
                    demo.tool = status;
                    cx.notify();
                })
                .ok();
            }
        }));
        cx.notify();
    }

    fn answer(&mut self, cx: &mut Context<Self>) {
        self.approval = ApprovalStatus::Submitting;
        self.approval_timer = Some(cx.spawn(async move |demo, cx| {
            let wait = Duration::from_millis(650);
            cx.background_executor().timer(wait).await;
            demo.update(cx, |demo, cx| {
                demo.approval = ApprovalStatus::Answered;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn push(&mut self, from: MessageFrom, content: SharedString) {
        self.messages.push(Added {
            id: self.next,
            from,
            content,
            streaming: from == MessageFrom::Assistant,
        });
        self.next += 1;
    }

    fn submit(&mut self, prompt: &str, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        self.push(MessageFrom::User, prompt.to_owned().into());
        let still = motion::reduced_motion(cx);
        let wait = Duration::from_millis(if still { 0 } else { 420 });
        self.pending = Some(cx.spawn(async move |demo, cx| {
            cx.background_executor().timer(wait).await;
            demo.update(cx, |demo, cx| {
                demo.push(MessageFrom::Assistant, "".into());
                demo.pending = None;
                demo.writing = Some(motion::now(cx));
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn write(&mut self, now: f64, still: bool) {
        let Some(since) = self.writing else { return };
        let count = ((now - since) * CHARACTERS_PER_SECOND) as usize;
        let end = REPLY.char_indices().nth(count).map(|(end, _)| end);
        let end = end.filter(|_| !still);
        if let Some(message) = self.messages.last_mut() {
            message.content = REPLY[..end.unwrap_or(REPLY.len())].into();
            message.streaming = end.is_some();
        }
        if end.is_none() {
            self.writing = None;
        }
    }

    fn stop(&mut self, cx: &mut Context<Self>) {
        (self.pending, self.writing) = (None, None);
        for message in &mut self.messages {
            message.streaming = false;
        }
        cx.notify();
    }
}

/// A row of the conversation.
#[derive(Clone)]
enum Row {
    Question,
    Activity,
    Permission,
    Checks,
    NotRun,
    Outcome,
    Release,
    Added(Added),
    Pending,
}

impl Row {
    fn id(&self) -> ElementId {
        match self {
            Self::Question => "question".into(),
            Self::Activity => "activity".into(),
            Self::Permission => "permission".into(),
            Self::Checks | Self::NotRun => "checks".into(),
            Self::Outcome => "outcome".into(),
            Self::Release => "release".into(),
            Self::Added(message) => ("added", message.id).into(),
            Self::Pending => "pending".into(),
        }
    }

    fn from(&self) -> MessageFrom {
        match self {
            Self::Question => MessageFrom::User,
            Self::Added(message) => message.from,
            _ => MessageFrom::Assistant,
        }
    }

    /// What the rail says about it.
    fn transcript(&self) -> TranscriptEntry {
        let words: SharedString = match self {
            Self::Question => QUESTION.into(),
            Self::Activity => {
                "beUI Agent10:24Thought for 6sTracing the checkout submission path and validation \
                 boundary.Read checkout/submit.ts"
                    .into()
            }
            Self::Permission => "Run focused checkout checks?terminal.run".into(),
            Self::Checks => "Checkout checks passedterminal.run".into(),
            Self::NotRun => "Checkout checks were not runterminal.run".into(),
            Self::Outcome => "The checkout patch is ready for review.".into(),
            Self::Release => "How should the patch be released?".into(),
            Self::Added(message) => message.content.clone(),
            Self::Pending => "Reviewing your direction".into(),
        };
        TranscriptEntry::new(self.from(), words)
    }
}

const QUESTION: &str =
    "Audit the checkout flow, fix the validation gap, and prepare a release-ready patch.";

fn header(name: &'static str, time: &'static str) -> MessageHeader {
    MessageHeader::new().child(text(name)).child(text(time))
}

fn activity() -> AgentActivity {
    AgentActivity::new("activity")
        .status(AgentActivityStatus::Complete)
        .duration(Duration::from_secs(6))
        .default_open(true)
        .collapse_on_complete(false)
        .item(AgentActivityText::new(
            "reason",
            "Tracing the checkout submission path and validation boundary.",
        ))
        .item(AgentActivityTool::new("read", "read", "checkout/submit.ts"))
        .item(
            AgentActivitySearch::new("search", "order validation failures").results([
                AgentSearchResult::new("result-1", "Agent interface guide")
                    .domain("beui.dev")
                    .url("https://beui.dev/docs/ai-agents"),
            ]),
        )
}

fn plan(tool: ToolApprovalStatus) -> TodoList {
    use TodoItemStatus::{Cancelled, Completed, InProgress, Pending};
    let checks = match tool {
        ToolApprovalStatus::Complete => Completed,
        ToolApprovalStatus::Running => InProgress,
        ToolApprovalStatus::Denied | ToolApprovalStatus::Error => Cancelled,
        _ => Pending,
    };
    let review = if tool == ToolApprovalStatus::Complete {
        InProgress
    } else {
        Pending
    };
    TodoList::new("plan")
        .title("Release plan")
        .collapse_on_complete(false)
        .items([
            TodoItem::new("inspect", "Inspect the checkout flow").status(Completed),
            TodoItem::new("patch", "Prepare the validation patch").status(Completed),
            TodoItem::new("checks", "Run focused checks").status(checks),
            TodoItem::new("review", "Collect release approval").status(review),
        ])
}

fn permission(demo: &Entity<Demo>, tool: ToolApprovalStatus) -> ToolApproval {
    let (once, always, deny) = (demo.clone(), demo.clone(), demo.clone());
    ToolApproval::new("approval", "terminal.run")
        .title("Run focused checkout checks?")
        .description("The agent needs permission to run the validation and accessibility suites.")
        .status(tool)
        .default_open(true)
        .parameter(
            ToolParameter::new("command", "Command")
                .value(ToolApprovalCode::new("bun test checkout --coverage")),
        )
        .parameter(ToolParameter::new("scope", "Scope").text("Current workspace"))
        .on_approve(move |_, cx| once.update(cx, |demo, cx| demo.approve(cx)))
        .on_always_allow(move |_, cx| always.update(cx, |demo, cx| demo.approve(cx)))
        .on_deny(move |_, cx| {
            deny.update(cx, |demo, cx| {
                demo.tool_timer = None;
                demo.tool = ToolApprovalStatus::Denied;
                cx.notify();
            })
        })
}

fn output(title: &'static str, status: ToolResultStatus, output: &'static str) -> ToolResult {
    ToolResult::new("result", "terminal.run", title)
        .status(status)
        .kind(ToolResultKind::Terminal)
        .default_open(true)
        .collapse_on_complete(false)
        .child(ToolResultOutput::new("output", output))
}

fn checks(running: bool) -> ToolResult {
    if running {
        output(
            "Running checkout checks",
            ToolResultStatus::Running,
            "✓ validation contract\n… checkout keyboard flow",
        )
        .meta("Live")
    } else {
        output(
            "Checkout checks passed",
            ToolResultStatus::Success,
            "✓ validation contract\n✓ checkout keyboard flow\n✓ order submission recovery",
        )
        .meta("2.8s")
    }
}

fn diff() -> FileDiff {
    FileDiff::new("diff", "checkout/submit.ts")
        .status(beui::file_diff::FileDiffStatus::Complete)
        .default_open(true)
        .collapse_on_complete(false)
        .lines([
            FileDiffLine::new("context-1", "  const total = subtotal + shipping;")
                .old_line(41)
                .new_line(41),
            FileDiffLine::removed("removed-1", "  return submitOrder(total);").old_line(42),
            FileDiffLine::added(
                "added-1",
                "  const result = validateOrder({ total, items });",
            )
            .new_line(42),
            FileDiffLine::added(
                "added-2",
                "  return result.ok ? submitOrder(total) : result;",
            )
            .new_line(43),
        ])
}

/// beUI's drawing of a confirmation screen, in the theme's colors.
fn confirmation(window: &mut Window, cx: &mut App) -> gpui::Img {
    let theme = *cx.theme();
    let image = window.use_keyed_state(("confirmation", usize::from(theme.dark)), cx, |_, _| {
        let hex = |color: Hsla| {
            let color = gpui::Rgba::from(color);
            let part = |part: f32| (part * 255.).round() as u8;
            format!(
                "#{:02x}{:02x}{:02x}",
                part(color.r),
                part(color.g),
                part(color.b)
            )
        };
        let (muted, ground, ink) = (hex(theme.muted), hex(theme.background), hex(theme.foreground));
        let (quiet, green) = (hex(theme.muted_foreground), hex(palette::EMERALD_500.into()));
        let svg = format!(
            r#"<svg viewBox="0 0 640 420" width="640" height="420" xmlns="http://www.w3.org/2000/svg">
<rect width="640" height="420" fill="{muted}"/>
<rect x="64" y="52" width="512" height="316" rx="28" fill="{ground}"/>
<circle cx="320" cy="144" r="38" fill="{green}"/>
<path d="m301 144 13 13 26-29" fill="none" stroke="white" stroke-width="9" stroke-linecap="round" stroke-linejoin="round"/>
<rect x="204" y="210" width="232" height="18" rx="9" fill="{ink}" fill-opacity="0.85"/>
<rect x="238" y="246" width="164" height="12" rx="6" fill="{quiet}" fill-opacity="0.35"/>
<rect x="248" y="298" width="144" height="34" rx="17" fill="{ink}"/>
</svg>"#
        );
        Arc::new(Image::from_bytes(ImageFormat::Svg, svg.into_bytes()))
    });
    gpui::img(image.read(cx).clone())
        .size_full()
        .object_fit(ObjectFit::Contain)
}

fn outcome(window: &mut Window, cx: &mut App) -> MessageContent {
    let source = |id: &'static str, title: &'static str, page: &'static str| {
        CitationItem::new(id, title)
            .domain("beui.dev")
            .url(format!("https://beui.dev/components/agents/{page}"))
            // In beUI these links have no host, and so no site icon.
            .icon(lucide::EARTH)
    };
    MessageContent::new()
        .gap_3()
        .child(
            ImageGeneration::new("image")
                .status(ImageGenerationStatus::Complete)
                .prompt("a clear checkout confirmation screen")
                .resolution("1280 × 840")
                .child(confirmation(window, cx)),
        )
        .child(
            MessageBubble::new("bubble")
                .variant(MessageBubbleVariant::Ghost)
                .w_full()
                .child(
                    StreamingResponse::new("response")
                        .status(StreamingResponseStatus::Complete)
                        .copy_text("The checkout patch is ready for review.")
                        .sources([
                            source("message", "Message composition", "message"),
                            source("diff", "File Diff", "file-diff"),
                            source("approval", "Tool Approval", "tool-approval"),
                        ])
                        .paragraph("The checkout patch is ready for review.")
                        .list([
                            "Validation now runs before submission.".into(),
                            "Failure output stays inside the current flow.".into(),
                            "Focused checks pass without changing the layout.".into(),
                        ]),
                ),
        )
}

fn release(demo: &Entity<Demo>, status: ApprovalStatus) -> ApprovalCard {
    let demo = demo.clone();
    let question = ApprovalQuestion::new("release", "How should the patch be released?")
        .options([
            ApprovalOption::new("focused", "Ship the focused checkout fix"),
            ApprovalOption::new("bundle", "Bundle it with the next release"),
        ])
        .allow_custom(true)
        .custom_placeholder("Add another release instruction…");
    ApprovalCard::new("card")
        .questions([question])
        .status(status)
        .on_submit(move |_, _, cx| demo.update(cx, |demo, cx| demo.answer(cx)))
        .result("Release direction sent to the agent.")
}

fn added(message: &Added) -> Message {
    let user = message.from == MessageFrom::User;
    let words = text(message.content.clone()).id("text");
    let bubble = MessageBubble::new("bubble");
    let content = MessageContent::new();
    let content = if user {
        content
            .child(bubble.variant(MessageBubbleVariant::Solid).child(words))
            .child(MessageFooter::new().child(text("Sent")))
    } else {
        let response = StreamingResponse::new("response")
            .status(if message.streaming {
                StreamingResponseStatus::Streaming
            } else {
                StreamingResponseStatus::Complete
            })
            .show_actions(!message.streaming)
            .copy_text(message.content.clone())
            .child(words);
        content
            .child(header("beUI Agent", "Now"))
            .child(bubble.child(response))
    };
    Message::new("message", message.from)
        .animate_in(true)
        .child(avatar(if user { lucide::USER } else { lucide::BOT }))
        .child(content)
}

fn avatar(icon: Icon) -> MessageAvatar {
    MessageAvatar::new().child(icon.size_3p5())
}

fn message(row: &Row, demo: &Entity<Demo>, window: &mut Window, cx: &mut App) -> Message {
    let (tool, approval) = {
        let demo = demo.read(cx);
        (demo.tool, demo.approval)
    };
    let step = |content: MessageContent| {
        Message::new("message", MessageFrom::Assistant)
            .child(MessageAvatar::new().hidden(true))
            .child(content)
    };
    match row {
        Row::Question => Message::new("message", MessageFrom::User)
            .child(avatar(lucide::USER))
            .child(
                MessageContent::new().child(header("You", "10:24")).child(
                    MessageBubble::new("bubble")
                        .variant(MessageBubbleVariant::Solid)
                        .child(text(QUESTION).id("text")),
                ),
            ),
        Row::Activity => Message::new("message", MessageFrom::Assistant)
            .child(avatar(lucide::BOT))
            .child(
                MessageContent::new()
                    .gap_3()
                    .child(header("beUI Agent", "10:24"))
                    .child(activity())
                    .child(plan(tool)),
            ),
        Row::Permission => step(MessageContent::new().child(permission(demo, tool))),
        Row::Checks => {
            let content = MessageContent::new().gap_3();
            let running = tool == ToolApprovalStatus::Running;
            let content = content.child(checks(running));
            step(if running {
                content
            } else {
                content.child(diff()).child(
                    CodeBlock::new(
                        "code",
                        "export function validateOrder(order: Order) {\n  return \
                         schema.safeParse(order);\n}",
                    )
                    .filename("validation.ts")
                    .language(CodeLanguage::Typescript)
                    .show_line_numbers(true),
                )
            })
            .animate_in(true)
        }
        Row::NotRun => step(MessageContent::new().child(output(
            "Checkout checks were not run",
            ToolResultStatus::Cancelled,
            "Permission was not granted. No command was run.",
        )))
        .animate_in(true),
        Row::Outcome => step(outcome(window, cx)).animate_in(true),
        Row::Release => step(MessageContent::new().child(release(demo, approval))).animate_in(true),
        Row::Added(message) => added(message),
        Row::Pending => Message::new("message", MessageFrom::Assistant)
            .animate_in(true)
            .child(avatar(lucide::BOT))
            .child(
                MessageContent::new()
                    .child(ThinkingShimmer::new("thinking").text("Reviewing your direction")),
            ),
    }
}

fn conversation(demo: &Entity<Demo>, window: &Window, cx: &App) -> MessageScroller {
    let state = demo.read(cx);
    let mut rows = vec![Row::Question, Row::Activity, Row::Permission];
    match state.tool {
        ToolApprovalStatus::Running => rows.push(Row::Checks),
        ToolApprovalStatus::Complete => rows.extend([Row::Checks, Row::Outcome, Row::Release]),
        ToolApprovalStatus::Denied => rows.push(Row::NotRun),
        _ => {}
    }
    rows.extend(state.messages.iter().cloned().map(Row::Added));
    if state.pending.is_some() {
        rows.push(Row::Pending);
    }
    let rows = Rc::new(rows);
    let (said, demo) = (rows.clone(), demo.clone());
    let (x, rail) = if window.viewport_size().width >= px(640.) {
        (20., 20.)
    } else {
        (12., 40.)
    };
    MessageScroller::new("scroller")
        .busy(state.busy())
        .rail(move |index| said[index].transcript())
        .gap(px(16.))
        .rail_room(px(rail))
        .padding(px(x), px(20.))
        .min_h_0()
        .flex_1()
        .messages(
            rows.iter().map(Row::id).collect::<Vec<_>>(),
            move |index, window, cx| {
                let row = message(&rows[index], &demo, window, cx);
                let continued = index > 0 && rows[index - 1].from() == rows[index].from();
                div()
                    .w_full()
                    .max_w(px(768.))
                    .mx_auto()
                    .child(row.continued(continued))
            },
        )
}

fn prompt(demo: &Entity<Demo>, cx: &App) -> PromptInput {
    let (submit, stop) = (demo.clone(), demo.clone());
    PromptInput::new("prompt")
        .loading(demo.read(cx).busy())
        .on_stop(move |_, cx| stop.update(cx, |demo, cx| demo.stop(cx)))
        .on_submit(move |prompt, _, _, cx| {
            submit.update(cx, |demo, cx| demo.submit(prompt, cx));
        })
        .min_rows(1)
        .max_rows(4)
        .placeholder("Ask the agent to continue…")
        .models([
            PromptModel::new("balanced", "Balanced"),
            PromptModel::new("fast", "Fast"),
            PromptModel::new("deep", "Deep reasoning"),
        ])
        .default_model("balanced")
        .actions([
            PromptAction::new("attach", "Attach file").icon(lucide::PAPERCLIP),
            PromptAction::new("project", "Add project context").icon(lucide::FOLDER_KANBAN),
            PromptAction::new("skill", "Use a skill").icon(lucide::PUZZLE),
        ])
}

fn sidebar(demo: &Entity<Demo>, cx: &App) -> AnimatedSidebar {
    let theme = *cx.theme();
    let actions = [
        ("New task", lucide::MESSAGE_SQUARE_PLUS),
        ("Search", lucide::SEARCH),
        ("Runs", lucide::CLOCK_3),
    ]
    .map(|(label, icon)| {
        AnimatedSidebarMenuItem::new(label).child(
            AnimatedSidebarMenuButton::new(label, label)
                .icon(icon.size_4())
                .on_select(|_, _| {})
                .font_weight(gpui::FontWeight::NORMAL),
        )
    });
    let state = demo.read(cx);
    let (select, change) = (demo.clone(), demo.clone());
    let tree = AiSidebar::new("resources")
        .items(state.items.clone())
        .active(Some(state.active.clone()))
        .default_expanded(["release", "design"])
        .on_active_change(move |id, _, cx| {
            select.update(cx, |demo, cx| {
                demo.active = id.clone();
                cx.notify();
            });
        })
        .on_items_change(move |items, _, cx| {
            change.update(cx, |demo, cx| {
                demo.items = items.to_vec();
                cx.notify();
            });
        });
    let projects =
        AnimatedSidebarGroup::new()
            .min_h_0()
            .flex_1()
            .px_1()
            .py_0()
            .child(
                // `AnimatedSidebarGroupLabel` is always in capitals.
                div()
                    .flex_none()
                    .mb_1()
                    .h_8()
                    .px_2()
                    .type_xs()
                    .medium()
                    .text_color(theme.muted_foreground)
                    .child(text("Projects")),
            )
            .child(
                AnimatedSidebarGroupContent::new()
                    .relative()
                    .min_h_0()
                    .flex_1()
                    .overflow_hidden()
                    .child(
                        div()
                            .id("projects")
                            .size_full()
                            .overflow_y_scroll()
                            .pb_8()
                            .child(tree),
                    )
                    .child(div().absolute().left_0().right_0().bottom_0().h_8().bg(
                        linear_gradient(
                            0.,
                            linear_color_stop(theme.background, 0.),
                            linear_color_stop(alpha(theme.background, 0.), 1.),
                        ),
                    )),
            );
    AnimatedSidebar::new()
        .aria_label("Agent workspace")
        .collapsible(SidebarCollapsible::Offcanvas)
        .min_h_0()
        .panel_style(move |panel| panel.h_full().bg(theme.background))
        .child(
            AnimatedSidebarContent::new()
                .h_full()
                .gap_4()
                .px_2()
                .py_4()
                .child(
                    AnimatedSidebarGroup::new().flex_none().px_1().py_0().child(
                        AnimatedSidebarGroupContent::new().child(
                            AnimatedSidebarMenu::new("actions")
                                .gap_1()
                                .children(actions),
                        ),
                    ),
                )
                .child(projects),
        )
        .child(AnimatedSidebarRail::new())
}

fn bar(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = *cx.theme();
    let pointer = pointer("trigger", window, cx);
    let trigger = AnimatedSidebarTrigger::new("trigger").child(
        pointer
            .track(div().id("hover"))
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .map(|this| {
                if pointer.hovered {
                    this.bg(theme.muted).text_color(theme.foreground)
                } else {
                    this.text_color(theme.muted_foreground)
                }
            })
            .child(lucide::PANEL_LEFT),
    );
    let about = div()
        .min_w_0()
        .child(
            div()
                .type_sm()
                .medium()
                .text_color(theme.foreground)
                .child(text("Checkout release").truncate()),
        )
        .child(
            div()
                .type_ratio(11.)
                .text_color(theme.muted_foreground)
                .child(text("Agent workspace · focused patch").truncate()),
        );
    let green = if theme.dark {
        palette::EMERALD_400
    } else {
        palette::EMERALD_600
    };
    div()
        .flex()
        .flex_none()
        .h(px(56.))
        .items_center()
        .justify_between()
        .border_b_1()
        .border_color(theme.border)
        .px_4()
        .child(
            div()
                .flex()
                .min_w_0()
                .items_center()
                .gap_2p5()
                .child(trigger)
                .child(about),
        )
        .child(
            div()
                .flex_none()
                .rounded_full()
                .bg(alpha(palette::EMERALD_500, 0.1))
                .px_2p5()
                .py_1()
                .type_ratio(11.)
                .medium()
                .text_color(green)
                .child(text("Connected")),
        )
}

/// The preview's button that lets the chat fill the window.
fn expand(expanded: &Entity<bool>, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let (state, expanded) = (expanded.clone(), *expanded.read(cx));
    let label = if expanded {
        "Exit expanded preview"
    } else {
        "Expand preview"
    };
    let pointer = pointer("expand", window, cx);
    let (background, color) = if pointer.hovered {
        (alpha(theme.foreground, 0.06), theme.foreground)
    } else {
        (alpha(theme.background, 0.9), theme.muted_foreground)
    };
    let background = animated("expand-background", background, Transition::CSS, window, cx);
    let color = animated("expand-color", color, Transition::CSS, window, cx);
    let focus = window
        .use_keyed_state("expand-focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone();
    let ringed = focus_visible("expand-ring", &focus, window, cx);
    let icon = if expanded {
        ActionSwapIcon::new(
            "icon",
            "minimize",
            SwapContent::new(|_, _| lucide::MINIMIZE_2.size_4()),
        )
    } else {
        ActionSwapIcon::new(
            "icon",
            "maximize",
            SwapContent::new(|_, _| lucide::MAXIMIZE_2.size_4()),
        )
    };
    let button = pointer
        .track(div().id("expand"))
        .track_focus(&focus)
        .role(Role::Button)
        .aria_label(label)
        .cursor_pointer()
        .relative()
        .flex()
        .size_10()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(alpha(theme.border, 0.8))
        .bg(background)
        .text_color(color)
        .when(ringed, |this| {
            let rings = [ring(2., gpui::white()), ring(4., theme.ring)];
            this.child(box_shadow(px(20.), rings).border(1.))
        })
        .on_click(move |_, window, cx| {
            state.update(cx, |expanded, cx| {
                *expanded = !*expanded;
                cx.notify();
            });
            focus.focus(window, cx);
        })
        .child(icon);
    div().absolute().top_5().right_24().child(
        Tooltip::new("expand-tip")
            .label(label)
            .side(Side::Bottom)
            .child(
                effect(button)
                    .rounded(px(20.))
                    .backdrop(beui::Filter::Blur(8.)),
            ),
    )
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let demo = window.use_keyed_state("demo", cx, |_, _| Demo {
        items: resources(),
        active: "checkout".into(),
        tool: ToolApprovalStatus::Pending,
        tool_timer: None,
        approval: ApprovalStatus::Pending,
        approval_timer: None,
        messages: Vec::new(),
        next: 0,
        pending: None,
        writing: None,
    });
    let expansion = window.use_keyed_state("expanded", cx, |_, _| false);
    let expanded = *expansion.read(cx);
    let (now, still) = (motion::now(cx), motion::reduced_motion(cx));
    demo.update(cx, |demo, _| {
        demo.write(now, still);
        if demo.writing.is_some() {
            window.request_animation_frame();
        }
    });

    let page = AnimatedSidebarInset::new()
        .min_h_0()
        .bg(theme.background)
        .child(bar(window, cx))
        .child(conversation(&demo, window, cx))
        .child(
            div()
                .flex_none()
                .border_t_1()
                .border_color(theme.border)
                .bg(theme.background)
                .p_3()
                .child(
                    div()
                        .w_full()
                        .max_w(px(768.))
                        .mx_auto()
                        .child(prompt(&demo, cx)),
                ),
        );
    let chat = ChatApp::new("chat")
        .map(|this| {
            if expanded {
                this.h_full()
            } else {
                this.h(px(760.))
            }
        })
        .child(sidebar(&demo, cx))
        .child(page);
    let view = window.viewport_size();
    let wide = view.width >= px(640.);
    let root = div()
        .id("preview")
        .role(Role::Dialog)
        .aria_label("Chat app preview")
        .relative()
        .bg(theme.background)
        .map(|this| match (expanded, wide) {
            (true, true) => this.p_4(),
            (true, false) => this.p_3(),
            (false, true) => this.p_3(),
            (false, false) => this.py_2(),
        })
        .child(chat)
        .child(expand(&expansion, window, cx));
    if !expanded {
        return root.w_full().into_any_element();
    }
    // GPUI forgets what a deferred element inherits when it paints it.
    let root = root.font_family(beui::font::SANS);
    let root = root.w(view.width).h(view.height).occlude().child(
        overlay("escape", gpui::Empty).on_dismiss(move |_, _, cx| {
            expansion.write(cx, false);
        }),
    );
    deferred(gpui::anchored().position(point(px(0.), px(0.))).child(root)).into_any_element()
}
