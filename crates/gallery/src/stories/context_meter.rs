use beui::{
    button::{Button, ButtonSize, ButtonVariant},
    context_meter::{ContextMeter, ContextSegment},
    prelude::*,
};
use std::time::Duration;

const LIMIT: u64 = 200_000;
const SYSTEM: u64 = 6_200;
const TOOLS: u64 = 14_800;
const FILES: u64 = 38_500;
const ROOM: u64 = LIMIT - SYSTEM - TOOLS - FILES;
/// Each demo message adds roughly one long exchange.
const MESSAGE: u64 = 18_000;

struct Demo {
    messages: u64,
    compacting: Option<gpui::Task<()>>,
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let demo = window.use_keyed_state("demo", cx, |_, _| Demo {
        messages: 84_000,
        compacting: None,
    });
    let (messages, compacting) = {
        let demo = demo.read(cx);
        (demo.messages, demo.compacting.is_some())
    };
    let (compacted, added) = (demo.clone(), demo);
    div()
        .flex()
        .items_end()
        .gap_2()
        .min_h(px(288.))
        .child(
            ContextMeter::new("meter", LIMIT)
                .segment(ContextSegment::new("system", "System prompt", SYSTEM))
                .segment(ContextSegment::new("tools", "Tools", TOOLS))
                .segment(ContextSegment::new("files", "Files", FILES))
                .segment(ContextSegment::new("messages", "Messages", messages))
                .compacting(compacting)
                .on_compact(move |_, cx| {
                    compacted.update(cx, |demo, cx| {
                        // Stands in for the model summarizing the conversation.
                        let wait = cx.background_executor().timer(Duration::from_millis(900));
                        demo.compacting = Some(cx.spawn(async move |this, cx| {
                            wait.await;
                            this.update(cx, |demo, cx| {
                                demo.messages = 9_000;
                                demo.compacting = None;
                                cx.notify();
                            })
                            .ok();
                        }));
                        cx.notify();
                    });
                }),
        )
        .child(
            Button::new("add")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .disabled(messages >= ROOM)
                .on_click(move |_, _, cx| {
                    added.update(cx, |demo, cx| {
                        demo.messages = (demo.messages + MESSAGE).min(ROOM);
                        cx.notify();
                    });
                })
                .child(lucide::PLUS.size_3p5())
                .label("Add message"),
        )
        .into_any_element()
}
