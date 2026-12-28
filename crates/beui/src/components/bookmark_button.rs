//! Bookmark button.

use crate::{
    prelude::*,
    shared::pill::{self, Action, Look, Pill, Shape, pill_button},
    vector::{Placement, Stroke, SvgPath, drawing},
};
use std::rc::Rc;

type OnSavedChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A save toggle. A filled ribbon drops into the bookmark from above, a check cuts into it and the
/// label morphs into Saved. Unsaving lifts the ribbon back out.
///
/// It keeps its own state unless [`saved`](Self::saved) is given.
///
/// ```
/// # use beui::{bookmark_button::BookmarkButton, prelude::*};
/// BookmarkButton::new("save")
///     .name("Weekly report")
///     .on_saved_change(|saved, _, _| println!("saved: {saved}"));
/// ```
#[derive(IntoElement)]
pub struct BookmarkButton {
    pill: Pill,
    saved: Option<bool>,
    default_saved: bool,
    on_saved_change: Option<OnSavedChange>,
    icon_only: bool,
    name: Option<SharedString>,
    labels: BookmarkButtonLabels,
}

/// The words of a [`BookmarkButton`].
#[derive(Clone, Debug, PartialEq)]
pub struct BookmarkButtonLabels {
    /// Text of the button while it isn't saved, and its name without a `name`, "Save" by default.
    pub save: SharedString,
    /// Text of the button once it is saved, "Saved" by default.
    pub saved: SharedString,
    /// Names the button when it has a [`name`](BookmarkButton::name), "Save {name}" by default.
    pub save_name: SharedString,
}

impl Default for BookmarkButtonLabels {
    fn default() -> Self {
        Self {
            save: "Save".into(),
            saved: "Saved".into(),
            save_name: "Save {name}".into(),
        }
    }
}

impl BookmarkButton {
    /// Starts unsaved. `id` must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            pill: Pill::new(id),
            saved: None,
            default_saved: false,
            on_saved_change: None,
            icon_only: false,
            name: None,
            labels: BookmarkButtonLabels::default(),
        }
    }

    /// Whether the item is saved, when the caller keeps that.
    pub fn saved(mut self, saved: bool) -> Self {
        self.saved = Some(saved);
        self
    }

    /// Whether it starts saved, when it keeps its own state.
    pub fn default_saved(mut self, saved: bool) -> Self {
        self.default_saved = saved;
        self
    }

    /// Called with the new state on each press.
    pub fn on_saved_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_saved_change = Some(Rc::new(handler));
        self
    }

    /// Shows only the bookmark, without Save or Saved beside it.
    pub fn icon_only(mut self, icon_only: bool) -> Self {
        self.icon_only = icon_only;
        self
    }

    /// What is being saved, for assistive technology.
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }
}

pill_button!(
    BookmarkButton,
    BookmarkButtonLabels,
    "Plays a soft drop on save and a tap on unsave."
);

const RIBBON: &str = "M7 3.5h10a1.5 1.5 0 0 1 1.5 1.5v15.5L12 16.5l-6.5 4V5A1.5 1.5 0 0 1 7 3.5z";
const CHECK: &str = "M9 9.75l2.1 2.1L15 8";
/// Falls into the outline and lands on a light spring.
const DROP: Transition = Transition::spring(520., 26., 0.7);
const LIFT: Transition = Transition::tween(0.2, Ease::IN);
const DRAW: Transition = Transition::tween(0.22, Ease::OUT).delay(0.16);
const UNDRAW: Transition = Transition::tween(0.1, Ease::OUT);

impl RenderOnce for BookmarkButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.pill.id.clone();
        window.with_id(id, |window| {
            let default = self.default_saved;
            let own = window.use_keyed_state("saved", cx, |_, _| default);
            let saved = self.saved.unwrap_or(*own.read(cx));
            let pointer = pointer("pointer", window, cx);
            let look = if saved {
                Look::tinted(cx)
            } else {
                Look::quiet(self.pill.hovered(&pointer), cx)
            };
            let icon = icon(saved, window, cx);
            let labels = self.labels;
            let name = pill::named(self.name, &labels.save_name, &labels.save);
            let word = if saved { labels.saved } else { labels.save };

            let (sound, controlled) = (self.pill.sound, self.saved.is_some());
            let on_saved_change = self.on_saved_change;
            let press: Action = Rc::new(move |window, cx| {
                // A press can come before the last one has been drawn.
                let saved = if controlled { saved } else { *own.read(cx) };
                let next = !saved;
                if sound && next {
                    crate::sounds::DROP.play(cx);
                } else if sound {
                    crate::sounds::TAP.play_with(1., 0.85, cx);
                }
                if !controlled {
                    own.update(cx, |own, cx| {
                        *own = next;
                        cx.notify();
                    });
                }
                if let Some(on_saved_change) = &on_saved_change {
                    on_saved_change(next, window, cx);
                }
            });
            let shape = Shape {
                height: 32.,
                look,
                press: 0.94,
                gap: false,
            };
            self.pill.show(pointer, shape, press, window, cx, |button| {
                button
                    .px_2()
                    .aria_label(name)
                    .aria_toggled(saved.into())
                    .child(icon)
                    .when(!self.icon_only, |this| this.child(pill::word(word)))
            })
        })
    }
}

fn icon(saved: bool, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let paper = cx.theme().background;
    let shown = f32::from(u8::from(saved));
    let (up, opacity, drawn) = if motion::reduced_motion(cx) {
        let fade = Transition::tween(0.15, Ease::CSS_OUT);
        let opacity = animated("opacity", shown, fade, window, cx);
        (0., opacity, shown)
    } else {
        let (drop, draw) = if saved { (DROP, DRAW) } else { (LIFT, UNDRAW) };
        let up = animated("up", 24. * (1. - shown), drop, window, cx);
        (up, 1., animated("drawn", shown, draw, window, cx))
    };
    let outline = drawing(move |bounds, window, _| {
        let color = window.text_style().color;
        let at = Placement::fit(bounds, 24., 24.);
        SvgPath::parse(RIBBON).stroke(Stroke::round(2.), at, color, window);
    });
    let ribbon = drawing(move |bounds, window, _| {
        let color = window.text_style().color;
        let mut at = Placement::fit(bounds, 24., 24.);
        at.origin.y -= px(up * at.scale);
        let ribbon = SvgPath::parse(RIBBON);
        ribbon.fill(at, color, window);
        ribbon.stroke(Stroke::round(2.), at, color, window);
        SvgPath::parse(CHECK).stroke(pill::partly(2., drawn), at, paper, window);
    });
    // Hidden above the box until it falls in.
    let hidden = up >= 24. || opacity == 0.;
    div()
        .relative()
        .flex_none()
        .size_4()
        .overflow_hidden()
        .child(outline.cover())
        .when(!hidden, |this| {
            this.child(
                div()
                    .cover()
                    .child(effect(ribbon.size_full()).opacity(opacity)),
            )
        })
}
