use beui::{
    button::{Button, ButtonSize, ButtonVariant},
    prelude::*,
    radio::{RadioGroup, RadioGroupItem},
};

const PLANS: [(&str, &str); 3] = [("starter", "Starter"), ("pro", "Pro"), ("team", "Team")];

#[derive(Default)]
struct Form {
    plan: SharedString,
    missing: bool,
    saved: &'static str,
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let form = window.use_keyed_state("form", cx, |_, _| Form::default());
    let first = window.use_keyed_state("first", cx, |_, cx| cx.focus_handle());
    let first = first.read(cx).clone();
    let Form {
        plan,
        missing,
        saved,
    } = form.read(cx);
    let (plan, missing, saved) = (plan.clone(), *missing, *saved);

    let items = PLANS.map(|(value, label)| RadioGroupItem::new(value).label(label));
    let items = items.into_iter().enumerate().map(|(at, item)| {
        if at == 0 {
            item.track_focus(&first)
        } else {
            item
        }
    });
    let group = RadioGroup::new("plan")
        .aria_label("Plan")
        .value(Some(plan))
        .items(items)
        .when(missing, |this| this.aria_description("Choose a plan."))
        .on_change({
            let form = form.clone();
            move |plan, _, cx| {
                let plan = plan.clone();
                form.write(
                    cx,
                    Form {
                        plan,
                        ..Form::default()
                    },
                )
            }
        });
    let submit = {
        let (form, first) = (form.clone(), first.clone());
        move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
            let missing = form.update(cx, |form, cx| {
                let plan = PLANS.iter().find(|(value, _)| form.plan == *value);
                form.missing = plan.is_none();
                form.saved = plan.map_or("", |(_, label)| label);
                cx.notify();
                form.missing
            });
            if missing {
                window.focus(&first, cx);
            }
        }
    };
    div()
        .flex()
        .flex_col()
        .gap_4()
        .w_full()
        .max_w(px(256.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .type_sm()
                        .medium()
                        .text_color(theme.foreground)
                        .child(text("Plan")),
                )
                .child(group)
                .when(missing, |this| {
                    this.child(
                        div()
                            .type_xs()
                            .text_color(theme.destructive)
                            .child(text("Choose a plan.")),
                    )
                }),
        )
        .child(
            div()
                .flex()
                .gap_2()
                .child(
                    Button::new("continue")
                        .size(ButtonSize::Sm)
                        .label("Continue")
                        .on_click(submit),
                )
                .child(
                    Button::new("reset")
                        .size(ButtonSize::Sm)
                        .variant(ButtonVariant::Ghost)
                        .label("Reset")
                        .on_click(move |_, _, cx| form.write(cx, Form::default())),
                ),
        )
        .child(
            div()
                .min_h_4()
                .type_xs()
                .text_color(theme.muted_foreground)
                .when(!saved.is_empty(), |this| {
                    this.child(text(format!("Continuing with {saved}.")))
                }),
        )
        .into_any_element()
}
