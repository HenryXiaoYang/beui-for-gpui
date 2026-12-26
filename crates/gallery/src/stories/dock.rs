use beui::{
    dock::{Dock, DockItem, DockSeparator},
    prelude::*,
    vector::{Placement, SvgPath, drawing},
};

const ITEMS: [(&str, Icon); 5] = [
    ("Home", lucide::HOUSE),
    ("Mail", lucide::MAIL),
    ("Calendar", lucide::CALENDAR),
    ("Music", lucide::MUSIC),
    ("Discover", lucide::COMPASS),
];

const GITHUB: &str = "M12 .5C5.65.5.5 5.65.5 12.02c0 5.1 3.29 9.43 7.86 10.96.58.1.79-.25.79-.56v-2.01c-3.2.7-3.87-1.54-3.87-1.54-.52-1.33-1.27-1.68-1.27-1.68-1.04-.71.08-.69.08-.69 1.15.08 1.76 1.18 1.76 1.18 1.02 1.76 2.68 1.25 3.34.96.1-.74.4-1.25.73-1.54-2.55-.29-5.24-1.28-5.24-5.69 0-1.26.45-2.29 1.18-3.1-.12-.29-.51-1.46.11-3.04 0 0 .96-.31 3.15 1.18.91-.25 1.89-.38 2.87-.39.97 0 1.96.13 2.87.39 2.19-1.49 3.15-1.18 3.15-1.18.62 1.58.23 2.75.11 3.04.74.81 1.18 1.84 1.18 3.1 0 4.42-2.7 5.4-5.27 5.68.42.36.78 1.07.78 2.16v3.2c0 .31.21.67.8.56 4.57-1.53 7.85-5.86 7.85-10.96C23.5 5.65 18.35.5 12 .5Z";

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let active = window.use_keyed_state("active", cx, |_, _| "Home");
    let current = *active.read(cx);
    let item = |label: &'static str, icon: Icon| {
        let active = active.clone();
        DockItem::new(label)
            .aria_label(label)
            .active(current == label)
            .on_click(move |_, _, cx| {
                active.update(cx, |active, cx| {
                    *active = label;
                    cx.notify();
                })
            })
            .child(icon.size_5())
    };
    let github = drawing(|bounds, window, _| {
        let color = window.text_style().color;
        SvgPath::parse(GITHUB).fill(Placement::fit(bounds, 24., 24.), color, window);
    });
    let mut dock = Dock::new("dock");
    for (label, icon) in ITEMS {
        dock = dock.item(item(label, icon));
    }
    div()
        .flex()
        .w_full()
        .justify_center()
        .child(
            dock.child(DockSeparator::new())
                .item(item("Settings", lucide::SETTINGS))
                .item(DockItem::new("github").child(github.size_5())),
        )
        .into_any_element()
}
