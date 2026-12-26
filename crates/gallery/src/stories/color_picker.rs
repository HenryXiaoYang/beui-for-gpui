use beui::{
    color_picker::{
        ColorPicker, ColorPickerAlpha, ColorPickerArea, ColorPickerChannels, ColorPickerContent,
        ColorPickerFormat, ColorPickerHexInput, ColorPickerHue, ColorPickerPreset,
        ColorPickerPresets, ColorPickerSwatch, ColorPickerTrigger,
    },
    interaction::focus_visible,
    prelude::*,
};
use gpui::{CursorStyle, Entity, Role};

const FORMATS: [&str; 3] = ["HEX", "RGB", "HSL"];

const PRESETS: [(&str, &str); 8] = [
    ("#3478f6", "Blue"),
    ("#3fb1d8", "Cyan"),
    ("#e66aa4", "Pink"),
    ("#e55656", "Red"),
    ("#ed9141", "Orange"),
    ("#e5b63c", "Amber"),
    ("#65a65a", "Green"),
    ("#169d83", "Teal"),
];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let color = window.use_keyed_state("color", cx, |_, _| SharedString::from("#3478f6"));
    let format = window.use_keyed_state("format", cx, |_, _| 0usize);
    let current = *format.read(cx);
    let picker = ColorPicker::new("brand")
        .aria_label("Brand color")
        .value(color.read(cx).clone())
        .on_change(move |hex, _, cx| color.write(cx, hex.clone()))
        .trigger(ColorPickerTrigger::new)
        .child(move |picker| {
            let sliders = div()
                .flex()
                .flex_col()
                .gap_3()
                .child(ColorPickerHue::new(picker))
                .child(ColorPickerAlpha::new(picker));
            let fields = div()
                .flex()
                .items_start()
                .gap_1p5()
                .child(FormatButton(format));
            let fields = match current {
                0 => fields
                    .child(ColorPickerHexInput::new(picker))
                    .child(ColorPickerSwatch::new(picker)),
                1 => fields.child(ColorPickerChannels::new(picker)),
                _ => fields.child(ColorPickerChannels::new(picker).format(ColorPickerFormat::Hsl)),
            };
            let presets =
                PRESETS.map(|(hex, name)| ColorPickerPreset::new(picker, hex).aria_label(name));
            ColorPickerContent::new(picker)
                .aria_label("Brand color")
                .area(ColorPickerArea::new(picker))
                .child(sliders)
                .child(fields)
                .child(
                    ColorPickerPresets::new(picker)
                        .aria_label("Presets")
                        .justify_between()
                        .px_0p5()
                        .pt_1()
                        .children(presets),
                )
        });
    let inline = ColorPicker::new("inline")
        .default_value("#e5b63c")
        .alpha(false)
        .child(ColorPickerArea::new)
        .child(ColorPickerHue::new)
        .child(ColorPickerAlpha::new)
        .child(ColorPickerHexInput::new)
        .child(|picker| {
            ColorPickerPresets::new(picker)
                .child(ColorPickerPreset::new(picker, "#3478f6"))
                .child(ColorPickerPreset::new(picker, "#65a65a"))
        });
    let disabled = ColorPicker::new("disabled")
        .default_value("#169d8380")
        .disabled(true)
        .child(ColorPickerAlpha::new)
        .child(|picker| {
            div()
                .flex()
                .gap_1p5()
                .child(ColorPickerChannels::new(picker))
                .child(ColorPickerSwatch::new(picker))
        })
        .child(|picker| {
            ColorPickerPresets::new(picker).child(ColorPickerPreset::new(picker, "#3478f6"))
        });
    div()
        .flex()
        .items_center()
        .child(
            div()
                .flex()
                .w(px(480.))
                .min_h(px(460.))
                .justify_center()
                .pt_2()
                .child(picker),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .w(px(320.))
                .gap_6()
                .child(inline)
                .child(disabled),
        )
        .into_any_element()
}

/// Goes through the formats.
#[derive(IntoElement)]
struct FormatButton(Entity<usize>);

impl RenderOnce for FormatButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let format = self.0;
        let current = *format.read(cx);
        let next = (current + 1) % FORMATS.len();
        let reduce = motion::reduced_motion(cx);
        let pointer = pointer("format-pointer", window, cx);
        let color = if pointer.hovered {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let color = animated("format-color", color, Transition::CSS, window, cx);
        let focus = window
            .use_keyed_state("format-focus", cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let ringed = focus_visible("format-ring", &focus, window, cx);
        let names = motion::presence_list(
            "format-names",
            &[current],
            motion::SPRING_SWAP,
            motion::SPRING_SWAP,
            window,
            cx,
        );
        let names = names.into_iter().map(|name| {
            let still = name.initial && name.presence.open;
            let shown = if still { 1. } else { name.presence.progress };
            let from = if name.presence.open { 10. } else { -10. };
            let shift = if reduce { 0. } else { from * (1. - shown) };
            effect(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .text_center()
                    .child(div().w_full().child(text(FORMATS[name.key]).nowrap())),
            )
            .opacity(shown)
            .transform(beui::Transform::new().translate(0., shift))
        });
        pointer
            .track(div().id("format"))
            .relative()
            .flex_none()
            .h_9()
            .w_12()
            .rounded_full()
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .type_xs()
            .medium()
            .text_color(color)
            .cursor(CursorStyle::PointingHand)
            .track_focus(&focus.tab_index(0).tab_stop(true))
            .role(Role::Button)
            .aria_label(format!(
                "Format {}, switch to {}",
                FORMATS[current], FORMATS[next]
            ))
            .when(ringed, |this| {
                this.child(box_shadow(px(18.), [ring(2., theme.ring)]).border(1.))
            })
            .child(div().absolute().inset_0().overflow_hidden().children(names))
            .on_click(move |_, _, cx| format.write(cx, next))
    }
}
