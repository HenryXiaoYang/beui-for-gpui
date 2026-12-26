//! The amount as large digits that slide in and out, over the field it is typed in.

use crate::{
    field::{Field, field},
    motion::presence_list,
    prelude::*,
};
use beui_enhance::Transform;
use gpui::{Div, Entity, FontFeatures, FontWeight};
use std::{collections::HashMap, sync::Arc};

const SLIDE_FOR: f32 = 0.18;
const SLIDE: Transition = Transition::tween(SLIDE_FOR, Ease::OUT);

/// A character as `(character, how many of it came before)`, so that those that stay are the same.
type Key = (char, usize);

#[derive(Clone, Copy, Default)]
struct Slot {
    x: f32,
    width: f32,
    /// How far `x` is from the middle of the row.
    off_middle: f32,
    /// How far from its place it was when the row last changed.
    shift: f32,
}

/// Where the characters were in the last frame.
#[derive(Default)]
struct Row {
    /// What the places depend on, apart from the size of the text.
    key: (SharedString, bool),
    since: f64,
    slots: HashMap<Key, Slot>,
}

impl Row {
    /// How much of the way to their places the characters still have to go.
    fn behind(&self, now: f64) -> f32 {
        let passed = (now - self.since) as f32 / SLIDE_FOR;
        1. - Ease::OUT.at(passed.min(1.))
    }
}

fn keyed(text: &str) -> Vec<Key> {
    let mut seen = HashMap::new();
    let mut count = |c| {
        let seen: &mut usize = seen.entry(c).or_default();
        *seen += 1;
        *seen - 1
    };
    text.chars().map(|c| (c, count(c))).collect()
}

/// The font size for this many digits, in wide windows and in others, and the line height it has.
fn type_size(amount: &str, wide: bool) -> (f32, f32) {
    let (narrow_size, wide_size, ratio) = match amount.chars().filter(char::is_ascii_digit).count()
    {
        10.. => (30., 36., if wide { 40. / 36. } else { 1.2 }),
        8.. => (36., 48., if wide { 1. } else { 40. / 36. }),
        6.. => (44., 56., 1.5),
        _ => (48., 60., 1.),
    };
    (if wide { wide_size } else { narrow_size }, ratio)
}

/// The widths of characters that need `natural` in a row of `room`: down to `least` each, as flex
/// items with a `min-width`.
fn fit(natural: &[f32], least: f32, room: f32) -> Vec<f32> {
    let wanted: Vec<f32> = natural.iter().map(|width| width.max(least)).collect();
    let too_much = wanted.iter().sum::<f32>() - room;
    let give: f32 = wanted.iter().filter(|width| **width > least).sum();
    if too_much <= 0. || give <= 0. {
        return wanted;
    }
    let left = 1. - too_much / give;
    wanted
        .into_iter()
        .map(|width| (width * left).max(least))
        .collect()
}

/// The field with its digits, and a dollar sign when `dollars`.
pub(super) fn amount_input(
    state: &Entity<Field>,
    amount: &SharedString,
    dollars: bool,
    label: &SharedString,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let theme = *cx.theme();
    let reduce = motion::reduced_motion(cx);
    let wide = window.viewport_size().width >= px(640.);
    let (font_size, ratio) = type_size(amount, wide);
    let grow = Transition::css(0.2, Ease::TAILWIND);
    let em = animated("font-size", font_size, grow, window, cx);
    let line = em * ratio;

    let mut style = window.text_style();
    style.font_size = px(em).into();
    style.font_weight = FontWeight::SEMIBOLD;
    let mut advance = |c: char| {
        let shaped = text(c.to_string()).tabular().shape(&style, window);
        shaped.clusters.last().map_or(0., |cluster| cluster.right)
    };
    let shown: &str = if amount.is_empty() { "0" } else { amount };
    let keys = keyed(shown);
    let natural: Vec<f32> = keys.iter().map(|(c, _)| advance(*c)).collect();
    let sign = if dollars { advance('$') } else { 0. };
    let width = ((keys.len() + 1) as f32 * 0.62 * em)
        .max(0.8 * em)
        .min(260.);
    let widths = fit(&natural, 0.55 * em, width);

    let row = window.use_keyed_state("row", cx, |_, _| Row::default());
    let present = presence_list("characters", &keys, SLIDE, SLIDE, window, cx);
    let now = motion::now(cx);
    let slots = row.update(cx, |row, _| {
        let key = (amount.clone(), dollars);
        let behind = row.behind(now);
        let mut slots = HashMap::new();
        let mut x = 0.;
        for (key, width) in keys.iter().zip(widths) {
            let slot = Slot {
                x,
                width,
                ..Default::default()
            };
            slots.insert(*key, slot);
            x += width;
        }
        // Those on their way out stay where they were in the box.
        for item in present.iter().filter(|item| !item.presence.open) {
            if let Some(slot) = row.slots.get(&item.key) {
                slots.entry(item.key).or_insert(*slot);
            }
        }
        let changed = row.key != key;
        let middle = (sign + width) / 2. - sign;
        for (key, slot) in &mut slots {
            slot.off_middle = slot.x - middle;
            let Some(last) = row.slots.get(key) else {
                slot.shift = 0.;
                continue;
            };
            slot.shift = if changed && !reduce {
                last.off_middle + last.shift * behind - slot.off_middle
            } else {
                last.shift
            };
        }
        if changed {
            (row.key, row.since) = (key, now);
        }
        row.slots = slots.clone();
        slots
    });
    let behind = row.read(cx).behind(now);
    if behind > 0. {
        window.request_animation_frame();
    }

    let characters: Vec<_> = present
        .iter()
        .filter_map(|item| {
            let slot = slots.get(&item.key)?;
            let (c, nth) = item.key;
            let id = SharedString::from(format!("{c}{nth}"));
            let start = if item.initial {
                [1., 0., 0.]
            } else {
                [0., 18., 10.]
            };
            let target = if item.presence.open {
                [1., 0., 0.]
            } else {
                [0., -14., 10.]
            };
            let [opacity, y, blur] = animated_from(id, start, target, SLIDE, window, cx);
            let (y, blur) = if reduce { (0., 0.) } else { (y, blur) };
            let character = div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(px(slot.x + slot.shift * behind))
                .w(px(slot.width))
                .flex()
                .items_center()
                .justify_center()
                .child(text(c.to_string()).tabular().nowrap());
            Some(
                effect(character)
                    .opacity(opacity)
                    .blur(blur.max(0.))
                    .transform(Transform::new().translate(0., y)),
            )
        })
        .collect();

    // The field's own text is hidden. Of its caret, which has the same color, a slit is left, and
    // the selection is drawn here, as the field has none that is grey.
    let (focused, selection) = {
        let input = state.read(cx);
        (input.is_focused(window), input.selection())
    };
    let x = |at: usize| -> f32 {
        let before = amount.get(..at).unwrap_or(amount);
        natural.iter().take(before.chars().count()).sum()
    };
    let (from, to) = (x(selection.start), x(selection.end));
    let input = div().size_full().flex().items_center().child(
        field(state)
            .placeholder_color(gpui::transparent_black())
            .aria_label(label.clone())
            .text_color(theme.foreground),
    );
    let input = if focused && selection.is_empty() {
        let slit = div()
            .absolute()
            .left(px(from.min(width - 1.) - 0.5))
            .w(px(2.))
            .h_full()
            .bg(gpui::black());
        effect(input).mask(div().relative().size_full().child(slit))
    } else {
        effect(input).opacity(0.)
    };
    let selected = (focused && !selection.is_empty()).then(|| {
        div()
            .absolute()
            .left(px(from))
            .w(px(to - from))
            .h_full()
            .bg(alpha(theme.foreground, 0.1))
    });

    // Chromium doesn't make an input lower than its font.
    let height = if ratio == 1. {
        (em * 1.21).round()
    } else {
        line
    };
    let digits = Arc::new(vec![("tnum".to_owned(), 1)]);
    div()
        .flex()
        .min_w_0()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .type_px(em, line)
        .semibold()
        .font_features(FontFeatures(digits))
        .when(dollars, |this| {
            this.child(
                div()
                    .flex_none()
                    .text_color(alpha(theme.muted_foreground, 0.65))
                    .child(text("$").tabular().nowrap()),
            )
        })
        .child(
            div()
                .relative()
                .min_w_0()
                .w(px(width))
                .h(px(height))
                .children(selected)
                .child(input)
                .child(
                    effect(
                        div()
                            .cover()
                            .text_color(if amount.is_empty() {
                                alpha(theme.muted_foreground, 0.55)
                            } else {
                                theme.foreground
                            })
                            .children(characters),
                    )
                    .clip(),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_characters_are_told_apart() {
        assert_eq!(keyed("1.11"), [('1', 0), ('.', 0), ('1', 1), ('1', 2)]);
    }

    #[test]
    fn long_amounts_are_smaller() {
        assert_eq!(type_size("", false), (48., 1.));
        assert_eq!(type_size("1234.5", false), (48., 1.));
        assert_eq!(type_size("1234.56", false), (44., 1.5));
        assert_eq!(type_size("12345678", true), (48., 1.));
        assert_eq!(type_size("1234567890123", false), (30., 1.2));
    }

    #[test]
    fn characters_give_way_when_there_is_no_room() {
        assert_eq!(fit(&[20., 5.], 10., 40.), [20., 10.]);
        assert_eq!(fit(&[20., 20., 5.], 10., 40.), [15., 15., 10.]);
        assert_eq!(fit(&[20., 20.], 15., 10.), [15., 15.]);
        assert!(fit(&[], 1., 0.).is_empty());
    }
}
