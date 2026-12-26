<!-- Written by parity/pages.mjs -->
# Agents and chat

[Motion](motion.md) · [Micro interactions](micro-interactions.md) · [Blocks](blocks.md) · **Agents and chat** · [Charts](charts.md) · [Casino](casino.md) · [Sounds](sounds.md)

This library is on the left, beUI in Chrome on the right. Click a picture to play it. The numbers are
[explained here](../../README.md#how-close-it-is).

## Agent Activity

One adaptive activity stream for reasoning, searches, tool calls, structured execution traces, or a chronological mix.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/agent-activity.still.webp" width="640" alt="Agent Activity, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/agent-activity.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/agent-activity.webp) · `beui::agent_activity` · feature `agent-activity` · difference 0.19, at worst 1.90

## Agent Loading States

Three thoughtful loading states for AI interfaces: shimmering status text, live agent progress, and cycling reasoning phrases.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/loading-states.still.webp" width="640" alt="Agent Loading States, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/loading-states.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/loading-states.webp) · `beui::loading_states` · feature `loading-states` · difference 0.27, at worst 0.67

## AI Sidebar

A collapsible AI workspace sidebar for folders, projects, files, and bookmarks with keyboard navigation, optimistic moves, inline rename, and overflow-aware labels.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/ai-sidebar.still.webp" width="640" alt="AI Sidebar, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/ai-sidebar.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/ai-sidebar.webp) · `beui::ai_sidebar` · feature `ai-sidebar` · difference 0.17, at worst 1.33

> AI Sidebar's "Move to top level" box takes what is dropped on it. In beUI it lights up but refuses the drop.

> AI Sidebar keeps the active row when another is moved from its menu. beUI makes the moved row active, probably because the click passes from the menu to the row through the portal.

## Approval Card

A human-in-the-loop decision surface for approvals, single or multiple-choice questions, custom responses, and multi-step review flows.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/approval-card.still.webp" width="640" alt="Approval Card, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/approval-card.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/approval-card.webp) · `beui::approval_card` · feature `approval-card` · difference 0.17, at worst 1.31

## Chat App

A complete agent conversation workspace composing navigation, messages, streaming, planning, approvals, tools, code, diffs, generated media, sources, and prompt input.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/chat-app.still.webp" width="640" alt="Chat App, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/chat-app.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/chat-app.webp) · `beui::chat_app` · feature `chat-app` · difference 0.31, at worst 10.81

> Chat App's page and sidebar are as high as the chat. In beUI they are as high as the window unless the app restyles them, which pushes the prompt out of a smaller chat.

## Citations

Inline citation markers paired with a collapsible, progressively rendered reference collection for grounded agent responses.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/citations.still.webp" width="640" alt="Citations, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/citations.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/citations.webp) · `beui::citations` · feature `citations` · difference 0.09, at worst 0.60

## Code Block

A syntax-highlighted code surface with stable streaming updates, line numbers, focused lines, smooth following, and copy feedback.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/code-block.still.webp" width="640" alt="Code Block, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/code-block.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/code-block.webp) · `beui::code_block` · feature `code-block` · difference 0.12, at worst 2.92

> Code Block wraps with wrap. In beUI min-w-max keeps the lines long, against its own description.

## Context Meter

A pill with a ring that shows how much of a model's context window a chat uses. The pill itself morphs into a breakdown by segment with what is left, turns to warning and danger colors near the limit, and offers a Compact action. The app counts the tokens.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/context-meter.still.webp" width="640" alt="Context Meter, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/context-meter.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/context-meter.webp) · `beui::context_meter` · feature `context-meter` · difference 0.84, at worst 1.41

> Context Meter counts its tokens up when it opens. beUI wants that, but its number is set at once because an effect runs again.

> Context Meter shows no label again after compacting while the pointer rests on the button. beUI shows it again.

## File Diff

A syntax-highlighted file change disclosure with progressive rows, line numbers, live change counts, smooth following, and completion collapse.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/file-diff.still.webp" width="640" alt="File Diff, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/file-diff.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/file-diff.webp) · `beui::file_diff` · feature `file-diff` · difference 0.05, at worst 0.72

> File Diff makes room for line numbers of five digits and more. In beUI they run into each other.

## Image Generation

A stable generated-image surface that moves from queued work through progressive refinement to a completed result without layout shift.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/image-generation.still.webp" width="640" alt="Image Generation, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/image-generation.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/image-generation.webp) · `beui::image_generation` · feature `image-generation` · difference 0.17, at worst 0.22

## Message

Composable conversation primitives for message rows, grouped bubbles, avatars, metadata, live markers, and a mount-only trailing-edge pop-up for newly sent rows.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/message.still.webp" width="640" alt="Message, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/message.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/message.webp) · `beui::message` · feature `message` · difference 0.33, at worst 0.51

## Message Bubble

A focused conversational surface with visual tones, independent alignment, grouped messages, expandable content, and interactive link or button support.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/message-bubble.still.webp" width="640" alt="Message Bubble, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/message-bubble.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/message-bubble.webp) · `beui::message_bubble` · feature `message-bubble` · difference 0.28, at worst 0.33

## Message Scroller

A reader-aware conversation viewport that follows streamed output at the live edge and releases control when the reader moves away.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/message-scroller.still.webp" width="640" alt="Message Scroller, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/message-scroller.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/message-scroller.webp) · `beui::message_scroller` · feature `message-scroller` · difference 0.24, at worst 0.37

> Message Scroller stays at the end when the view itself gets smaller, and starts there. beUI loses the end when the prompt grows and shows the top for one frame.

> Message Scroller marks the last tick after "jump to latest", and keeps the place of the reader. beUI leaves the old tick marked; there, rows that grow above the view push what is being read, and fast output outruns the scroll.

## Prompt Input

An auto-growing agent composer with prompt actions, model selection, keyboard submission, and animated send and stop states.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/prompt-input.still.webp" width="640" alt="Prompt Input, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/prompt-input.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/prompt-input.webp) · `beui::prompt_input` · feature `prompt-input` · difference 0.06, at worst 1.27

## Streaming Response

A stable response surface with completion actions, rendered content, and an expandable source summary.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/streaming-response.still.webp" width="640" alt="Streaming Response, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/streaming-response.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/streaming-response.webp) · `beui::streaming_response` · feature `streaming-response` · difference 0.01, at worst 0.15

## Todo List

A collapsible agent task plan with morphing status marks, a completion count, compact metadata, and smooth list updates.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/todo-list.still.webp" width="640" alt="Todo List, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/todo-list.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/todo-list.webp) · `beui::todo_list` · feature `todo-list` · difference 0.07, at worst 1.15

## Tool Approval

A human-in-the-loop permission card for reviewing tool details, allowing once, remembering access, or denying execution.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/tool-approval.still.webp" width="640" alt="Tool Approval, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/tool-approval.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/tool-approval.webp) · `beui::tool_approval` · feature `tool-approval` · difference 0.04, at worst 0.23

## Tool Result

A lightweight execution disclosure for syntax-highlighted terminal output and request responses that collapses into a compact completed state.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/tool-result.still.webp" width="640" alt="Tool Result, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/tool-result.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/tool-result.webp) · `beui::tool_result` · feature `tool-result` · difference 0.07, at worst 0.54

## Voice Note

A mic button that opens into a recording bar with a timer, a live waveform, discard and send. The bar springs out of the mic's circle to both sides, folds back into it on send, and the app owns the recording.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/voice-note.still.webp" width="640" alt="Voice Note, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/voice-note.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/voice-note.webp) · `beui::voice_note` · feature `voice-note` · difference 0.06, at worst 0.28

## Voice Orb

Breathing liquid voice visualization with flowing highlights, custom pigments and a soft, voice-reactive silhouette. Accepts a normalized level, MotionValue or caller-owned audio analyser, pauses offscreen and supports reduced motion.

[<img src="https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/voice-orb.still.webp" width="640" alt="Voice Orb, this library on the left and beUI in Chrome on the right">](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/voice-orb.webp)

[Play](https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media/agents/voice-orb.webp) · `beui::voice_orb` · feature `voice-orb` · difference 0.09, at worst 0.11
