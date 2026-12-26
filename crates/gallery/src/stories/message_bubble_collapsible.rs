use beui::{
    message::{
        Message, MessageAvatar, MessageBubble, MessageBubbleCollapsible, MessageContent,
        MessageFrom, MessageHeader,
    },
    prelude::*,
};

pub fn story(_: &mut Window, cx: &mut App) -> AnyElement {
    let foreground = cx.theme().foreground;
    let summary = MessageBubbleCollapsible::new("summary")
        .collapsed_lines(4)
        .paragraph_gap(px(12.))
        .paragraph(text("The release is ready for a focused rollout. The main conversation flow, keyboard navigation, error recovery, and reduced-motion behavior are all covered."))
        .paragraph(text("I would keep advanced workflow controls out of this version. They add configuration without improving the first-run experience, and the usage data from this release will give us a better basis for those decisions."))
        .paragraph(text("Before publishing, run the accessibility suite once more and verify the streaming behavior with a long response on a smaller viewport."));
    let name = div()
        .medium()
        .text_color(alpha(foreground, 0.7))
        .child(text("Assistant"));
    div()
        .flex()
        .items_start()
        .h(px(410.))
        .w_full()
        .max_w(px(576.))
        .px_3()
        .pt(px(56.))
        .child(
            Message::new("message", MessageFrom::Assistant)
                .child(MessageAvatar::new().child(lucide::BOT.size_3p5()))
                .child(
                    MessageContent::new()
                        .child(MessageHeader::new().child(name).child(text("Summary")))
                        .child(
                            MessageBubble::new("bubble")
                                .max_w(gpui::relative(0.9))
                                .child(
                                    div()
                                        .w_full()
                                        .text_color(alpha(foreground, 0.9))
                                        .child(summary),
                                ),
                        ),
                ),
        )
        .into_any_element()
}
