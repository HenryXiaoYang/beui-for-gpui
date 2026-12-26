use beui::{prelude::*, swipeable_list::*};

const ITEMS: [(&str, &str, &str, &str, Icon); 4] = [
    (
        "brief",
        "Launch brief",
        "Finalize the announcement copy",
        "9:41",
        lucide::FILE_TEXT,
    ),
    (
        "feedback",
        "Client feedback",
        "Three comments need a response",
        "11:08",
        lucide::MAIL,
    ),
    (
        "review",
        "Design review",
        "Check spacing before handoff",
        "13:20",
        lucide::USER_ROUND,
    ),
    (
        "incident",
        "Flagged run",
        "Retry queue has one failed job",
        "Now",
        lucide::FLAG,
    ),
];

struct Queue {
    removed: Vec<SharedString>,
    last: SharedString,
}

fn reset(
    queue: &gpui::Entity<Queue>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let queue = queue.clone();
    let pointer = pointer("reset", window, cx);
    let color = if pointer.hovered {
        theme.foreground
    } else {
        theme.muted_foreground
    };
    let color = animated("reset-color", color, Transition::CSS, window, cx);
    pointer
        .track(div().id("reset"))
        .flex()
        .flex_none()
        .h_8()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .border_1()
        .border_color(theme.border)
        .px_3()
        .type_xs()
        .medium()
        .text_color(color)
        .cursor_pointer()
        .tab_index(0)
        .role(gpui::Role::Button)
        .aria_label("Reset")
        .on_click(move |_, _, cx| {
            queue.update(cx, |queue, cx| {
                queue.removed.clear();
                queue.last = "Queue restored".into();
                cx.notify();
            })
        })
        .child(lucide::ROTATE_CCW.size_3p5())
        .child(text("Reset").nowrap())
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let queue = window.use_keyed_state("queue", cx, |_, _| Queue {
        removed: Vec::new(),
        last: "Ready".into(),
    });
    let reset = reset(&queue, window, cx);
    let Queue { removed, last } = queue.read(cx);
    let items: Vec<_> = ITEMS
        .iter()
        .filter(|(id, ..)| !removed.iter().any(|removed| removed == id))
        .collect();
    let header = div()
        .mb_3()
        .flex()
        .items_center()
        .justify_between()
        .px_2()
        .child(
            div()
                .child(
                    div()
                        .type_sm()
                        .medium()
                        .text_color(theme.foreground)
                        .child(text("Priority queue")),
                )
                .child(
                    div()
                        .type_xs()
                        .text_color(theme.muted_foreground)
                        .child(text(last.clone())),
                ),
        )
        .child(reset);
    let footer = div()
        .mt_3()
        .mb_1()
        .flex()
        .items_center()
        .justify_between()
        .px_2()
        .type_ratio(11.)
        .medium()
        .text_color(theme.muted_foreground)
        .child(text(format!("{} open", items.len())))
        .child(text("Today"));
    let list = SwipeableList::new("queue")
        .items(
            items
                .into_iter()
                .map(|&(id, title, description, meta, icon)| {
                    SwipeItem::new(id)
                        .title(title)
                        .description(description)
                        .meta(meta)
                        .leading(
                            div()
                                .size_10()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded_full()
                                .border_1()
                                .border_color(theme.border)
                                .bg(theme.background)
                                .text_color(theme.muted_foreground)
                                .child(icon),
                        )
                        .left_actions([
                            SwipeAction::new("done", "Done", lucide::CHECK)
                                .tone(SwipeTone::Success),
                            SwipeAction::new("pin", "Pin", lucide::PIN).tone(SwipeTone::Primary),
                        ])
                        .right_actions([
                            SwipeAction::new("later", "Later", lucide::CLOCK_3)
                                .tone(SwipeTone::Warning),
                            SwipeAction::new("trash", "Trash", lucide::TRASH_2)
                                .tone(SwipeTone::Danger),
                        ])
                }),
        )
        .on_action(move |event, _, cx| {
            let title = ITEMS
                .iter()
                .find(|(id, ..)| event.item == *id)
                .map_or("", |item| item.1);
            let action = match event.action.as_ref() {
                "done" => "Done",
                "pin" => "Pin",
                "later" => "Later",
                _ => "Trash",
            };
            queue.update(cx, |queue, cx| {
                queue.last = format!("{action} · {title}").into();
                if action == "Trash" {
                    queue.removed.push(event.item.clone());
                }
                cx.notify();
            })
        });
    div()
        .flex()
        .min_h(px(384.))
        .w_full()
        .items_center()
        .justify_center()
        .child(
            div()
                .relative()
                .w_full()
                .max_w(px(384.))
                .rounded_3xl()
                .border_1()
                .border_color(theme.border)
                .bg(theme.background)
                .p_2()
                .child(
                    box_shadow(
                        px(24.),
                        [shadow(0., 25., 50., -12., alpha(gpui::black(), 0.25))],
                    )
                    .border(1.),
                )
                .child(header)
                .child(list)
                .child(footer),
        )
        .into_any_element()
}
