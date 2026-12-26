use beui::{
    center_morph_modal::CenterMorphModal, interaction::focus_visible, prelude::*, text::tracking,
};
use gpui::{Div, Role, Stateful, accesskit::HasPopup};

const LINK: &str = "https://pro.beui.dev/?utm_source=beui&utm_medium=component_preview&utm_campaign=center_morph_modal";
const DESCRIPTION: &str = "Go beyond individual components with premium animated sections and complete Next.js templates.";

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    let modal = CenterMorphModal::new("pro")
        .aria_label("beUI Pro")
        .aria_description(DESCRIPTION)
        .trigger(|modal, window, cx| {
            let modal = modal.clone();
            pill("open", window, cx, |this| {
                this.h_10()
                    .role(Role::Button)
                    .aria_label("Open modal")
                    .aria_expanded(modal.is_open())
                    .aria(|node| node.set_has_popup(HasPopup::Dialog))
                    .child(text("Open modal").nowrap())
                    .on_click(move |_, window, cx| modal.toggle(window, cx))
            })
        })
        .content(|_, window, cx| content(window, cx));
    div()
        .flex()
        .min_h(px(420.))
        .w_full()
        .items_center()
        .justify_center()
        .child(modal)
        .into_any_element()
}

/// A dark pill that shrinks while pressed.
fn pill(
    id: &'static str,
    window: &mut Window,
    cx: &mut App,
    build: impl FnOnce(Stateful<Div>) -> Stateful<Div>,
) -> AnyElement {
    let theme = *cx.theme();
    window.with_id(id, |window| {
        let pointer = pointer("pointer", window, cx);
        let press = Transition::css(0.12, Ease::OUT);
        let scale = if pointer.pressed { 0.97 } else { 1. };
        let scale = animated("scale", scale, press, window, cx);
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx).clone().tab_index(0).tab_stop(true);
        let ringed = focus_visible("ring", &focus, window, cx);
        let rings = [ring(2., theme.background), ring(4., theme.ring)];
        let pill = div()
            .id(id)
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(theme.primary)
            .px_5()
            .type_sm()
            .medium()
            .text_color(theme.primary_foreground)
            .cursor_pointer()
            .track_focus(&focus)
            .when(ringed, |this| this.child(box_shadow(px(9999.), rings)));
        effect(pointer.track(build(pill)))
            .transform(beui::Transform::new().scale(scale))
            .into_any_element()
    })
}

fn content(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let wide = window.viewport_size().width >= px(640.);
    let features = [
        "Premium animated sections",
        "Complete Next.js templates",
        "Editable source and private registry",
    ];
    div()
        .p(px(if wide { 32. } else { 28. }))
        .child(
            div()
                .type_sm()
                .medium()
                .text_color(theme.muted_foreground)
                .child(text("beUI Pro")),
        )
        .child(
            div()
                .mt_5()
                .max_w(px(320.))
                .pr_8()
                .font_family(beui::font::DISPLAY)
                .type_2xl()
                .medium()
                .text_color(theme.foreground)
                .child(text("Ship the whole experience.").tracking(tracking::TIGHT)),
        )
        .child(
            div()
                .mt_3()
                .type_px(14., 22.75)
                .text_color(theme.muted_foreground)
                .child(text(DESCRIPTION)),
        )
        .child(
            div()
                .mt_7()
                .flex()
                .flex_col()
                .gap_3()
                .border_y_1()
                .border_color(theme.border)
                .py_5()
                .children(features.map(|feature| {
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .type_sm()
                        .text_color(theme.foreground)
                        .child(lucide::CHECK.size_4().text_color(theme.muted_foreground))
                        .child(text(feature))
                })),
        )
        .child(div().mt_7().child(pill("explore", window, cx, |this| {
            this.h_11()
                .w_full()
                .gap_2()
                .role(Role::Link)
                .aria_label("Explore beUI Pro")
                .child(text("Explore beUI Pro").nowrap())
                .child(lucide::ARROW_UP_RIGHT.size_4())
                .on_click(|_, _, cx| cx.open_url(LINK))
        })))
}
