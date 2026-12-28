//! Project Folder.

mod cards;
mod state;

use crate::{
    Filter, Transform, font,
    interaction::focus_visible,
    modal::{cycle_focus, inert, trap_focus},
    overlay::{Dismiss, overlay},
    prelude::*,
};
use cards::{CARD, Fan, Pose, columns, placed};
use gpui::{Div, Entity, FocusHandle, Role, Stateful, accesskit::HasPopup};
use state::State;
use std::rc::Rc;

type Content = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// A card of a [`ProjectFolder`], such as the thumbnail of a file.
#[derive(Clone)]
pub struct ProjectFolderPreview {
    id: SharedString,
    content: Content,
}

impl ProjectFolderPreview {
    /// `id` names the card among the others of its folder. `content` fills it, which is 94 by 158
    /// pixels in the folder and larger in the overlay. While the card moves it shows in both.
    pub fn new<E: IntoElement>(
        id: impl Into<SharedString>,
        content: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            content: Rc::new(move |window, cx| content(window, cx).into_any_element()),
        }
    }
}

/// What a [`ProjectFolder`] says, for translation.
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectFolderLabels {
    /// The text beside the count, "Updated recently" by default, unless the folder has a
    /// description of its own.
    pub description: SharedString,
    /// How many files there are when that is one, "{count} file" by default. `{count}` is the
    /// number.
    pub count_one: SharedString,
    /// "{count} files" by default, for none or more than one. An
    /// [`item_label`](ProjectFolder::item_label) takes the place of both.
    pub count_other: SharedString,
    /// Name of the area around the overlay, which closes it, for screen readers. "Close file
    /// overlay" by default.
    pub close_overlay: SharedString,
    /// Name of the overlay's close button for screen readers, "Close {title}" by default. `{title}`
    /// is the folder's name.
    pub close: SharedString,
}

impl Default for ProjectFolderLabels {
    fn default() -> Self {
        Self {
            description: "Updated recently".into(),
            count_one: "{count} file".into(),
            count_other: "{count} files".into(),
            close_overlay: "Close file overlay".into(),
            close: "Close {title}".into(),
        }
    }
}

type OnToggle = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type OnClick = Rc<dyn Fn(&mut Window, &mut App)>;

/// A folder with cards in it. They fan out while the pointer is over the folder or it has focus,
/// and a click lays them out over the whole window.
///
/// Escape, a press beside the cards and a button bring them back into the folder. Style the folder
/// to change its button.
///
/// ```
/// # use beui::{prelude::*, project_folder::{ProjectFolder, ProjectFolderPreview}};
/// # fn render() -> impl IntoElement {
/// let page = |name: &'static str| {
///     ProjectFolderPreview::new(name, move |_, _| div().size_full().p_2().child(text(name)))
/// };
/// ProjectFolder::new("brand", "Brand direction").previews([page("Logo"), page("Colors")])
/// # }
/// ```
#[derive(IntoElement)]
pub struct ProjectFolder {
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    previews: Vec<ProjectFolderPreview>,
    count: Option<usize>,
    item_label: Option<SharedString>,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OnToggle>,
    expanded: Option<bool>,
    default_expanded: bool,
    on_expanded_change: Option<OnToggle>,
    on_click: Option<OnClick>,
    disabled: bool,
    aria_label: Option<SharedString>,
    labels: ProjectFolderLabels,
    style: StyleRefinement,
}

/// More cards than this are left out.
const MAX_PREVIEWS: usize = 5;

impl ProjectFolder {
    /// `title` stands on the front of the folder and above the laid out cards.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            previews: Vec::new(),
            count: None,
            item_label: None,
            open: None,
            default_open: false,
            on_open_change: None,
            expanded: None,
            default_expanded: false,
            on_expanded_change: None,
            on_click: None,
            disabled: false,
            aria_label: None,
            labels: ProjectFolderLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// The text beside the count. "Updated recently" by default.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Adds one card after the ones that are there. Only the first five show.
    pub fn preview(self, preview: ProjectFolderPreview) -> Self {
        self.previews([preview])
    }

    /// Adds cards after the ones that are there. Only the first five show, and without any a click
    /// lays nothing out.
    pub fn previews(mut self, previews: impl IntoIterator<Item = ProjectFolderPreview>) -> Self {
        self.previews.extend(previews);
        self
    }

    /// How many files the folder says it has. The number of previews by default.
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    /// What one of the files is called, such as "photo". More than one get an "s", so this is for
    /// English only; translate [`labels`](Self::labels) instead.
    pub fn item_label(mut self, label: impl Into<SharedString>) -> Self {
        self.item_label = Some(label.into());
        self
    }

    /// Whether the folder is open and its cards are fanned out, for the caller to control.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether a folder that controls this itself starts open.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Called when the pointer, the focus, a click or closing the overlay opens or closes it.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Whether the cards are laid out over the window, for the caller to control.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Whether a folder that controls this itself starts with its cards laid out.
    pub fn default_expanded(mut self, expanded: bool) -> Self {
        self.default_expanded = expanded;
        self
    }

    /// Called when the cards are to be laid out or put back.
    pub fn on_expanded_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_expanded_change = Some(Rc::new(handler));
        self
    }

    /// Called after a click on the folder has begun to lay out its cards.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Dims the folder and leaves it as it is.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Names the folder for assistive technology, which otherwise reads its text.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// The folder's texts in another language. English by default.
    pub fn labels(mut self, labels: ProjectFolderLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for ProjectFolder {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Changes what a folder shows, or asks the caller to.
#[derive(Clone)]
struct Actions {
    state: Entity<State>,
    opens: bool,
    expands: bool,
    on_open_change: Option<OnToggle>,
    on_expanded_change: Option<OnToggle>,
    on_click: Option<OnClick>,
}

impl Actions {
    fn open(&self, open: bool, window: &mut Window, cx: &mut App) {
        if !self.opens {
            return;
        }
        self.state.update(cx, |state, cx| {
            state.open = open;
            cx.notify();
        });
        if let Some(on_change) = &self.on_open_change {
            on_change(open, window, cx);
        }
    }

    fn expand(&self, expanded: bool, window: &mut Window, cx: &mut App) {
        if !self.expands {
            return;
        }
        self.state.update(cx, |state, cx| {
            state.expanded = expanded;
            cx.notify();
        });
        if let Some(on_change) = &self.on_expanded_change {
            on_change(expanded, window, cx);
        }
    }

    fn click(&self, window: &mut Window, cx: &mut App) {
        self.state.update(cx, |state, _| state.closing = false);
        self.expand(true, window, cx);
        self.open(true, window, cx);
        if let Some(on_click) = &self.on_click {
            on_click(window, cx);
        }
    }

    fn close(&self, window: &mut Window, cx: &mut App) {
        self.state.update(cx, |state, _| state.closing = true);
        self.open(false, window, cx);
        self.expand(false, window, cx);
    }
}

/// What the folder and its overlay draw from.
struct Scene {
    state: Entity<State>,
    previews: Vec<ProjectFolderPreview>,
    title: SharedString,
    count: String,
    reduce: bool,
    /// How far the cards have come on their trip.
    progress: f32,
    /// How far they are fanned out, and whether that is still changing.
    fan: f32,
    fanning: bool,
}

const FADE: Transition = Transition::tween(0.18, Ease::CSS_OUT);
/// The folder's height unless it is styled, which its perspective depends on.
const HEIGHT: f32 = 224.;

impl RenderOnce for ProjectFolder {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        crate::scope::scoped(id, window, |window| self.folder(window, cx))
    }
}

impl ProjectFolder {
    fn folder(mut self, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        self.previews.truncate(MAX_PREVIEWS);
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let state = window.use_keyed_state("state", cx, |_, _| {
            State::new(self.default_open, self.default_expanded)
        });
        let focus = window
            .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let hover = pointer("pointer", window, cx);
        let (disabled, any) = (self.disabled, !self.previews.is_empty());
        let actions = Actions {
            state: state.clone(),
            opens: !disabled,
            expands: !disabled && any,
            on_open_change: self.on_open_change.take(),
            on_expanded_change: self.on_expanded_change.take(),
            on_click: self.on_click.take(),
        };

        let focused = focus.is_focused(window);
        let (open, expanded, overlay) = state.update(cx, |state, cx| {
            let expanded = self.expanded.unwrap_or(state.expanded);
            if let Some(open) = state.notice(hover.hovered, focused, expanded)
                && !disabled
            {
                state.open = open;
                if let Some(on_change) = actions.on_open_change.clone() {
                    window.defer(cx, move |window, cx| on_change(open, window, cx));
                }
            }
            let open = self.open.unwrap_or(state.open) || expanded;
            state
                .cards
                .retain(|(id, _)| self.previews.iter().any(|preview| preview.id == *id));
            (open, expanded, state.show(expanded))
        });

        let spring = if reduce {
            Transition::NONE
        } else {
            motion::SPRING_LAYOUT
        };
        // Percent, because a spring that goes no further than 1 is cut short too soon.
        let target = if open && !reduce { 100. } else { 0. };
        let lid = animated("lid", target, spring, window, cx) / 100.;
        let mounts = state.read(cx).mounts;
        let fan = animated(("fan", mounts), target, spring, window, cx);
        let (fan, fanning) = (fan / 100., fan != target);
        // `motion` runs these from 0 to 1000, which decides when the spring has settled. A new id
        // for each trip starts it at rest.
        let progress = match state.read(cx).trip.count {
            0 => 1.,
            trip => animated_from(("trip", trip), 0., 1000., spring, window, cx) / 1000.,
        };
        let back = state.update(cx, |state, _| {
            state.trip.fan.get_or_insert(fan);
            state.trip.done = progress >= 1.;
            let back = state.closing && !expanded && (state.trip.done || reduce);
            if back {
                state.closing = false;
                state.restoring = !focused;
            }
            back
        });
        if back && !focused {
            let focus = focus.clone();
            window.on_next_frame(move |window, cx| focus.focus(window, cx));
        }

        let count = self.count.unwrap_or(self.previews.len());
        let scene = Scene {
            state,
            count: match &self.item_label {
                Some(label) => format!("{count} {label}{}", if count == 1 { "" } else { "s" }),
                None if count == 1 => self.labels.count_one.replace("{count}", "1"),
                None => {
                    let label = &self.labels.count_other;
                    label.replace("{count}", &count.to_string())
                }
            },
            previews: std::mem::take(&mut self.previews),
            title: self.title.clone(),
            reduce,
            progress,
            fan,
            fanning,
        };

        let trap = window.with_id("trap", |window| trap_focus(expanded, window, cx));
        let layer = (overlay && !back)
            .then(|| scene.overlay(expanded, &trap, &actions, &self.labels, window, cx));

        let button_bounds = bounds_tracker("button", window, cx);
        let press = if hover.pressed && !reduce && !disabled {
            0.98
        } else {
            1.
        };
        let press_spring = if reduce {
            Transition::NONE
        } else {
            motion::SPRING_PRESS
        };
        let press = animated("press", press, press_spring, window, cx);
        let ringed = focus_visible("ring", &focus, window, cx) && !disabled;

        let height = button_bounds.get(cx);
        let height = height.map_or(HEIGHT, |bounds| bounds.size.height.into());
        // The button looks at its children from in front of its middle, and they turn around its
        // bottom edge. A press scales each of them, because in a layer around all of them the glass
        // wouldn't blur what is behind it.
        let tilt = |degrees: f32| {
            Transform::new()
                .translate(0., -height / 2.)
                .scale(press)
                .perspective(1200.)
                .translate(0., height / 2.)
                .rotate_x(degrees)
        };
        let edge = alpha(theme.foreground, 0.1);
        let sheet = div()
            .cover()
            .rounded(px(16.))
            .border_1()
            .border_color(edge)
            .bg(alpha(theme.background, 0.25));
        let sheet = effect(sheet)
            .rounded(px(16.))
            .backdrop(Filter::Blur(24.))
            .origin(0.5, 1.)
            .transform(tilt(15. * lid));
        let description = self.description.unwrap_or(self.labels.description);
        let label = self
            .aria_label
            .unwrap_or_else(|| format!("{}, {}, {description}", self.title, scene.count).into());
        let front = div()
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .rounded(px(16.))
            .border_1()
            .border_color(edge)
            .bg(alpha(theme.background, 0.6))
            .child(
                div().flex().h_16().items_center().px_4().child(
                    div()
                        .min_w_0()
                        .type_px(20., 25.)
                        .medium()
                        .text_color(theme.foreground)
                        .child(text(self.title.clone()).line_clamp(2)),
                ),
            )
            .child(
                div()
                    .flex()
                    .h_12()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .border_t_1()
                    .border_color(edge)
                    .px_4()
                    .type_sm()
                    .child(
                        div()
                            .flex_none()
                            .medium()
                            .text_color(alpha(theme.foreground, 0.7))
                            .child(text(scene.count.clone())),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .text_color(theme.muted_foreground)
                            .child(text(description).truncate()),
                    ),
            );
        let front = effect(front)
            .rounded(px(16.))
            .backdrop(Filter::Blur(40.))
            .origin(0.5, 1.)
            .transform(tilt(-25. * lid));

        let mut button = hover
            .track(div().id("button"))
            .relative()
            .w(px(288.))
            .h(px(HEIGHT))
            .rounded(px(16.))
            .font_family(font::SANS)
            .role(Role::Button)
            .aria_expanded(expanded)
            .aria_label(label)
            .aria(move |node| {
                node.set_has_popup(HasPopup::Dialog);
                if disabled {
                    node.set_disabled();
                }
            });
        button.style().refine(&self.style);
        let middle = button_bounds.get(cx).map(|bounds| bounds.center());
        let middle = middle.map(|middle| [middle.x, middle.y].map(f32::from));
        let button = button
            .child(button_bounds.probe())
            .when(ringed, |this| {
                let rings = [ring(4., theme.background), ring(6., theme.ring)];
                let rings = div().cover().child(box_shadow(px(16.), rings));
                this.child(effect(rings).transform(Transform::new().scale(press)))
            })
            .child(sheet)
            .children(scene.cards(expanded, middle.zip(Some(press)), window, cx))
            .child(front);
        let button = if disabled {
            button.cursor(gpui::CursorStyle::OperationNotAllowed)
        } else {
            button
                .track_focus(&focus.tab_stop(!expanded))
                .cursor_pointer()
                .on_click(move |_, window, cx| actions.click(window, cx))
        };
        let button = effect(button).opacity(if disabled { 0.5 } else { 1. });
        div().id("folder").flex_none().child(button).children(layer)
    }
}

/// Cuts a card's content off inside its border.
fn inside(content: AnyElement, radius: f32) -> impl IntoElement {
    effect(div().size_full().child(content))
        .rounded(px(radius - 1.))
        .clip()
}

impl Scene {
    /// The cards in the folder, the middle one on top. `button` is its middle and its scale.
    fn cards(
        &self,
        expanded: bool,
        button: Option<([f32; 2], f32)>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        if expanded && self.progress >= 1. {
            return Vec::new();
        }
        let theme = *cx.theme();
        let count = self.previews.len();
        let mut cards: Vec<_> = (0..count).collect();
        // Those further out are below.
        let distance = |index: usize| (2 * index).abs_diff(count - 1);
        cards.sort_by_key(|&index| std::cmp::Reverse(distance(index)));
        let mut card = |index: usize| {
            let preview = &self.previews[index];
            let id = ElementId::Name(format!("card-{}", preview.id).into());
            let content = window.with_id(id, |window| (preview.content)(window, cx));
            let card = div()
                .absolute()
                .top_0()
                .left(gpui::relative(0.5))
                .ml(px(CARD[0] / -2.))
                .w(px(CARD[0]))
                .h(px(CARD[1]))
                .rounded(px(8.))
                .border_1()
                .border_color(alpha(theme.foreground, 0.1))
                .bg(alpha(theme.background, 0.45))
                .child(inside(content, 8.));
            let card = effect(card).rounded(px(8.)).backdrop(Filter::Blur(16.));
            let (state, id) = (self.state.clone(), preview.id.clone());
            let (progress, fanning) = (self.progress, self.fanning);
            let now = Fan::new(index, count, self.fan);
            placed(card, move |own, _, cx| {
                state.update(cx, |state, _| {
                    let began = Fan::new(index, count, state.trip.fan.unwrap_or_default());
                    let resting = Pose::resting(own.center, now);
                    let (middle, scale) = button.unwrap_or((own.center, 1.));
                    let card = state.card(&id);
                    if expanded {
                        // Goes along below the one in the overlay.
                        let Some((from, place)) = card.from.zip(card.place) else {
                            return resting.scaled(middle, scale);
                        };
                        let pose = from.toward(place, progress);
                        return Pose {
                            opacity: now.opacity * motion::crossfade(progress).1,
                            ..pose
                        };
                    }
                    let pose = match card.from {
                        Some(from) if progress < 1. => {
                            from.back(own.center, (began, now), fanning, progress)
                        }
                        _ => resting,
                    };
                    let pose = pose.scaled(middle, scale);
                    card.at = Some(pose);
                    pose
                })
            })
            .into_any_element()
        };
        cards.into_iter().map(&mut card).collect()
    }

    fn overlay(
        &self,
        expanded: bool,
        trap: &FocusHandle,
        actions: &Actions,
        labels: &ProjectFolderLabels,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let view = window.viewport_size();
        let shown = if expanded { 1. } else { 0. };
        let fade = if self.reduce { Transition::NONE } else { FADE };
        // It is there at once, and only fades out.
        let fading = ("overlay", self.state.read(cx).overlays);
        let shown = animated_from(fading, 1., shown, fade, window, cx);

        let close = actions.clone();
        let scrim = div()
            .id("scrim")
            .cover()
            .bg(alpha(theme.background, 0.8))
            .role(Role::Button)
            .aria_label(labels.close_overlay.clone())
            .on_click(move |_, window, cx| close.close(window, cx));
        let scrim = effect(scrim).backdrop(Filter::Blur(24.)).opacity(shown);

        let columns = columns(view.width.into());
        let cards = expanded.then(|| {
            let cards: Vec<_> = (self.previews.iter())
                .map(|preview| self.laid_out(preview, window, cx))
                .collect();
            div()
                .grid()
                .grid_cols(columns as u16)
                .gap_3()
                .children(cards)
        });
        let header = (shown > 0.).then(|| {
            let y = if self.reduce { 0. } else { -8. * (1. - shown) };
            effect(self.header(actions, labels, window, cx))
                .transform(Transform::new().translate(0., y))
                .opacity(shown)
        });
        let bounds = bounds_tracker("panel-bounds", window, cx);
        let panel = div()
            .id("panel")
            .occlude()
            .relative()
            .w_full()
            .max_w(px(976.))
            .child(bounds.probe())
            .children(header)
            .children(cards);
        let (keys, moving) = (trap.clone(), expanded);
        let dialog = div()
            .id("dialog")
            .track_focus(trap)
            .role(Role::Dialog)
            .aria(|node| node.set_modal())
            .aria_label(self.title.clone())
            .absolute()
            .left_6()
            .right_6()
            .top_8()
            .bottom_8()
            .flex()
            .justify_center()
            .map(|this| {
                if view.width < px(640.) {
                    this.items_start()
                } else {
                    this.items_center()
                }
            })
            .overflow_y_scroll()
            .font_family(font::SANS)
            .when(moving, |this| {
                this.on_key_down(move |event, window, cx| cycle_focus(event, &keys, window, cx))
            })
            .child(panel);
        let page = div().size_full().child(scrim).child(dialog);
        let layer = overlay("layer", inert(page, !expanded));
        if !expanded {
            return layer.into_any_element();
        }
        let close = actions.clone();
        // Its panel tells layers under this one that a press in it is not outside of them.
        let layer = layer.modal().panel(&bounds);
        let layer = layer.on_dismiss(move |reason, window, cx| {
            // The scrim takes care of presses, on release.
            if reason == Dismiss::Escape {
                close.close(window, cx);
            }
        });
        layer.into_any_element()
    }

    /// A card in the overlay.
    fn laid_out(
        &self,
        preview: &ProjectFolderPreview,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let id = ElementId::Name(format!("laid-out-{}", preview.id).into());
        let content = window.with_id(id, |window| (preview.content)(window, cx));
        let card = div()
            .w_full()
            .max_w(px(160.))
            .aspect_ratio(0.75)
            .rounded(px(12.))
            .border_1()
            .border_color(alpha(theme.foreground, 0.1))
            .bg(alpha(theme.background, 0.5))
            .child(inside(content, 12.));
        let card = effect(card).rounded(px(12.)).backdrop(Filter::Blur(24.));
        let (state, id, progress) = (self.state.clone(), preview.id.clone(), self.progress);
        let card = placed(card, move |own, _, cx| {
            state.update(cx, |state, _| {
                let card = state.card(&id);
                card.place = Some(own);
                let pose = match card.from {
                    Some(from) if progress < 1. => Pose {
                        opacity: motion::crossfade(progress).0,
                        ..from.toward(own, progress)
                    },
                    _ => own,
                };
                card.at = Some(pose);
                pose
            })
        });
        div().flex().items_center().justify_center().child(card)
    }

    fn header(
        &self,
        actions: &Actions,
        labels: &ProjectFolderLabels,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let focus = window
            .use_keyed_state("close-focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
            .read(cx)
            .clone();
        let ringed = focus_visible("close-ring", &focus, window, cx);
        let hover = pointer("close-pointer", window, cx);
        let color = if hover.hovered {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let color = animated("close-color", color, Transition::CSS, window, cx);
        let close = actions.clone();
        let button = hover
            .track(div().id("close"))
            .relative()
            .flex()
            .flex_none()
            .size_10()
            .items_center()
            .justify_center()
            .rounded_full()
            .border_1()
            .border_color(alpha(theme.foreground, 0.1))
            .bg(alpha(theme.background, 0.5))
            .text_color(color)
            .cursor_pointer()
            .role(Role::Button)
            .aria_label(labels.close.replace("{title}", &self.title))
            .track_focus(&focus)
            .on_click(move |_, window, cx| close.close(window, cx))
            .when(ringed, |this| {
                this.child(box_shadow(px(20.), [ring(2., theme.ring)]).border(1.))
            })
            .child(lucide::X.size_4());
        let button = effect(button).rounded(px(20.)).backdrop(Filter::Blur(24.));
        div()
            .mb_6()
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .child(
                div()
                    .min_w_0()
                    .child(
                        div()
                            .font_family(font::DISPLAY)
                            .type_xl()
                            .medium()
                            .text_color(theme.foreground)
                            .child(text(self.title.clone()).id("title")),
                    )
                    .child(
                        div()
                            .mt_1()
                            .type_sm()
                            .text_color(theme.muted_foreground)
                            .child(text(self.count.clone()).id("count")),
                    ),
            )
            .child(button)
    }
}

#[cfg(test)]
mod tests;
