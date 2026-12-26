use beui::{
    message::{
        Message, MessageAvatar, MessageBubble, MessageBubbleVariant, MessageContent, MessageFooter,
        MessageFrom, MessageGroup, MessageHeader, MessageSpacing,
    },
    prelude::*,
    streaming_response::{StreamingResponse, StreamingResponseStatus},
};
use std::time::Duration;

struct Replay {
    run: usize,
    step: usize,
    /// Brings the next message.
    timer: Option<gpui::Task<()>>,
}

impl Replay {
    fn next(&mut self, cx: &mut gpui::Context<Self>) {
        let wait = match self.step {
            0 => 650,
            1 => 900,
            _ => return,
        };
        let wait = cx.background_executor().timer(Duration::from_millis(wait));
        self.timer = Some(cx.spawn(async move |this, cx| {
            wait.await;
            this.update(cx, |this, cx| {
                this.step += 1;
                this.next(cx);
                cx.notify();
            })
            .ok();
        }));
    }
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let state = window.use_keyed_state("replay", cx, |_, cx| {
        let mut state = Replay {
            run: 0,
            step: 0,
            timer: None,
        };
        state.next(cx);
        state
    });
    let (run, step) = {
        let state = state.read(cx);
        (state.run, state.step)
    };
    let header = |name, state| {
        let name = div()
            .medium()
            .text_color(alpha(theme.foreground, 0.7))
            .child(text(name));
        MessageHeader::new().child(name).child(text(state))
    };
    let reply = |content| {
        MessageBubble::new("bubble").child(
            StreamingResponse::new("response")
                .status(StreamingResponseStatus::Complete)
                .show_actions(false)
                .child(text(content)),
        )
    };
    let question = Message::new("question", MessageFrom::User)
        .child(
            MessageAvatar::new()
                .text_color(theme.foreground)
                .child(lucide::USER.size_3p5()),
        )
        .child(
            MessageContent::new()
                .child(header("You", "Now"))
                .child(
                    MessageBubble::new("bubble")
                        .variant(MessageBubbleVariant::Solid)
                        .child(text("Can you turn these notes into a launch update?")),
                )
                .child(MessageFooter::new().child(text("Delivered"))),
        );
    let draft = (step >= 1).then(|| {
        Message::new("draft", MessageFrom::Assistant)
            .child(MessageAvatar::new().child(lucide::BOT.size_3p5()))
            .child(
                MessageContent::new()
                    .child(header("Assistant", "Just now"))
                    .child(reply(
                        "Absolutely. I’ll keep it concise and lead with what changed.",
                    )),
            )
    });
    let follow_up = (step >= 2).then(|| {
        Message::new("follow-up", MessageFrom::Assistant)
            .child(MessageAvatar::new().placeholder())
            .child(MessageContent::new().child(reply(
                "Do you want the tone to feel more technical or more customer-facing?",
            )))
    });
    let hover = pointer("replay-pointer", window, cx);
    let color = if hover.hovered {
        theme.foreground
    } else {
        theme.muted_foreground
    };
    let color = animated("replay-color", color, Transition::CSS, window, cx);
    let button = hover
        .track(div().id("replay-button"))
        .role(gpui::Role::Button)
        .aria_label("Replay")
        .cursor_pointer()
        .flex()
        .items_center()
        .h_8()
        .gap_1p5()
        .px_3()
        .rounded_full()
        .border_1()
        .border_color(theme.border)
        .type_xs()
        .medium()
        .text_color(color)
        .child(lucide::ROTATE_CCW.size_3p5())
        .child(text("Replay").nowrap())
        .on_click(move |_, _, cx| {
            state.update(cx, |state, cx| {
                state.run += 1;
                state.step = 0;
                state.next(cx);
                cx.notify();
            });
        });
    div()
        .flex()
        .flex_col()
        .justify_center()
        .h(px(410.))
        .w_full()
        .max_w(px(576.))
        .px_3()
        .child(
            div().id(("run", run)).child(
                MessageGroup::new()
                    .spacing(MessageSpacing::Default)
                    .message(question)
                    .messages(draft)
                    .messages(follow_up),
            ),
        )
        .child(
            div()
                .flex()
                .items_end()
                .justify_center()
                .h_11()
                .child(button),
        )
        .into_any_element()
}
