use beui::{
    overflow_actions::{OverflowActionItem, OverflowActions, OverflowActionsSize},
    prelude::*,
};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let expanded = window.use_keyed_state("expanded", cx, |_, _| false);
    let item = |id, label, icon: Icon| OverflowActionItem::new(id, label).icon(icon);
    div()
        .flex()
        .flex_col()
        .w_full()
        .items_center()
        .gap_6()
        .child(
            OverflowActions::new("actions")
                .primary_action(item("preview", "Preview", lucide::EYE))
                .primary_action(item("pin", "Pin", lucide::PIN))
                .overflow_action(item("branch", "Branch", lucide::GIT_BRANCH))
                .overflow_action(item("schedule", "Schedule", lucide::CALENDAR_CLOCK))
                .expanded(*expanded.read(cx))
                .on_expanded_change(move |value, _, cx| {
                    expanded.update(cx, |expanded, cx| {
                        *expanded = value;
                        cx.notify();
                    })
                })
                .open_label("Open action rail")
                .close_label("Collapse action rail"),
        )
        .child(
            OverflowActions::new("small")
                .size(OverflowActionsSize::Sm)
                .default_expanded(true)
                .collapse_on_action(true)
                .primary_action(OverflowActionItem::new("copy", "Copy"))
                .primary_action(OverflowActionItem::new("move", "Move").disabled(true))
                .overflow_action(OverflowActionItem::new("archive", "Archive")),
        )
        .into_any_element()
}
