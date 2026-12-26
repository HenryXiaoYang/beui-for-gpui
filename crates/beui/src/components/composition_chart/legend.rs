//! The parts by name.

use super::{Model, State};
use crate::{format::to_fixed, interaction::focus_visible, prelude::*, shared::xy::fill};
use gpui::{
    AvailableSpace, Bounds, CursorStyle, Element, FocusHandle, GlobalElementId, InspectorElementId,
    LayoutId, Role, Style, prelude::Refineable as _,
};
use std::{panic::Location, rc::Rc};

const ROW: f32 = 48.;
const COLUMN_GAP: f32 = 16.;
const ROW_GAP: f32 = 4.;

/// Names the parts of a composition chart with their shares in the inspected period. Pointing at
/// one or focusing it makes it stand out, a click keeps it so, and Escape lets go of it. Goes
/// inside a [`CompositionChart`](super::CompositionChart).
///
/// It has two, three or six columns, depending on its width.
#[derive(IntoElement)]
pub struct CompositionChartLegend {
    style: StyleRefinement,
}

impl CompositionChartLegend {
    /// Needs no data of its own: it lists the series of the
    /// [`CompositionChart`](super::CompositionChart) around it, and panics when it is drawn outside
    /// of one.
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for CompositionChartLegend {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CompositionChartLegend {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let count = match model.column() {
            Some(_) => model.data.series.len(),
            None => 0,
        };
        let mut style = StyleRefinement::default().w_full().min_w_0();
        style.refine(&self.style);
        Grid {
            count,
            model: Some(model),
            style,
            content: None,
        }
    }
}

/// How many columns fit, by beUI's container queries.
fn columns(width: f32) -> usize {
    match width {
        width if width >= 900. => 6,
        width if width >= 480. => 3,
        _ => 2,
    }
}

/// Entries in columns whose number depends on the width, which is known only while laying out.
struct Grid {
    count: usize,
    model: Option<Rc<Model>>,
    style: StyleRefinement,
    content: Option<AnyElement>,
}

impl Element for Grid {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some("legend".into())
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.refine(&self.style);
        let count = self.count;
        let layout = window.request_measured_layout(style, move |known, available, _, _| {
            let width = known.width.unwrap_or(match available.width {
                AvailableSpace::Definite(width) => width,
                _ => px(0.),
            });
            let rows = count.div_ceil(columns(width.into())) as f32;
            let height = (rows * (ROW + ROW_GAP) - ROW_GAP).max(0.);
            size(width, known.height.unwrap_or(px(height)))
        });
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(model) = self.model.take().filter(|_| self.count > 0) else {
            return;
        };
        let columns = columns(bounds.size.width.into());
        let gaps = COLUMN_GAP * (columns - 1) as f32;
        let width = (bounds.size.width - px(gaps)) / columns as f32;
        let entries = (0..self.count).map(|index| {
            let (row, column) = (index / columns, index % columns);
            let entry = window.with_id(model.data.series[index].id.clone(), |window| {
                entry(&model, index, window, cx)
            });
            div()
                .absolute()
                .left((width + px(COLUMN_GAP)) * column as f32)
                .top(px((ROW + ROW_GAP) * row as f32))
                .w(width)
                .h(px(ROW))
                .child(entry)
        });
        let entries: Vec<_> = entries.collect();
        let mut content = div()
            .relative()
            .size_full()
            .children(entries)
            .into_any_element();
        let size = bounds.size.map(AvailableSpace::Definite);
        content.prepaint_as_root(bounds.origin, size, window, cx);
        self.content = Some(content);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(content) = &mut self.content {
            content.paint(window, cx);
        }
    }
}

fn entry(
    model: &Rc<Model>,
    index: usize,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let series = &model.data.series[index];
    let (share, value) = match model.column() {
        Some(column) if column.valid => {
            let segment = column.segments[index];
            let value = (model.format_value)(segment.value.unwrap_or(0.));
            (format!("{}%", to_fixed(segment.share, 1)), value)
        }
        _ => ("–".into(), model.labels.missing_value.clone()),
    };
    let pinned = model.pinned.as_ref() == Some(&series.id);
    let opacity = if model.dimmed(&series.id) { 0.4 } else { 1. };
    let opacity = animated("opacity", opacity, Transition::CSS, window, cx);
    let focus = focus(model, &series.id, window, cx);
    let ringed = focus_visible("ring", &focus, window, cx);

    let change = |run: fn(&mut State, &SharedString)| {
        let (state, id) = (model.state.clone(), series.id.clone());
        move |cx: &mut App| {
            state.update(cx, |state, cx| {
                run(state, &id);
                cx.notify();
            });
        }
    };
    let enter = change(|state, id| state.hovered = Some(id.clone()));
    let leave = change(|state, id| {
        if state.hovered.as_ref() == Some(id) {
            state.hovered = None;
        }
    });
    let toggle = change(|state, id| {
        state.pinned = (state.pinned.as_ref() != Some(id)).then(|| id.clone());
    });
    let clear = change(|state, _| {
        (state.pinned, state.hovered, state.focused) = (None, None, None);
    });
    let button = div()
        .id(series.id.clone())
        .role(Role::Button)
        .aria_label(fill(&model.labels.highlight, &[("name", &series.name)]))
        .aria_description(format!("{share}, {value}"))
        .aria_toggled(pinned.into())
        .relative()
        .size_full()
        .flex()
        .items_center()
        .gap(px(10.))
        .rounded(px(6.))
        .px_2()
        .type_xs()
        .cursor(CursorStyle::PointingHand)
        .when(pinned, |this| this.bg(alpha(theme.muted, 0.6)))
        .track_focus(&focus)
        .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
        .on_hover(move |hovered, _, cx| if *hovered { enter(cx) } else { leave(cx) })
        .on_click(move |_, _, cx| toggle(cx))
        .on_key_down(move |event, _, cx| {
            if event.keystroke.key == "escape" {
                clear(cx);
            }
        })
        .when(ringed, |this| {
            this.child(
                div()
                    .absolute()
                    .inset(px(-4.))
                    .rounded(px(10.))
                    .border_2()
                    .border_color(theme.ring),
            )
        })
        .child(
            div()
                .flex_none()
                .h_6()
                .w_1()
                .rounded_full()
                .bg(series.color),
        )
        .child(
            div()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_0p5()
                .child(
                    div()
                        .text_color(theme.muted_foreground)
                        .child(text(series.name.clone()).truncate()),
                )
                .child(div().mono().child(text(share).tabular())),
        );
    button.opacity(opacity)
}

/// The entry's focus, which `state` follows.
fn focus(model: &Model, id: &SharedString, window: &mut Window, cx: &mut App) -> FocusHandle {
    let own = window.use_keyed_state("focus", cx, |_, cx| {
        (cx.focus_handle().tab_stop(true), false)
    });
    let focus = own.read(cx).0.clone();
    let focused = focus.is_focused(window);
    let moved = own.update(cx, |own, _| {
        std::mem::replace(&mut own.1, focused) != focused
    });
    if moved {
        let (state, id) = (model.state.clone(), id.clone());
        // Drawing has begun, so that a change now wouldn't show.
        window.defer(cx, move |_, cx| {
            state.update(cx, |state, cx| {
                if focused {
                    state.focused = Some(id);
                } else if state.focused.as_ref() == Some(&id) {
                    state.focused = None;
                }
                cx.notify();
            });
        });
    }
    focus
}
