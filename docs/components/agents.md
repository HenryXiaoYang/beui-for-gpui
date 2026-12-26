<!-- Written by parity/pages.mjs -->
# Agents and chat

[Motion](motion.md) · [Micro interactions](micro-interactions.md) · [Blocks](blocks.md) · **Agents and chat** · [Charts](charts.md) · [Casino](casino.md) · [Sounds](sounds.md)

This library is on the left, beUI in Chrome on the right. Click a picture to play it. The numbers are
[explained here](../../README.md#how-close-it-is).

## Agent Activity

One adaptive activity stream for reasoning, searches, tool calls, structured execution traces, or a chronological mix.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/agent-activity.still.webp" width="640" alt="Agent Activity, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/agent-activity.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/agent-activity.webp) · `beui::agent_activity` · feature `agent-activity` · difference 0.19, at worst 1.90

```rust
use beui::agent_activity::*;
AgentActivity::new("activity")
    .item(AgentActivityStep::new("brief", "Reading the brief"))
    .item(AgentActivityTool::new("edit", "edit", "plan.ts").additions(42))
    .status(AgentActivityStatus::Complete);
```

## Agent Loading States

Three thoughtful loading states for AI interfaces: shimmering status text, live agent progress, and cycling reasoning phrases.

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

## AI Sidebar

A collapsible AI workspace sidebar for folders, projects, files, and bookmarks with keyboard navigation, optimistic moves, inline rename, and overflow-aware labels.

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

## Approval Card

A human-in-the-loop decision surface for approvals, single or multiple-choice questions, custom responses, and multi-step review flows.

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

## Chat App

A complete agent conversation workspace composing navigation, messages, streaming, planning, approvals, tools, code, diffs, generated media, sources, and prompt input.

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

## Citations

Inline citation markers paired with a collapsible, progressively rendered reference collection for grounded agent responses.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/citations.still.webp" width="640" alt="Citations, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/citations.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/citations.webp) · `beui::citations` · feature `citations` · difference 0.09, at worst 0.60

```rust
use beui::citations::Citation;
Citation::new("first", 1).source("answer-1", "motion");
```

## Code Block

A syntax-highlighted code surface with stable streaming updates, line numbers, focused lines, smooth following, and copy feedback.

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

## Context Meter

A pill with a ring that shows how much of a model's context window a chat uses. The pill itself morphs into a breakdown by segment with what is left, turns to warning and danger colors near the limit, and offers a Compact action. The app counts the tokens.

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

## File Diff

A syntax-highlighted file change disclosure with progressive rows, line numbers, live change counts, smooth following, and completion collapse.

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

## Image Generation

A stable generated-image surface that moves from queued work through progressive refinement to a completed result without layout shift.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/image-generation.still.webp" width="640" alt="Image Generation, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/image-generation.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/image-generation.webp) · `beui::image_generation` · feature `image-generation` · difference 0.17, at worst 0.22

```rust
use beui::{image_generation::*, prelude::*};
ImageGeneration::new("cover")
    .prompt("a quiet mountain landscape at sunset")
    .status(ImageGenerationStatus::Refining)
    .child(gpui::img("preview.png").size_full());
```

## Message

Composable conversation primitives for message rows, grouped bubbles, avatars, metadata, live markers, and a mount-only trailing-edge pop-up for newly sent rows.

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

## Message Bubble

A focused conversational surface with visual tones, independent alignment, grouped messages, expandable content, and interactive link or button support.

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

## Message Scroller

A reader-aware conversation viewport that follows streamed output at the live edge and releases control when the reader moves away.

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

## Prompt Input

An auto-growing agent composer with prompt actions, model selection, keyboard submission, and animated send and stop states.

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

## Streaming Response

A stable response surface with completion actions, rendered content, and an expandable source summary.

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

## Todo List

A collapsible agent task plan with morphing status marks, a completion count, compact metadata, and smooth list updates.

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

## Tool Approval

A human-in-the-loop permission card for reviewing tool details, allowing once, remembering access, or denying execution.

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

## Tool Result

A lightweight execution disclosure for syntax-highlighted terminal output and request responses that collapses into a compact completed state.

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

## Voice Note

A mic button that opens into a recording bar with a timer, a live waveform, discard and send. The bar springs out of the mic's circle to both sides, folds back into it on send, and the app owns the recording.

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

## Voice Orb

Breathing liquid voice visualization with flowing highlights, custom pigments and a soft, voice-reactive silhouette. Accepts a normalized level, MotionValue or caller-owned audio analyser, pauses offscreen and supports reduced motion.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/voice-orb.still.webp" width="640" alt="Voice Orb, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/voice-orb.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/voice-orb.webp) · `beui::voice_orb` · feature `voice-orb` · difference 0.09, at worst 0.11

```rust
use beui::{prelude::*, voice_orb::VoiceOrb};
VoiceOrb::new("orb")
    .activity(0.4)
    .aria_label("The assistant is speaking");
```
