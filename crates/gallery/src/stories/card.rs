use beui::{
    button::{Button, ButtonSize, ButtonVariant},
    card::{
        Card, CardContent, CardFooter, CardHeader, CardSize, CardTitle, CardVariant, card_target,
    },
    checkbox::Checkbox,
    prelude::*,
    switch::Switch,
};

const PHOTO: &str =
    "https://images.unsplash.com/photo-1497366754035-f200968a6e72?auto=format&fit=crop&w=720&q=80";

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    div()
        .grid()
        .grid_cols(2)
        .items_start()
        .w_full()
        .max_w(px(768.))
        .gap_4()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(document(
                    "contract",
                    "Signed contract",
                    "The final PDF with every signature and the audit trail.",
                    window,
                    cx,
                ))
                .child(document(
                    "invoice",
                    "Invoice",
                    "Itemised billing for the period, ready for accounting.",
                    window,
                    cx,
                ))
                .child(
                    Card::new("notifications")
                        .variant(CardVariant::Muted)
                        .size(CardSize::Compact)
                        .child(
                            CardHeader::new()
                                .child(CardTitle::new("Notifications").heading(3))
                                .description("Choose what reaches your inbox."),
                        )
                        .child(
                            CardContent::new()
                                .flex()
                                .flex_col()
                                .gap_3()
                                .child(setting("Mentions and replies", true))
                                .child(setting("Weekly digest", false)),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    Card::new("order")
                        .child(
                            CardHeader::new()
                                .child(CardTitle::new("Review order").heading(3))
                                .description("Check the details before you confirm.")
                                .action(
                                    Button::new("edit")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .label("Edit"),
                                ),
                        )
                        .child(
                            CardContent::new()
                                .child(row("Plan", "Team, yearly", cx).pt_0())
                                .child(row("Seats", "12", cx).border_t_1())
                                .child(
                                    row("Billing email", "billing@acme.co", cx)
                                        .border_t_1()
                                        .pb_0(),
                                ),
                        )
                        .child(
                            CardFooter::new()
                                .justify_end()
                                .child(
                                    Button::new("back")
                                        .variant(ButtonVariant::Secondary)
                                        .size(ButtonSize::Sm)
                                        .label("Back"),
                                )
                                .child(
                                    Button::new("confirm")
                                        .size(ButtonSize::Sm)
                                        .label("Confirm order"),
                                ),
                        ),
                )
                .child(
                    Card::new("studio")
                        .overflow_hidden()
                        .pt_0()
                        .child(
                            // An `img` always has its picture's own aspect ratio.
                            div().relative().w_full().aspect_ratio(16. / 9.).child(
                                gpui::img(PHOTO)
                                    .id("photo")
                                    .role(gpui::Role::Image)
                                    .aria_label(
                                        "Bright open-plan studio with long desks and plants",
                                    )
                                    .cover()
                                    .size_full()
                                    .object_fit(gpui::ObjectFit::Cover),
                            ),
                        )
                        .child(
                            CardHeader::new()
                                .child(CardTitle::new("Studio, Lisbon").heading(3))
                                .description("Desks for 12 people, booked for the March offsite."),
                        )
                        .child(
                            CardFooter::new()
                                .justify_between()
                                .child(
                                    div().type_sm().text_color(theme.muted_foreground).child(
                                        rich_text([
                                            span("€1,840")
                                                .weight(gpui::FontWeight::MEDIUM)
                                                .color(theme.foreground),
                                            span(" · 3 days"),
                                        ]),
                                    ),
                                )
                                .child(
                                    Button::new("booking")
                                        .variant(ButtonVariant::Secondary)
                                        .size(ButtonSize::Sm)
                                        .label("View booking"),
                                ),
                        ),
                ),
        )
        .into_any_element()
}

fn document(
    id: &'static str,
    title: &'static str,
    description: &'static str,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let checked = window.use_keyed_state(id, cx, |_, _| id == "contract");
    let now = *checked.read(cx);
    Card::new(id)
        .size(CardSize::Compact)
        .interactive(true)
        .selected(now)
        .child(
            CardHeader::new()
                .title(title)
                .description(description)
                .action(card_target(
                    Checkbox::new("checkbox")
                        .checked(now)
                        .on_change(move |next, _, cx| checked.write(cx, next))
                        .aria_label(title)
                        .aria_description(description),
                )),
        )
}

fn setting(label: &'static str, on: bool) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_4()
        .child(text(label))
        .child(Switch::new(label).default_checked(on).aria_label(label))
}

fn row(label: &'static str, value: &'static str, cx: &App) -> gpui::Div {
    let theme = cx.theme();
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_4()
        .py_2p5()
        .border_color(theme.border)
        .child(div().text_color(theme.muted_foreground).child(text(label)))
        .child(
            div()
                .medium()
                .text_color(theme.foreground)
                .child(text(value)),
        )
}
