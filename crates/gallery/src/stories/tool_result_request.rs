use super::tool_result_terminal::{Demo, stage};
use beui::{
    prelude::*,
    tool_result::{CodeLanguage, ToolResult, ToolResultKind, ToolResultOutput, ToolResultStatus},
};

const RESPONSE: &str = r#"{
  "error": "rate_limit_exceeded",
  "retryAfter": 30,
  "requestId": "req_8f21"
}"#;

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let demo = window.use_keyed_state("demo", cx, |_, cx| {
        let mut demo = Demo::new(3, 600, ToolResultStatus::Error);
        demo.start(cx);
        demo
    });
    let Demo {
        run,
        visible,
        status,
        ..
    } = *demo.read(cx);
    let (title, meta) = if status == ToolResultStatus::Running {
        ("Fetching project activity", "GET /v1/activity")
    } else {
        ("Request failed", "429")
    };
    let output = match visible {
        0 => ToolResultOutput::new("output", "Preparing request…"),
        1 => ToolResultOutput::new("output", "GET /v1/activity\nConnecting…"),
        2 => ToolResultOutput::new("output", "GET /v1/activity\nWaiting for response…"),
        _ => ToolResultOutput::new("response", RESPONSE)
            .language(CodeLanguage::Json)
            .wrap(false)
            .text_color(alpha(cx.theme().foreground, 0.85)),
    };
    let result = ToolResult::new(("result", run), "http.request", title)
        .kind(ToolResultKind::Request)
        .status(status)
        .meta(meta)
        .copy_text(RESPONSE)
        .collapse_on_complete(false)
        .max_height(150.)
        .child(output);
    stage(result, demo, window, cx)
}
