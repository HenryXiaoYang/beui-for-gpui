use super::agent_activity_text::{demo, stage};
use beui::{
    agent_activity::{AgentActivityKind, AgentActivitySearch, AgentSearchResult},
    prelude::*,
};

const GOOGLE: Icon = Icon::new(&[
    "M21.35 12.23c0-.65-.06-1.28-.17-1.89H12v3.79h5.25a4.5 4.5 0 0 1-1.95 2.87v2.46h3.16c1.85-1.71 2.89-4.22 2.89-7.23Z",
    "M12 21.75c2.64 0 4.86-.87 6.46-2.29L15.3 17c-.87.58-1.98.92-3.3.92a5.7 5.7 0 0 1-5.35-3.93H3.39v2.54A9.75 9.75 0 0 0 12 21.75Z",
    "M6.65 13.99A5.85 5.85 0 0 1 6.34 12c0-.69.12-1.36.31-1.99V7.47H3.39A9.76 9.76 0 0 0 2.25 12c0 1.63.39 3.18 1.14 4.53l3.26-2.54Z",
    "M12 6.08c1.44 0 2.73.49 3.75 1.47l2.78-2.78A9.34 9.34 0 0 0 12 2.25a9.75 9.75 0 0 0-8.61 5.22l3.26 2.54A5.7 5.7 0 0 1 12 6.08Z",
]);
const GITHUB: Icon = Icon::new(&[
    "M12 2a10 10 0 0 0-3.16 19.49c.5.09.68-.22.68-.48v-1.87c-2.78.6-3.37-1.18-3.37-1.18-.45-1.16-1.11-1.47-1.11-1.47-.91-.62.07-.61.07-.61 1 .07 1.53 1.03 1.53 1.03.9 1.53 2.35 1.09 2.92.83.09-.65.35-1.09.64-1.34-2.22-.25-4.55-1.11-4.55-4.94 0-1.09.39-1.98 1.03-2.68-.1-.25-.45-1.27.1-2.64 0 0 .84-.27 2.75 1.02A9.58 9.58 0 0 1 12 6.82c.85 0 1.71.11 2.51.34 1.91-1.29 2.75-1.02 2.75-1.02.55 1.37.2 2.39.1 2.64.64.7 1.03 1.59 1.03 2.68 0 3.84-2.34 4.68-4.57 4.93.36.31.68.92.68 1.85v2.77c0 .27.18.58.69.48A10 10 0 0 0 12 2Z",
]);
const WIKIPEDIA: Icon = Icon::new(&[
    "M1.5 4h6v1.2H6l4.08 10.73 1.26-3.12L8.45 5.2H7.2V4h6v1.2h-1.47l1.66 4.57 1.82-4.57H13.8V4h4.9v1.2h-1.45l-3.19 7.92 1.08 2.81L19.48 5.2H18V4h4.5v1.2h-1.42L15.25 20h-1.2l-1.91-4.86L10.18 20H8.92L3.25 5.2H1.5V4Z",
]);
const VERCEL: Icon = Icon::new(&["m12 3 10 18H2L12 3Z"]);

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let results = [
        (
            "google",
            "Google for Developers",
            "developers.google.com",
            GOOGLE,
        ),
        ("github", "GitHub", "github.com", GITHUB),
        ("wikipedia", "Wikipedia", "wikipedia.org", WIKIPEDIA),
        ("vercel", "Vercel Docs", "vercel.com/docs", VERCEL),
    ];
    let (demo, step, activity) = demo(&[650, 1300, 1950, 2600, 3900], window, cx);
    let more = if step >= results.len() { 7 } else { 0 };
    let results = results.into_iter().take(step);
    let results = results.map(|(id, title, domain, icon)| {
        let result = AgentSearchResult::new(id, title).domain(domain);
        result.icon(move |_, cx| {
            let color = cx.theme().muted_foreground;
            icon.size_3p5().stroke_width(0.).filled(color)
        })
    });
    let search = AgentActivitySearch::new("search", "accessible animation patterns for React")
        .results(results)
        .more_count(more);
    let activity = activity
        .content_type(AgentActivityKind::Search)
        .item(search);
    stage(activity, demo, 512., 330., window, cx)
}
