use beui::{
    Transform,
    expandable_action_bar::{
        ExpandableActionBar, ExpandableActionBarItem, ExpandableActionBarSize,
    },
    prelude::*,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{AvailableSpace::MaxContent, Entity, Role};

/// The transform of a hovered icon, at a time from 0 to 1.
type Wiggle = fn(f32) -> Transform;

fn step(frames: &[[f32; 2]], times: &[f32], t: f32) -> Transform {
    let [x, y] = motion::keyframes(frames, times, Ease::OUT, t);
    Transform::new().translate(x, y)
}

fn send(t: f32) -> Transform {
    step(&[[0., 0.], [2., -2.], [0., 0.]], &[0., 0.45, 1.], t)
}

fn copy(t: f32) -> Transform {
    let frames = [[0., 0.], [1.5, -1.5], [-1., 1.], [0., 0.]];
    step(&frames, &[0., 0.4, 0.7, 1.], t)
}

fn download(t: f32) -> Transform {
    step(&[[0., 0.], [0., 2.5], [0., 0.]], &[0., 0.42, 1.], t)
}

fn archive(t: f32) -> Transform {
    let scale = motion::keyframes(&[1., 0.9, 1.], &[0., 0.45, 1.], Ease::OUT, t);
    Transform::new().scale(scale)
}

fn bell(t: f32) -> Transform {
    let frames = [0., 14., -12., 8., -5., 0.];
    let times = [0., 0.18, 0.36, 0.54, 0.72, 1.];
    Transform::new().rotate(motion::keyframes(&frames, &times, Ease::OUT, t))
}

fn settings(t: f32) -> Transform {
    Transform::new().rotate(motion::keyframes(&[0., 90.], &[], Ease::OUT, t))
}

fn action(
    id: &'static str,
    label: &'static str,
    icon: Icon,
    seconds: f32,
    wiggle: Wiggle,
) -> ExpandableActionBarItem {
    ExpandableActionBarItem::new(id, label).animated_icon(move |hovered, window, cx| {
        let moving = hovered && !motion::reduced_motion(cx);
        let run_for = if moving { seconds } else { 0. };
        let since = motion::elapsed("hover", moving, Some(run_for), window, cx);
        let transform = if moving {
            wiggle((since / seconds).min(1.))
        } else {
            Transform::new()
        };
        let top = if id == "alerts" { 0. } else { 0.5 };
        effect(icon.size_4()).transform(transform).origin(0.5, top)
    })
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let expanded = window.use_keyed_state("expanded", cx, |_, _| false);
    let active = window.use_keyed_state("active", cx, |_, _| SharedString::from("send"));
    let (on_expanded, on_action) = (expanded.clone(), active.clone());
    let bar = ExpandableActionBar::new("bar")
        .items([
            action("send", "Send", lucide::SEND, 0.52, send).shortcut("S"),
            action("copy", "Copy", lucide::COPY, 0.52, copy).shortcut("C"),
            action("download", "Export", lucide::DOWNLOAD, 0.54, download).shortcut("E"),
            action("archive", "Archive", lucide::ARCHIVE, 0.52, archive),
            action("alerts", "Alerts", lucide::BELL, 0.68, bell).badge("3"),
            action("settings", "Settings", lucide::SETTINGS, 0.72, settings),
        ])
        .expanded(*expanded.read(cx))
        .on_expanded_change(move |value, _, cx| {
            on_expanded.update(cx, |expanded, cx| {
                *expanded = value;
                cx.notify();
            })
        })
        .active(Some(active.read(cx).clone()))
        .on_action(move |id, _, cx| {
            on_action.update(cx, |active, cx| {
                *active = id.clone();
                cx.notify();
            })
        });
    let item =
        |id, label, icon: Icon| ExpandableActionBarItem::new(id, label).icon(icon.size_3p5());
    let small = ExpandableActionBar::new("small")
        .size(ExpandableActionBarSize::Sm)
        .default_expanded(true)
        .expand_on_hover(false)
        .item(item("cut", "Cut", lucide::SCISSORS).shortcut("X"))
        .item(item("copy", "Copy", lucide::COPY).disabled(true))
        .item(item("paste", "Paste", lucide::CLIPBOARD).badge("12"))
        .item(item("delete", "Delete forever", lucide::TRASH));
    let preview = div()
        .flex()
        .flex_col()
        .min_h_72()
        .w_full()
        .items_center()
        .justify_center()
        .gap_6()
        .child(
            div()
                .flex()
                .min_h_24()
                .w_full()
                .items_center()
                .justify_center()
                .child(bar),
        )
        .child(window.with_id("toggle", |window| toggle(expanded, window, cx)));
    div()
        .flex()
        .flex_col()
        .w_full()
        .items_center()
        .gap_6()
        .child(preview)
        .child(div().flex().w(px(280.)).child(small))
        .into_any_element()
}

fn row(label: AnyElement, icon: AnyElement) -> gpui::Div {
    div()
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .gap_1p5()
        .child(icon)
        .child(label)
}

fn label(content: SharedString) -> gpui::Div {
    div().type_xs().medium().child(text(content).nowrap())
}

/// The preview's own button under the bar.
fn toggle(expanded: Entity<bool>, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let open = *expanded.read(cx);
    let spring = Transition::spring_for(0.3, 0.);
    let words = |open| SharedString::from(if open { "Collapse" } else { "Expand" });
    let mut width = |content| {
        let icon = div().size_3p5().into_any_element();
        let mut row = row(label(content).into_any_element(), icon).into_any_element();
        f32::from(
            row.layout_as_root(size(MaxContent, MaxContent), window, cx)
                .width,
        )
    };
    let (natural, other) = (width(words(open)), width(words(!open)));

    let corners = animated("corners", if open { 1. } else { 0. }, spring, window, cx);
    let arrows = drawing(move |bounds, window, _| {
        let at = Placement::fit(bounds, 24., 24.);
        let color = window.text_style().color;
        let mix = |a: f32, b: f32| a + (b - a) * corners;
        let corner = |from: [f32; 6], to: [f32; 6]| {
            let p: [f32; 6] = std::array::from_fn(|i| mix(from[i], to[i]));
            SvgPath::builder()
                .move_to(p[0], p[1])
                .line_to(p[2], p[3])
                .line_to(p[4], p[5])
                .build()
        };
        for path in [
            corner([9., 21., 3., 21., 3., 15.], [10., 20., 10., 14., 4., 14.]),
            corner([15., 3., 21., 3., 21., 9.], [14., 4., 14., 10., 20., 10.]),
            SvgPath::parse("M14 10L21 3"),
            SvgPath::parse("M3 21L10 14"),
        ] {
            path.stroke(Stroke::round(2.), at, color, window);
        }
    })
    .flex_none()
    .size_3p5();

    let labels = motion::presence_list("labels", &[words(open)], spring, spring, window, cx);
    let mut present = None;
    let mut leaving = Vec::new();
    for item in labels {
        let id = item.key.clone();
        let start = if item.initial { 0. } else { -25. };
        let y = if item.presence.open { 0. } else { 25. };
        let y = animated_from(ElementId::Name(id), start, y, spring, window, cx);
        let word = effect(label(item.key))
            .opacity(item.presence.progress)
            .transform(Transform::new().translate(0., y))
            .blur(4. * (1. - item.presence.progress));
        if item.presence.open {
            present = Some(word.into_any_element());
        } else {
            // `popLayout` measures it from the button but places it in the row.
            let left = ((108. - other) / 2. + 20.).round();
            leaving.push(div().absolute().left(px(left)).top(px(9.)).child(word));
        }
    }
    // `motion` stretches the row from its old width, with everything in it.
    let glide = Transition::tween(0.45, Ease(0.4, 0., 0.1, 1.));
    let shown = animated("row", natural, glide, window, cx);
    let content = effect(
        row(
            present.unwrap_or_else(|| gpui::Empty.into_any_element()),
            arrows.into_any_element(),
        )
        .children(leaving),
    )
    .transform(Transform::new().scale_xy(shown / natural, 1.));

    let pointer = pointer("pointer", window, cx);
    let scale = match *pointer {
        beui::interaction::Pointer { pressed: true, .. } => 0.96,
        beui::interaction::Pointer { hovered: true, .. } => 1.02,
        _ => 1.,
    };
    let scale = animated(
        "scale",
        scale,
        Transition::spring(550., 30., 1.),
        window,
        cx,
    );
    let border = if pointer.hovered {
        theme.border_strong
    } else {
        theme.border
    };
    let border = animated("border", border, Transition::CSS, window, cx);
    let button = div()
        .id("button")
        .relative()
        .flex()
        .h_9()
        .w(px(110.))
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded_full()
        .border_1()
        .border_color(border)
        .bg(theme.card)
        .text_color(theme.foreground)
        .role(Role::Button)
        .aria_label(words(open))
        .focusable()
        .tab_index(0)
        .cursor_pointer()
        .on_click(move |_, _, cx| {
            expanded.update(cx, |expanded, cx| {
                *expanded = !*expanded;
                cx.notify();
            })
        })
        .child(content);
    effect(pointer.track(button))
        .rounded(px(18.))
        .clip()
        .transform(Transform::new().scale(scale))
        .into_any_element()
}
