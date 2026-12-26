//! beUI's `chat-preview.tsx`: a small chat that answers.

use beui::{
    field::Field,
    message::{
        Message, MessageAvatar, MessageBubble, MessageBubbleVariant, MessageContent, MessageFooter,
        MessageFrom, MessageHeader, MessageScroller, MessageTyping, TranscriptEntry,
    },
    prelude::*,
    prompt_input::{PromptInput, PromptInputLabels},
    streaming_response::{StreamingResponse, StreamingResponseStatus},
};
use gpui::Entity;
use std::{rc::Rc, time::Duration};

const CHARACTERS_PER_SECOND: f64 = 96.;
const STREAM_DELAY: f64 = 0.14;

pub struct ChatPreview {
    pub messages: &'static [(MessageFrom, &'static str)],
    pub reply: &'static str,
    pub placeholder: &'static str,
    pub avatars: bool,
    pub metadata: bool,
    pub rail: bool,
    pub assistant_variant: MessageBubbleVariant,
}

impl Default for ChatPreview {
    fn default() -> Self {
        Self {
            messages: &[
                (
                    MessageFrom::User,
                    "What should we include in the first release?",
                ),
                (
                    MessageFrom::Assistant,
                    "Start with the smallest workflow that still feels complete.",
                ),
            ],
            reply: "I’d include composing a prompt, following a streamed answer, recovering from an error, and returning to the latest response without losing the reader’s place.",
            placeholder: "Send a message…",
            avatars: false,
            metadata: false,
            rail: false,
            assistant_variant: MessageBubbleVariant::Soft,
        }
    }
}

#[derive(Clone)]
struct ChatMessage {
    id: usize,
    from: MessageFrom,
    content: SharedString,
    animate_in: bool,
    streaming: bool,
}

struct Chat {
    messages: Rc<Vec<ChatMessage>>,
    next: usize,
    /// When the last message starts to be written, once the pause before is over.
    writing: Option<f64>,
    /// Waits with the dots showing.
    pause: Option<gpui::Task<()>>,
}

impl Chat {
    fn loading(&self) -> bool {
        self.pause.is_some() || self.writing.is_some()
    }

    fn push(&mut self, from: MessageFrom, content: SharedString) {
        Rc::make_mut(&mut self.messages).push(ChatMessage {
            id: self.next,
            from,
            content,
            animate_in: true,
            streaming: from == MessageFrom::Assistant,
        });
        self.next += 1;
    }

    fn submit(&mut self, prompt: SharedString, cx: &mut gpui::Context<Self>) {
        if self.loading() {
            return;
        }
        self.push(MessageFrom::User, prompt);
        self.push(MessageFrom::Assistant, "".into());
        let still = motion::reduced_motion(cx);
        let pause = Duration::from_millis(if still { 0 } else { 420 });
        let pause = cx.background_executor().timer(pause);
        self.pause = Some(cx.spawn(async move |this, cx| {
            pause.await;
            this.update(cx, |this, cx| {
                this.pause = None;
                this.writing = Some(motion::now(cx) + STREAM_DELAY);
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn write(&mut self, reply: &'static str, now: f64, still: bool) {
        let Some(since) = self.writing else { return };
        let count = ((now - since).max(0.) * CHARACTERS_PER_SECOND) as usize;
        let end = reply.char_indices().nth(count).map(|(end, _)| end);
        let end = end.filter(|_| !still);
        if let Some(message) = Rc::make_mut(&mut self.messages).last_mut() {
            message.content = reply[..end.unwrap_or(reply.len())].into();
            message.streaming = end.is_some();
        }
        if end.is_none() {
            self.writing = None;
        }
    }

    fn stop(&mut self) {
        (self.pause, self.writing) = (None, None);
        let messages = Rc::make_mut(&mut self.messages);
        messages.retain(|message| !message.streaming || !message.content.is_empty());
        for message in messages {
            message.streaming = false;
        }
    }
}

impl ChatPreview {
    pub fn show(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let chat = window.use_keyed_state("chat", cx, |_, _| Chat {
            messages: Rc::new(
                self.messages
                    .iter()
                    .enumerate()
                    .map(|(id, (from, content))| ChatMessage {
                        id,
                        from: *from,
                        content: (*content).into(),
                        animate_in: false,
                        streaming: false,
                    })
                    .collect(),
            ),
            next: self.messages.len(),
            writing: None,
            pause: None,
        });
        let (now, still) = (motion::now(cx), motion::reduced_motion(cx));
        let (messages, loading) = chat.update(cx, |chat, _| {
            chat.write(self.reply, now, still);
            if chat.writing.is_some() {
                window.request_animation_frame();
            }
            (chat.messages.clone(), chat.loading())
        });
        let field = window.use_keyed_state("field", cx, |window, cx| {
            Field::new(window, cx).multiline(true)
        });

        let ids: Vec<_> = messages.iter().map(|message| message.id).collect();
        let mut scroller = MessageScroller::new("scroller")
            .gap(px(16.))
            .busy(loading)
            .padding(px(12.), px(16.))
            .flex_1()
            .min_h_0();
        if self.rail {
            let messages = messages.clone();
            scroller = scroller.rail(move |index| {
                let message = &messages[index];
                TranscriptEntry::new(message.from, message.content.clone())
            });
        }
        let look = (self.avatars, self.metadata, self.assistant_variant);
        let scroller = scroller.messages(ids, move |index, _, cx| {
            let continued = index > 0 && messages[index - 1].from == messages[index].from;
            row(&messages[index], look, cx).continued(continued)
        });

        div()
            .h(px(440.))
            .w_full()
            .max_w(px(576.))
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(px(16.))
            .border_1()
            .border_color(alpha(theme.border, 0.7))
            .bg(theme.background)
            .child(scroller)
            .child(
                div()
                    .flex_none()
                    .border_t_1()
                    .border_color(alpha(theme.border, 0.6))
                    .p_2()
                    .child(
                        prompt(&field, &chat, loading, self.placeholder)
                            .border_0()
                            .bg(theme.muted),
                    ),
            )
            .into_any_element()
    }
}

fn prompt(
    field: &Entity<Field>,
    chat: &Entity<Chat>,
    loading: bool,
    placeholder: &'static str,
) -> PromptInput {
    let (submit, stop) = (chat.clone(), chat.clone());
    PromptInput::new("prompt")
        .field(field)
        .labels(PromptInputLabels {
            placeholder: placeholder.into(),
            ..PromptInputLabels::default()
        })
        .min_rows(1)
        .max_rows(1)
        .loading(loading)
        .on_submit(move |prompt, _, _, cx| {
            let prompt = SharedString::from(prompt.to_owned());
            submit.update(cx, |chat, cx| chat.submit(prompt, cx));
        })
        .on_stop(move |_, cx| {
            stop.update(cx, |chat, cx| {
                chat.stop();
                cx.notify();
            });
        })
}

fn row(
    message: &ChatMessage,
    (avatars, metadata, assistant_variant): (bool, bool, MessageBubbleVariant),
    cx: &App,
) -> Message {
    let user = message.from == MessageFrom::User;
    let reply = || {
        StreamingResponse::new("response")
            .status(if message.streaming {
                StreamingResponseStatus::Streaming
            } else {
                StreamingResponseStatus::Complete
            })
            .show_actions(false)
    };
    let bubble = MessageBubble::new("bubble")
        .variant(if user {
            MessageBubbleVariant::Solid
        } else {
            assistant_variant
        })
        // The reply's bubble pops from its corner; a sent row already rises as a whole.
        .animate_in(!user && message.animate_in)
        .child(if user {
            text(message.content.clone()).id("text").into_any_element()
        } else if message.content.is_empty() {
            reply()
                .child(MessageTyping::new("typing"))
                .into_any_element()
        } else {
            reply()
                .child(text(message.content.clone()).id("text"))
                .into_any_element()
        });
    let content = MessageContent::new()
        .when(metadata, |this| {
            let (name, state) = match (user, message.streaming) {
                (true, _) => ("You", "Now"),
                (false, true) => ("Assistant", "Responding"),
                (false, false) => ("Assistant", "Now"),
            };
            this.child(header(name, state, cx))
        })
        .child(bubble)
        .when(metadata && user, |this| {
            this.child(MessageFooter::new().child(text("Sent")))
        });
    Message::new("message", message.from)
        .animate_in(user && message.animate_in)
        .when(avatars, |this| {
            let icon = if user { lucide::USER } else { lucide::BOT };
            this.child(MessageAvatar::new().child(icon.size_3p5()))
        })
        .child(content)
}

pub fn header(name: &'static str, state: &'static str, cx: &App) -> MessageHeader {
    let name = div()
        .medium()
        .text_color(alpha(cx.theme().foreground, 0.7))
        .child(text(name));
    MessageHeader::new().child(name).child(text(state))
}
