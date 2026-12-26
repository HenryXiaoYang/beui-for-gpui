use beui::{motion::SPRING_LAYOUT_FROM_REST, pin_button::PinButton, prelude::*};

const NOTES: [(&str, &str); 3] = [
    ("roadmap", "Q3 roadmap"),
    ("launch", "Launch checklist"),
    ("ideas", "Ideas backlog"),
];
/// Pins a row, unpins it, then moves on to the next one.
const SCRIPT: [&str; 4] = ["ideas", "ideas", "launch", "launch"];
/// A row and the gap after it.
const ROW: f32 = 46. + 6.;

#[derive(Default)]
struct Notes {
    /// Newest last.
    pinned: Vec<&'static str>,
    step: usize,
}

impl Notes {
    fn set(&mut self, id: &'static str, pinned: bool) {
        self.pinned.retain(|other| *other != id);
        if pinned {
            self.pinned.push(id);
        }
    }
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let notes = window.use_keyed_state("notes", cx, |_, _| Notes::default());
    let (tick, stage) = crate::autoplay::autoplay(1.6, window, cx);
    let pinned = notes.update(cx, |notes, _| {
        if tick {
            let id = SCRIPT[notes.step % SCRIPT.len()];
            notes.step += 1;
            notes.set(id, !notes.pinned.contains(&id));
        }
        notes.pinned.clone()
    });
    let is_pinned = |id| pinned.contains(&id);
    // Pinned rows first, newest pin on top. The rest keep their order.
    let first = pinned.iter().rev().filter_map(|id| {
        let note = NOTES.iter().find(|(other, _)| other == id);
        note.copied()
    });
    let rest = NOTES.into_iter().filter(|(id, _)| !is_pinned(id));
    let rows: Vec<_> = first.chain(rest).collect();
    let rows = rows.into_iter().enumerate().map(|(index, (id, title))| {
        let home = index as f32 * ROW;
        let glide = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            SPRING_LAYOUT_FROM_REST
        };
        let y = animated(id, home, glide, window, cx);
        let notes = notes.clone();
        div()
            .relative()
            .top(px(y - home))
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .rounded(px(12.))
            .border_1()
            .border_color(cx.theme().border)
            .py_1p5()
            .pr_1p5()
            .pl_3()
            .type_sm()
            .child(text(title).truncate())
            .child(
                PinButton::new(id)
                    .sound(true)
                    .icon_only(true)
                    .name(title)
                    .pinned(is_pinned(id))
                    .on_pinned_change(move |pinned, _, cx| {
                        notes.update(cx, |notes, cx| {
                            notes.set(id, pinned);
                            cx.notify();
                        })
                    }),
            )
    });
    let rows: Vec<_> = rows.collect();
    let list = stage.w_64().flex().flex_col().gap_1p5().children(rows);
    let more = div()
        .absolute()
        .left_2()
        .top(px(262.))
        .flex()
        .gap_2()
        .child(PinButton::new("label"))
        .child(
            PinButton::new("disabled")
                .default_pinned(true)
                .disabled(true),
        )
        .child(PinButton::new("icon").default_pinned(true).icon_only(true));
    div()
        .size_full()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .child(list)
        .child(more)
        .into_any_element()
}
