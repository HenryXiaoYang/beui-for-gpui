use beui::{Transform, prelude::*, prompt_input::*};
use gpui::{Entity, ObjectFit, Task};
use std::time::Duration;

#[derive(Default)]
struct Demo {
    /// The answer on its way.
    answer: Option<Task<()>>,
    sent: bool,
    notice: Option<SharedString>,
}

/// A model's logo is its maker's favicon.
fn model(value: &'static str, label: &'static str, favicon: &'static str) -> PromptModel {
    PromptModel::new(value, label).icon(PromptIcon::draw(move || {
        gpui::img(favicon)
            .size_4()
            .rounded(px(4.))
            .object_fit(ObjectFit::Contain)
            .with_fallback(|| lucide::BOT.size_4().into_any_element())
    }))
}

fn action(
    value: &'static str,
    label: &'static str,
    about: &'static str,
    icon: Icon,
) -> PromptAction {
    PromptAction::new(value, label)
        .description(about)
        .icon(icon)
}

fn command(
    value: &'static str,
    label: &'static str,
    about: &'static str,
    icon: Icon,
) -> PromptCommand {
    PromptCommand::new(value, label)
        .description(about)
        .icon(icon)
}

/// The preview, and under it a disabled input with a text that is hard to wrap.
pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let text = format!(
        "Long{} 👩‍👩‍👧 é {}\n\nand (so) on.\n",
        "word".repeat(24),
        "今天天气很好我们去公园散步吧".repeat(2),
    );
    let disabled = PromptInput::new("disabled")
        .default_value(text)
        .max_rows(3)
        .models([PromptModel::new("a", "A")])
        .model("gone")
        .actions([PromptAction::new("a", "A")])
        .disabled(true);
    div()
        .relative()
        .flex()
        .w_full()
        .h(px(460.))
        .items_center()
        .justify_center()
        .child(preview(window, cx))
        .child(
            div()
                .absolute()
                .left(px(40.))
                .top(px(306.))
                .w(px(480.))
                .child(disabled),
        )
        .into_any_element()
}

fn preview(window: &mut Window, cx: &mut App) -> AnyElement {
    let demo = window.use_keyed_state("demo", cx, |_, _| Demo::default());
    let (submitted, stopped, chosen, found) =
        (demo.clone(), demo.clone(), demo.clone(), demo.clone());
    let actions = [
        action(
            "image",
            "Attach image",
            "Add a screenshot or visual reference.",
            lucide::IMAGE_PLUS,
        ),
        action(
            "skill",
            "Use a skill",
            "Give the agent a specialized workflow.",
            lucide::PUZZLE,
        ),
        action(
            "context",
            "Add context",
            "Include a file with supporting details.",
            lucide::FILE_TEXT,
        ),
    ];
    let input = PromptInput::new("prompt")
        .default_value("Review the current implementation and suggest the next improvement.")
        .models([
            model("gpt-5.2", "GPT-5.2", "https://openai.com/favicon.ico"),
            model(
                "claude-sonnet-4",
                "Claude Sonnet 4",
                "https://www.anthropic.com/favicon.ico",
            ),
            model(
                "gemini-3.6-flash",
                "Gemini 3.6 Flash",
                "https://deepmind.google/favicon.ico",
            ),
            model("grok-4.5", "Grok 4.5", "https://x.ai/favicon.ico"),
            model(
                "mistral-large-3",
                "Mistral Large 3",
                "https://mistral.ai/favicon.ico",
            ),
        ])
        .default_model("gpt-5.2")
        .actions(actions)
        .on_action(move |action, _, cx| {
            let name = match action.as_ref() {
                "image" => "Attach image",
                "skill" => "Use a skill",
                _ => "Add context",
            };
            notify(&chosen, format!("{name} selected."), cx);
        })
        .commands([
            command(
                "review",
                "Review",
                "Check the open changes",
                lucide::SCAN_SEARCH,
            ),
            command("fix", "Fix", "Repair a failing test", lucide::BUG),
            command(
                "plan",
                "Plan",
                "Break the task into steps",
                lucide::LIST_CHECKS,
            ),
            command(
                "summarize",
                "Summarize",
                "Shorten the thread",
                lucide::FILE_TEXT,
            ),
        ])
        .on_command(move |command, _, cx| {
            notify(&found, format!("Command /{command} added."), cx);
        })
        .loading(demo.read(cx).answer.is_some())
        .on_submit(move |_, _, _, cx| {
            submitted.update(cx, |demo, cx| {
                demo.sent = false;
                demo.notice = None;
                demo.answer = Some(cx.spawn(async move |demo, cx| {
                    let answer = cx.background_executor().timer(Duration::from_millis(900));
                    answer.await;
                    demo.update(cx, |demo, cx| {
                        demo.answer = None;
                        demo.sent = true;
                        cx.notify();
                    })
                    .ok();
                }));
                cx.notify();
            });
        })
        .on_stop(move |_, cx| {
            stopped.update(cx, |demo, cx| {
                demo.answer = None;
                cx.notify();
            });
        });
    let message = {
        let demo = demo.read(cx);
        if demo.sent {
            Some("Prompt sent to the selected model.".into())
        } else {
            demo.notice.clone()
        }
    };
    div()
        .flex()
        .h(px(360.))
        .w_full()
        .max_w(px(576.))
        .flex_col()
        .justify_center()
        .child(input)
        .child(
            div()
                .h_8()
                .px_2()
                .pt_2()
                .type_xs()
                .text_color(cx.theme().muted_foreground)
                .children(status(message, window, cx)),
        )
        .into_any_element()
}

fn notify(demo: &Entity<Demo>, notice: String, cx: &mut App) {
    demo.update(cx, |demo, cx| {
        demo.notice = Some(notice.into());
        cx.notify();
    });
}

/// One message at a time: the next one waits until the last has faded out.
fn status(
    message: Option<SharedString>,
    window: &mut Window,
    cx: &mut App,
) -> Option<impl IntoElement + use<>> {
    let reduce = motion::reduced_motion(cx);
    let shown = window.use_keyed_state("message", cx, |_, _| None::<SharedString>);
    let fade = Transition::tween(if reduce { 0. } else { 0.18 }, Ease::OUT);
    let mut now = shown.read(cx).clone();
    let open = now.is_some() && now == message;
    let mut there = presence("message-fade", open, fade, fade, window, cx);
    if there.is_none() && now != message {
        shown.update(cx, |shown, _| shown.clone_from(&message));
        now = message;
        there = presence("message-fade", now.is_some(), fade, fade, window, cx);
    }
    let (now, there) = now.zip(there)?;
    let y = if there.open && !reduce {
        3. * (1. - there.progress)
    } else {
        0.
    };
    Some(
        effect(div().child(text(now)))
            .opacity(there.progress)
            .transform(Transform::new().translate(0., y)),
    )
}
