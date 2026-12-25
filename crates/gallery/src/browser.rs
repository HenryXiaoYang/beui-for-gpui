//! A window with a list of stories.

use crate::{Story, player::Stage, stories::STORIES};
use beui::{Theme, prelude::*};
use gpui::{Bounds, Context, Entity, Render, WindowBounds, WindowOptions};

struct Browser {
    story: &'static Story,
    stage: Entity<Stage>,
}

pub fn open(first: Option<&'static Story>) {
    beui::application().run(move |cx| {
        cx.set_http_client(std::sync::Arc::new(crate::photos::Photos));
        beui::init(cx);
        let bounds = Bounds::centered(None, size(px(1200.), px(800.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };
        cx.open_window(options, move |_, cx| {
            let story = first.unwrap_or(&STORIES[0]);
            let stage = cx.new(|_| Stage(story));
            cx.new(|_| Browser { story, stage })
        })
        .detach_and_log_err(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
    });
}

impl Render for Browser {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let mut category = "";
        let mut rows: Vec<AnyElement> = Vec::new();
        for story in STORIES {
            if story.category != category {
                category = story.category;
                let title = text(category).tracking(0.05);
                let row = div()
                    .px_3()
                    .pt_4()
                    .pb_1()
                    .type_xs()
                    .text_color(theme.muted_foreground);
                rows.push(row.child(title).into_any_element());
            }
            let selected = story.key == self.story.key;
            rows.push(
                div()
                    .id(story.key)
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .type_sm()
                    .cursor_pointer()
                    .when(selected, |this| this.bg(theme.border_strong))
                    .hover(|style| style.bg(theme.border))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.story = story;
                        this.stage = cx.new(|_| Stage(story));
                        cx.notify();
                    }))
                    .child(text(story.name).truncate())
                    .into_any_element(),
            );
        }
        let toggle = div()
            .id("theme")
            .px_3()
            .py_2()
            .type_sm()
            .cursor_pointer()
            .child(text(if theme.dark {
                "Light mode"
            } else {
                "Dark mode"
            }))
            .on_click(|_, _, cx| {
                let next = if cx.theme().dark {
                    Theme::light()
                } else {
                    Theme::dark()
                };
                next.set(cx);
            });
        div()
            .size_full()
            .flex()
            .bg(theme.background)
            .text_color(theme.foreground)
            .font_family(beui::font::SANS)
            .child(
                div()
                    .w(px(240.))
                    .h_full()
                    .flex()
                    .flex_col()
                    .border_r_1()
                    .border_color(theme.border)
                    .child(
                        div()
                            .id("stories")
                            .flex_1()
                            .overflow_y_scroll()
                            .p_2()
                            .children(rows),
                    )
                    .child(toggle),
            )
            .child(div().flex_1().h_full().child(self.stage.clone()))
    }
}
