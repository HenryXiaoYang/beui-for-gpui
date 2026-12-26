use beui::{
    aspect_ratio::{AspectRatio, AspectRatioImage},
    interaction::focus_visible,
    prelude::*,
    tabs::{Tab, Tabs},
};
use gpui::Role;

const PHOTO: &str =
    "https://images.unsplash.com/photo-1470770841072-f978cf4d019e?auto=format&fit=crop&w=1000&q=80";

const RATIOS: [(&str, f32); 9] = [
    ("21:9", 21. / 9.),
    ("16:9", 16. / 9.),
    ("3:2", 3. / 2.),
    ("4:3", 4. / 3.),
    ("1:1", 1.),
    ("4:5", 4. / 5.),
    ("3:4", 3. / 4.),
    ("2:3", 2. / 3.),
    ("9:16", 9. / 16.),
];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let value = window.use_keyed_state("ratio", cx, |_, _| SharedString::from("16:9"));
    let current = value.read(cx).clone();
    let ratio = RATIOS
        .iter()
        .find(|(label, _)| current == *label)
        .map_or(16. / 9., |(_, ratio)| *ratio);
    let mut tabs = Tabs::new("tabs")
        .aria_label("Aspect ratio")
        .value(current.clone())
        .on_change(move |picked, _, cx| {
            let picked = picked.clone();
            value.update(cx, |value, cx| {
                *value = picked;
                cx.notify();
            });
        })
        // beUI's `mx-auto` does nothing here, as its row sits in one that hugs it.
        .list_style(|style| style.bg(theme.muted));
    for (label, _) in RATIOS {
        tabs = tabs.tab(
            Tab::new(label, label)
                .indicator_color(theme.background)
                .selected_color(theme.foreground)
                .min_h_9()
                .px_3()
                .type_xs(),
        );
    }
    let focus = window.use_keyed_state("panel", cx, |_, cx| cx.focus_handle());
    let focus = focus.read(cx).clone();
    let ringed = focus_visible("panel-ring", &focus, window, cx);
    let panel = div()
        .id("preview")
        .role(Role::TabPanel)
        .aria_label(current)
        .track_focus(&focus.tab_stop(true))
        .mt_6()
        .flex()
        .h(px(400.))
        .w_full()
        .items_center()
        .justify_center()
        .rounded_2xl()
        .relative()
        .when(ringed, |this| {
            this.child(box_shadow(px(16.), [ring(2., theme.ring)]))
        })
        .child(
            AspectRatio::new("photo")
                .ratio(ratio)
                .bg(theme.muted)
                .max_w(px((360. * ratio).min(440.)))
                .rounded(px(16.))
                .image(
                    AspectRatioImage::new(PHOTO, 1000., 667.)
                        .alt("A lakeside cabin beneath mountains, reflected in the water"),
                ),
        );
    div()
        .w_full()
        .max_w(px(576.))
        .min_w_0()
        .px_4()
        .py_6()
        .child(tabs)
        .child(panel)
        .into_any_element()
}
