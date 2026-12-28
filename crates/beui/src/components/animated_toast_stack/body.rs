//! What a toast looks like.

use super::{
    Options,
    toast::{Render, Toast, ToastButton, ToastContent, ToastPress, ToastStatus},
};
use crate::{
    Theme, Transform,
    in_sight::in_sight,
    interaction::focus_visible,
    overlay::Side,
    prelude::*,
    tooltip::Tooltip,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::Role;
use std::{cell::Cell, rc::Rc};

/// Closes a toast by hand. `None` while it leaves.
pub(super) type Close = Option<Rc<dyn Fn(&Toast, &mut Window, &mut App)>>;

/// The fill and the border of a toast, and of the back layers behind it. The tints are mixed into
/// the page's color, so that they hide what is behind.
pub(super) fn surface(toast: &Toast, rich: bool, theme: &Theme) -> (Hsla, Hsla) {
    let tint = |color, border, fill| (mix(theme.background, color, fill), alpha(color, border));
    match toast.get_status() {
        ToastStatus::Success if rich => tint(theme.success, 0.3, 0.12),
        ToastStatus::Info if rich => tint(theme.primary, 0.3, 0.1),
        ToastStatus::Warning if rich => tint(theme.warning, 0.35, 0.14),
        ToastStatus::Error if rich => tint(theme.destructive, 0.3, 0.1),
        _ => (theme.background, theme.border_strong),
    }
}

/// One line is a pill. A description makes it a small card.
pub(super) fn radius(toast: &Toast) -> Pixels {
    if toast.description_content().is_some() {
        px(16.)
    } else {
        px(18.)
    }
}

pub(super) fn content(content: &ToastContent, window: &mut Window, cx: &mut App) -> AnyElement {
    match content {
        ToastContent::Text(string) => text(string.clone()).into_any_element(),
        ToastContent::Element(render) => render(window, cx),
    }
}

pub(super) fn body(
    toast: &Toast,
    options: &Options,
    dismissible: bool,
    close: Close,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    if let Some(custom) = &toast.custom {
        return content(custom, window, cx);
    }
    if let Some(render) = &options.render_toast {
        return render(toast, window, cx);
    }
    let theme = *cx.theme();
    let status = toast.get_status();
    let description = toast.description_content().cloned();
    let card = description.is_some();

    let icon = options.icons.iter().find(|(of, _)| *of == status);
    let icon = icon.map(|(_, icon)| icon).or(toast.icon.as_ref()).cloned();
    let icon = (icon.is_some() || status != ToastStatus::Neutral).then(|| {
        let draw = move |window: &mut Window, cx: &mut App| match &icon {
            Some(icon) => content(icon, window, cx),
            None => status_icon(status, window, cx),
        };
        let faces = swap("icon", format!("{status:?}"), draw, window, cx);
        div()
            .relative()
            .flex()
            .flex_none()
            .size_4()
            .items_center()
            .justify_center()
            .when(card, |this| this.mt(px(1.)))
            .children(faces)
    });
    let line = |id: &'static str, of: ToastContent, lines, window: &mut Window, cx: &mut App| {
        let key = format!("{status:?}-{}", of.as_text());
        let draw = move |window: &mut Window, cx: &mut App| match &of {
            ToastContent::Text(string) if lines == 1 => {
                text(string.clone()).truncate().into_any_element()
            }
            ToastContent::Text(string) => text(string.clone()).line_clamp(lines).into_any_element(),
            ToastContent::Element(render) => render(window, cx),
        };
        let faces = swap(id, key, draw, window, cx);
        div().relative().min_w_0().type_px(13., 18.).children(faces)
    };
    let title = toast.title.clone().unwrap_or_else(|| "".into());
    let title = line("title", title, 1, window, cx).medium();
    let description = description.map(|description| {
        line("description", description, 2, window, cx).text_color(theme.muted_foreground)
    });

    let cancel = toast.cancel.iter().flatten().next();
    let action = toast.action.iter().flatten().next();
    let can_close = toast.close_button.unwrap_or(options.close_button) && dismissible;
    let trailing = cancel.is_some() || action.is_some() || can_close;
    let actions = trailing.then(|| {
        let mut row = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(2.))
            .map(|this| {
                if card {
                    this.self_center()
                } else {
                    this.ml(px(2.))
                }
            });
        for (button, is_action) in [(cancel, false), (action, true)] {
            row = row.children(
                button.map(|button| text_button(button, is_action, toast, &close, window, cx)),
            );
        }
        row.when(can_close, |this| {
            this.child(close_button(toast, options, &close, window, cx))
        })
    });

    let rich = toast.rich_colors.unwrap_or(options.rich_colors);
    let (background, border) = surface(toast, rich, &theme);
    let mut surface = div()
        .flex()
        .gap_2()
        .rounded(radius(toast))
        .border_1()
        .border_color(border)
        .bg(background)
        .text_color(theme.foreground)
        .children(icon);
    let (start, end) = (icon_side(toast, options), trailing);
    surface = if card {
        surface
            .items_start()
            .py(px(10.))
            .pl(if start { px(12.) } else { px(14.) })
            .pr(if end { px(8.) } else { px(14.) })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.))
                    .child(title)
                    .children(description),
            )
    } else {
        surface
            .h_9()
            .items_center()
            .pl(if start { px(10.) } else { px(14.) })
            .pr(if end { px(4.) } else { px(14.) })
            .child(title)
    };
    surface = surface.children(actions);
    surface.style().refine(&toast.style);
    surface.into_any_element()
}

fn icon_side(toast: &Toast, options: &Options) -> bool {
    let status = toast.get_status();
    status != ToastStatus::Neutral
        || toast.icon.is_some()
        || options.icons.iter().any(|(of, _)| *of == status)
}

fn text_button(
    button: &ToastButton,
    is_action: bool,
    toast: &Toast,
    close: &Close,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (label, on_press) = match button {
        ToastButton::Press(label, on_press) => (label, on_press.clone()),
        ToastButton::Element(element) => return content(element, window, cx),
    };
    let theme = *cx.theme();
    let id = if is_action { "action" } else { "cancel" };
    let colors = |hovered| match (is_action, hovered) {
        (true, false) => (alpha(theme.primary, 0.1), theme.primary),
        (true, true) => (alpha(theme.primary, 0.15), theme.primary),
        (false, false) => (gpui::transparent_black(), theme.muted_foreground),
        (false, true) => (alpha(theme.foreground, 0.06), theme.foreground),
    };
    let outline = if is_action {
        theme.primary
    } else {
        alpha(theme.foreground, 0.3)
    };
    let name = label.as_text();
    let label = content(label, window, cx);
    let (toast, close, dismissible) = (toast.clone(), close.clone(), toast.is_dismissible());
    window.with_id(id, |window| {
        control(id, colors, outline, window, cx)
            .h_7()
            .px_3()
            // Chrome rounds the text's quarter pixel up.
            .pt(px(1.))
            .type_ratio(13.)
            .medium()
            .whitespace_nowrap()
            .aria_label(name)
            .when_some(close, |this, close| {
                this.on_click(move |_, window, cx| {
                    let press = ToastPress {
                        toast: toast.clone(),
                        keep_open: Cell::new(false),
                    };
                    on_press(&press, window, cx);
                    if dismissible && !(is_action && press.keep_open.get()) {
                        close(&toast, window, cx);
                    }
                })
            })
            .child(label)
            .into_any_element()
    })
}

fn close_button(
    toast: &Toast,
    options: &Options,
    close: &Close,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let colors = |hovered| {
        if hovered {
            (alpha(theme.foreground, 0.06), theme.foreground)
        } else {
            (gpui::transparent_black(), theme.muted_foreground)
        }
    };
    let (toast, close) = (toast.clone(), close.clone());
    let button = window.with_id("close", |window| {
        control("close", colors, alpha(theme.foreground, 0.3), window, cx)
            .size_7()
            .aria_label(options.dismiss_label.clone())
            .when_some(close, |this, close| {
                this.on_click(move |_, window, cx| close(&toast, window, cx))
            })
            .child(lucide::X.size_3p5())
    });
    Tooltip::new("close-tip")
        .label(options.dismiss_label.clone())
        .side(Side::Top)
        .child(button)
}

/// A round button, given its fill and text color by whether it is hovered.
fn control(
    id: &'static str,
    colors: impl Fn(bool) -> (Hsla, Hsla),
    outline: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Stateful<gpui::Div> {
    let pointer = pointer("pointer", window, cx);
    let focus = window
        .use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone();
    let ringed = focus_visible("ring", &focus, window, cx);
    let (background, color) = colors(pointer.hovered);
    let background = animated("background", background, Transition::CSS, window, cx);
    let color = animated("color", color, Transition::CSS, window, cx);
    // `transition-colors` covers the outline, whose color starts as the text's.
    let (outline, transition) = if ringed {
        (outline, Transition::CSS)
    } else {
        (color, Transition::NONE)
    };
    let outline = animated("outline", outline, transition, window, cx);
    pointer
        .track(div().id(id))
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(background)
        .text_color(color)
        .cursor_pointer()
        .role(Role::Button)
        .track_focus(&focus)
        .when(ringed, |this| {
            this.child(
                div()
                    .absolute()
                    .inset(px(-3.))
                    .rounded_full()
                    .border_2()
                    .border_color(outline),
            )
        })
}

const SWAP: Transition = Transition::tween(0.2, Ease::OUT);

/// Something a [`swap`] shows or has shown.
struct Face {
    key: SharedString,
    draw: Render,
    leaving: bool,
}

/// Shows what `draw` makes. When `key` changes the old one drifts up and blurs out over the new,
/// which rises into place: beUI's swap of a status or a text. The parent must be positioned.
fn swap(
    id: &'static str,
    key: String,
    draw: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    let key = SharedString::from(key);
    let reduce = motion::reduced_motion(cx);
    window.with_id(id, |window| {
        let state = window.use_keyed_state("faces", cx, |_, _| Vec::<Face>::new());
        let (faces, first) = state.update(cx, |faces, _| {
            let first = faces.is_empty();
            for face in faces.iter_mut() {
                face.leaving = face.key != key;
            }
            let draw: Render = Rc::new(draw);
            match faces.iter_mut().find(|face| !face.leaving) {
                Some(face) => face.draw = draw,
                None => faces.push(Face {
                    key,
                    draw,
                    leaving: false,
                }),
            }
            let faces: Vec<_> = faces
                .iter()
                .map(|face| (face.key.clone(), face.draw.clone(), face.leaving))
                .collect();
            (faces, first)
        });
        let mut shown = Vec::new();
        for (key, draw, leaving) in faces {
            // Opacity, offset and blur.
            let there = [1., 0., 0.];
            let (before, after) = if reduce {
                ([0., 0., 0.], [0., 0., 0.])
            } else {
                ([0., 4., 2.], [0., -4., 2.])
            };
            let initial = if first { there } else { before };
            let target = if leaving { after } else { there };
            let element = window.with_id(key.clone(), |window| {
                let at = animated_from("motion", initial, target, SWAP, window, cx);
                if leaving && at == target {
                    return None;
                }
                let bounds = bounds_tracker("bounds", window, cx);
                // A little more than it had, or rounding could cut its text.
                let width = bounds.get(cx).map(|bounds| bounds.size.width + px(0.5));
                let face = effect(
                    div()
                        .relative()
                        .min_w_0()
                        .child(bounds.probe())
                        .child(draw(window, cx)),
                )
                .opacity(at[0])
                .transform(Transform::new().translate(0., at[1]))
                .blur(at[2]);
                Some(if leaving {
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .when_some(width, |this, width| this.w(width))
                        .child(face)
                        .into_any_element()
                } else {
                    face.into_any_element()
                })
            });
            match element {
                Some(element) => shown.push(element),
                None => state.update(cx, |faces, _| faces.retain(|face| face.key != key)),
            }
        }
        shown
    })
}

/// The 16px glyph of a status, whose mark is cut out in the color of the page.
fn status_icon(status: ToastStatus, window: &mut Window, cx: &mut App) -> AnyElement {
    const DISC: &str = "M8 1A7 7 0 0 1 8 15A7 7 0 0 1 8 1Z";
    const TRIANGLE: &str =
        "M7.13 1.9A1 1 0 0 1 8.87 1.9L14.97 12.5A1 1 0 0 1 14.1 14H1.9A1 1 0 0 1 1.03 12.5Z";
    let theme = *cx.theme();
    let (color, shape, mark, dot) = match status {
        ToastStatus::Neutral => return div().into_any_element(),
        ToastStatus::Loading => return spinner(theme.foreground, window, cx),
        ToastStatus::Success => (theme.success, DISC, "M5 8.2L7 10.2L11 6", None),
        ToastStatus::Error => (theme.destructive, DISC, "M8 4.6V8.6", Some(11.2)),
        ToastStatus::Warning => (theme.warning, TRIANGLE, "M8 5.6V9", Some(11.3)),
        ToastStatus::Info => (theme.primary, DISC, "M8 7.4V11.2", Some(4.9)),
    };
    drawing(move |bounds, window, _| {
        let at = Placement::fit(bounds, 16., 16.);
        SvgPath::parse(shape).fill(at, color, window);
        SvgPath::parse(mark).stroke(Stroke::round(1.6), at, theme.background, window);
        if let Some(y) = dot {
            let r = 0.9;
            let dot = SvgPath::builder()
                .move_to(8., y - r)
                .arc_to(r, r, false, true, [8., y + r])
                .arc_to(r, r, false, true, [8., y - r])
                .close()
                .build();
            dot.fill(at, theme.background, window);
        }
    })
    .size_4()
    .into_any_element()
}

fn spinner(color: Hsla, window: &mut Window, cx: &mut App) -> AnyElement {
    let still = motion::reduced_motion(cx);
    let turns = if still {
        0.
    } else {
        motion::elapsed_exact("spin", (), Some(0.), window, cx)
    };
    let spinner = drawing(move |bounds, window, _| {
        let at = Placement::fit(bounds, 16., 16.).rotated(turns.fract() as f32 * 360.);
        let circle = SvgPath::parse("M8 1.8A6.2 6.2 0 0 1 8 14.2A6.2 6.2 0 0 1 8 1.8Z");
        circle.stroke(Stroke::new(1.8), at, alpha(color, 0.15), window);
        let quarter = SvgPath::parse("M8 1.8A6.2 6.2 0 0 1 14.2 8");
        quarter.stroke(Stroke::round(1.8), at, color, window);
    });
    in_sight(!still, spinner.size_4()).into_any_element()
}
