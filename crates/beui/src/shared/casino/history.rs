//! The strip of recent rounds.

use super::{EXIT, Heat, format_multiplier};
use crate::{
    Transform,
    motion::{SPRING_LAYOUT, SPRING_LAYOUT_FROM_REST, presence_list},
    prelude::*,
};
use gpui::{Role, linear_color_stop, linear_gradient};

const GAP: f32 = 6.;
const HEIGHT: f32 = 20.;

/// A round that has ended.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Entry {
    /// Unique among the rounds shown.
    pub id: usize,
    pub value: f64,
}

/// Recent rounds, newest first, that slide in from the left. Fills its parent.
#[derive(IntoElement)]
pub(crate) struct History {
    entries: Vec<Entry>,
    tier: fn(f64) -> Heat,
    aria_label: SharedString,
    empty: SharedString,
}

impl History {
    /// `empty` shows before the first round.
    pub(crate) fn new(entries: Vec<Entry>, aria_label: SharedString, empty: SharedString) -> Self {
        Self {
            entries,
            tier: Heat::of,
            aria_label,
            empty,
        }
    }

    /// Colors the pills in another way than by [`Heat::of`].
    pub(crate) fn tier(mut self, tier: fn(f64) -> Heat) -> Self {
        self.tier = tier;
        self
    }
}

impl RenderOnce for History {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let mut style = window.text_style();
        style.font_size = px(12.).into();
        style.font_weight = gpui::FontWeight::MEDIUM;
        let mut left = 0.;
        let places: Vec<_> = (self.entries.iter())
            .map(|entry| {
                let label = text(format_multiplier(entry.value)).tabular();
                let shaped = label.shape(&style, window);
                let width: f32 = shaped.wrap(None, None).iter().map(|line| line.width).sum();
                let at = left;
                left += width + 16. + GAP;
                (*entry, at)
            })
            .collect();
        // `None` is the text shown before the first round.
        let mut keys: Vec<_> = places.iter().map(|(entry, _)| Some(entry.id)).collect();
        if keys.is_empty() {
            keys.push(None);
        }
        let enter = if reduce {
            Transition::tween(0.15, Ease::CSS_OUT)
        } else {
            SPRING_LAYOUT
        };
        window.with_id("history", |window| {
            let shown = presence_list("rounds", &keys, enter, EXIT, window, cx);
            let pills: Vec<_> = shown
                .into_iter()
                .filter_map(|present| {
                    let p = if present.initial && present.presence.open {
                        1.
                    } else {
                        present.presence.progress
                    };
                    let slot = div().absolute().top_0().h(px(HEIGHT)).flex().items_center();
                    let Some(id) = present.key else {
                        let empty = text(self.empty.clone()).nowrap().id("empty");
                        let empty = div()
                            .type_xs()
                            .text_color(theme.muted_foreground)
                            .child(empty);
                        let empty = slot.left_0().child(effect(empty).opacity(p));
                        return Some(empty.into_any_element());
                    };
                    // The oldest leaves beyond the end of the strip, where nothing shows.
                    let (entry, left) = *places.iter().find(|(entry, _)| entry.id == id)?;
                    let glide = if reduce {
                        Transition::NONE
                    } else {
                        SPRING_LAYOUT_FROM_REST
                    };
                    let left = animated(("left", id), left, glide, window, cx);
                    let [fill, ink] = (self.tier)(entry.value).pill(cx);
                    let pill = div()
                        .flex_none()
                        .rounded_full()
                        .px_2()
                        .py_0p5()
                        .type_xs()
                        .medium()
                        .bg(fill)
                        .text_color(ink)
                        .child(text(format_multiplier(entry.value)).tabular().nowrap());
                    let transform = if reduce {
                        Transform::new()
                    } else {
                        Transform::new()
                            .translate(-8. * (1. - p), 0.)
                            .scale(0.9 + 0.1 * p)
                    };
                    let pill = effect(pill).opacity(p.clamp(0., 1.)).transform(transform);
                    let slot = slot
                        .id(id)
                        .role(Role::ListItem)
                        .aria_label(format_multiplier(entry.value));
                    Some(slot.left(px(left)).child(pill).into_any_element())
                })
                .collect();
            let strip = div().relative().w_full().h(px(HEIGHT)).children(pills);
            // Whole up to 85%, then fading out.
            let mask = div()
                .size_full()
                .flex()
                .child(div().h_full().w(gpui::relative(0.85)).bg(gpui::white()))
                .child(div().h_full().flex_1().bg(linear_gradient(
                    90.,
                    linear_color_stop(gpui::white(), 0.),
                    linear_color_stop(gpui::white().opacity(0.), 1.),
                )));
            div()
                .id("rounds")
                .role(Role::List)
                .aria_label(self.aria_label)
                .min_w_0()
                .flex_1()
                .child(effect(strip).mask(mask).clip())
        })
    }
}
