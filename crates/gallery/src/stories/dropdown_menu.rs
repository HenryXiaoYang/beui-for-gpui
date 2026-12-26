use beui::{dropdown_menu::*, interaction::focus_visible, prelude::*};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let status_bar = window.use_keyed_state("status-bar", cx, |_, _| true);
    let compact = window.use_keyed_state("compact", cx, |_, _| false);
    let panel = window.use_keyed_state("side", cx, |_, _| SharedString::from("bottom"));
    let toggle = |id: &'static str, label: &'static str, state: &gpui::Entity<bool>, cx: &App| {
        let checked = *state.read(cx);
        let state = state.clone();
        MenuCheckboxItem::new(id, checked)
            .label(label)
            .on_change(move |checked, _, cx| state.write(cx, checked))
    };

    let menu = DropdownMenu::new("menu")
        .sound(true)
        .trigger(options)
        .w_56()
        .entry(MenuLabel::new("My account"))
        .entry(
            MenuItem::new("profile")
                .icon(lucide::USER)
                .label("Profile")
                .shortcut("⇧⌘P"),
        )
        .entry(
            MenuItem::new("billing")
                .icon(lucide::CREDIT_CARD)
                .label("Billing")
                .shortcut("⌘B"),
        )
        .entry(
            MenuItem::new("settings")
                .icon(lucide::SETTINGS)
                .label("Settings")
                .shortcut("⌘,"),
        )
        .entry(
            MenuSub::new("share")
                .icon(lucide::SHARE_2)
                .label("Share")
                .panel_style(|panel| panel.w(px(176.)))
                .entry(MenuItem::new("email").icon(lucide::MAIL).label("Email"))
                .entry(
                    MenuItem::new("message")
                        .icon(lucide::MESSAGE_SQUARE)
                        .label("Message"),
                )
                .entry(
                    MenuItem::new("link")
                        .icon(lucide::LINK_2)
                        .label("Copy link"),
                ),
        )
        .entry(MenuSeparator::new())
        .entry(MenuLabel::new("View"))
        .entry(toggle("status-bar", "Status bar", &status_bar, cx))
        .entry(toggle("compact", "Compact rows", &compact, cx))
        .entry(MenuSeparator::new())
        .entry(MenuLabel::new("Panel"))
        .entry(
            MenuRadioGroup::new(panel.read(cx).clone())
                .item(MenuRadioItem::new("bottom").label("Bottom"))
                .item(MenuRadioItem::new("right").label("Right"))
                .item(MenuRadioItem::new("hidden").label("Hidden").disabled(true))
                .on_change(move |value, _, cx| panel.write(cx, value.clone())),
        )
        .entry(MenuSeparator::new())
        .entry(
            MenuItem::new("log-out")
                .tone(MenuTone::Destructive)
                .icon(lucide::LOG_OUT)
                .label("Log out")
                .shortcut("⇧⌘Q"),
        );
    div()
        .flex()
        .min_h(px(360.))
        .w_full()
        .items_start()
        .justify_center()
        .pt_16()
        .child(menu)
        .into_any_element()
}

/// No press or hover scale: the menu measures the trigger as it opens.
fn options(trigger: &MenuTrigger, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let pointer = pointer("pointer", window, cx);
    let background = if pointer.hovered {
        alpha(theme.muted, 0.6)
    } else {
        theme.card
    };
    let background = animated("background", background, Transition::CSS, window, cx);
    let turn = if trigger.open { 180. } else { 0. };
    let turn_time = Transition::css(0.2, Ease::TAILWIND);
    let turn = animated("turn", turn, turn_time, window, cx);
    let ringed = focus_visible("ring", &trigger.focus_handle, window, cx);
    let button = div()
        .id("options")
        .aria_label("Options")
        .relative()
        .flex()
        .h_10()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .border_1()
        .border_color(theme.border)
        .bg(background)
        .pl_5()
        .pr_4()
        .type_sm()
        .medium()
        .text_color(theme.foreground)
        .cursor_pointer()
        .when(ringed, |this| {
            this.child(box_shadow(px(20.), [ring(2., theme.ring)]).border(1.))
        })
        .child(text("Options"))
        .child(
            lucide::CHEVRON_DOWN
                .size_4()
                .text_color(theme.muted_foreground)
                .rotate(turn),
        );
    pointer.track(trigger.attach(button))
}
