use beui::{
    morphing_tabs::{MorphingTab, MorphingTabs},
    prelude::*,
    shader,
};
use gpui::black;

const ROOMS: [(&str, &str, &str, &str, u32); 3] = [
    (
        "room-2",
        "QUIET FOCUS",
        "Room 2",
        "A small space for the work that needs a little more air around it.",
        0xdb5b2f,
    ),
    (
        "general",
        "SHARED SPACE",
        "General",
        "The common room for notes, links and the ideas that are still finding their shape.",
        0x1bb273,
    ),
    (
        "archive",
        "KEPT CLOSE",
        "Archive",
        "Past rooms stay available without competing with the conversations in motion.",
        0x7a6de2,
    ),
];

/// `radial-gradient(circle at 1px 1px, #dfe2e3 1px, transparent 1.5px)`, every 4.8rem.
const DOTS: &str = "
fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let q = p - floor(p / 76.8) * 76.8;
    let a = clamp((1.5 - distance(q, vec2<f32>(1.0))) / 0.5, 0.0, 1.0);
    return vec4<f32>(vec3<f32>(223.0, 226.0, 227.0) / 255.0 * a, a);
}";

fn room(id: &str, window: &Window) -> impl IntoElement + use<> {
    let (_, eyebrow, title, detail, accent) = ROOMS
        .into_iter()
        .find(|room| room.0 == id)
        .unwrap_or(ROOMS[0]);
    let wide = window.viewport_size().width >= px(768.);
    div()
        .relative()
        .min_h(px(256.))
        .child(shader(DOTS).cover())
        .map(|this| {
            if wide {
                this.px_12().py_10()
            } else {
                this.px_7().py_8()
            }
        })
        .child(
            div()
                .relative()
                .max_w(px(576.))
                .child(
                    div()
                        // Lines of 16.32 in beUI. GPUI rounds that up to a half pixel before the
                        // layout, which would move everything below.
                        .type_px(10.88, 16.)
                        .medium()
                        .text_color(alpha(black(), 0.4))
                        .child(text(eyebrow).tracking(0.24)),
                )
                .child(
                    div()
                        .mt_3()
                        .font_family(beui::font::DISPLAY)
                        .font_weight(gpui::FontWeight::LIGHT)
                        .text_color(rgb(0x151515))
                        .map(|this| {
                            if wide {
                                this.type_px(48., 48.)
                            } else {
                                this.type_3xl()
                            }
                        })
                        .child(text(title).tracking(-0.055)),
                )
                .child(
                    div()
                        .mt_4()
                        .max_w(px(448.))
                        .text_color(alpha(black(), 0.55))
                        .type_px(if wide { 16. } else { 14. }, 24.)
                        .child(text(detail)),
                )
                .child(
                    div()
                        .mt_8()
                        .flex()
                        .items_center()
                        .gap_3()
                        .type_xs()
                        .medium()
                        .text_color(alpha(black(), 0.5))
                        .child(div().flex_none().size_2().rounded_full().bg(rgb(accent)))
                        .child(text("drag any room to reorder")),
                ),
        )
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let state = window.use_keyed_state("rooms", cx, |_, _| {
        let rooms = ROOMS.map(|room| SharedString::from(room.0)).to_vec();
        (rooms, Some(SharedString::from("room-2")))
    });
    let (rooms, value) = state.read(cx).clone();
    let wide = window.viewport_size().width >= px(768.);
    let tabs = rooms.into_iter().map(|id| {
        let title = ROOMS.iter().find(|room| id == room.0).map_or("", |r| r.2);
        MorphingTab::new(id.clone(), title).content(move |window, _| room(&id, window))
    });
    let (ordered, closed) = (state.clone(), state.clone());
    div()
        .flex()
        .w_full()
        .min_w_0()
        .items_center()
        .justify_center()
        .bg(rgb(0x242424))
        .p(px(if wide { 32. } else { 12. }))
        .child(
            MorphingTabs::new("rooms")
                .tabs(tabs)
                .value(value)
                .on_change(move |id, _, cx| {
                    state.update(cx, |state, cx| {
                        state.1 = Some(id.clone());
                        cx.notify();
                    })
                })
                .on_order_change(move |ids, _, cx| {
                    ordered.update(cx, |state, cx| {
                        state.0 = ids.to_vec();
                        cx.notify();
                    })
                })
                .on_close(move |id, _, cx| {
                    closed.update(cx, |(rooms, value), cx| {
                        rooms.retain(|room| room != id);
                        if value.as_ref() == Some(id) {
                            *value = rooms.first().cloned();
                        }
                        cx.notify();
                    })
                })
                .aria_label("Rooms")
                .w_full()
                .max_w(px(1024.)),
        )
        .into_any_element()
}
