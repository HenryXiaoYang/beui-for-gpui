//! Cards.

use crate::{interaction::BoundsTracker, prelude::*, scope::Names, text::Text};
use gpui::{
    AbsoluteLength, AvailableSpace, Bounds, ContentMask, Edges, Element, FocusHandle,
    GlobalElementId, InspectorElementId, LayoutId, MouseButton, Overflow, TextStyleRefinement,
};
use std::{cell::RefCell, panic::Location, rc::Rc};

/// What sets a card apart from the page: a border or a tint.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardVariant {
    /// A thin border on the page's background.
    #[default]
    Outlined,
    /// A tinted surface without a border.
    Muted,
}

/// Spacing of a card and all its parts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardSize {
    /// 24px of padding, and 24px between the parts.
    #[default]
    Default,
    /// 16px of padding, and 16px between the parts.
    Compact,
}

impl CardSize {
    fn inset(self) -> Pixels {
        match self {
            Self::Default => px(24.),
            Self::Compact => px(16.),
        }
    }
}

/// What a card tells the parts inside it.
#[derive(Clone)]
struct Surroundings {
    size: CardSize,
    bounds: BoundsTracker,
    above: Rc<RefCell<Vec<Above>>>,
    names: Names,
}

/// An element that is painted after the rest of the card, with what it inherits where it stands.
struct Above {
    element: AnyElement,
    path: GlobalElementId,
    mask: ContentMask<Pixels>,
    color: Hsla,
}

thread_local! {
    static SURROUNDINGS: RefCell<Option<Surroundings>> = const { RefCell::new(None) };
}

/// Tells a part named by these words from others in the card that say the same.
fn name(words: &SharedString) -> ElementId {
    SURROUNDINGS.with_borrow(|card| match card {
        Some(card) => card.names.id(words),
        None => words.clone().into(),
    })
}

fn inset() -> Pixels {
    SURROUNDINGS
        .with_borrow(|card| {
            card.as_ref()
                .map_or_else(CardSize::default, |card| card.size)
        })
        .inset()
}

const SELECT: Transition = Transition::css(0.2, Ease::TAILWIND);

/// A surface that groups a [`CardHeader`], a [`CardContent`] and a [`CardFooter`]. All are
/// optional, and other children span its full width. With `overflow_hidden()` it clips them to its
/// rounded corners.
///
/// ```
/// # use beui::{card::{Card, CardContent, CardFooter, CardHeader}, prelude::*};
/// # let confirm = div();
/// Card::new("order")
///     .child(CardHeader::new().title("Review order").description("Check the details."))
///     .child(CardContent::new().child(text("Team plan, 12 seats")))
///     .child(CardFooter::new().child(confirm));
/// ```
#[derive(IntoElement)]
pub struct Card {
    id: ElementId,
    variant: CardVariant,
    size: CardSize,
    interactive: bool,
    selected: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Card {
    /// An empty, outlined card. Hover, press and focus are kept under `id`, so it must be unique
    /// among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: CardVariant::default(),
            size: CardSize::default(),
            interactive: false,
            selected: false,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Whether it has a border or a tint, [`CardVariant::Outlined`] by default.
    pub fn variant(mut self, variant: CardVariant) -> Self {
        self.variant = variant;
        self
    }

    /// How much space there is in the card and between its parts, [`CardSize::Default`] by default.
    /// The parts inside follow it by themselves.
    pub fn size(mut self, size: CardSize) -> Self {
        self.size = size;
        self
    }

    /// Adds hover, press and keyboard focus feedback, for a card that is one target as a whole.
    /// Visual only: put the control that owns it inside, in a [`card_target`].
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// Outlines the card as chosen. Visual only: the control inside carries the state.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Card {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Card {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let pointer = pointer("pointer", window, cx);
            let bounds = bounds_tracker("bounds", window, cx);
            let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
            let focus = focus.read(cx).clone();
            let ringed = focus_visible_within(&focus, window, cx) && self.interactive;

            let (background, border) = match self.variant {
                CardVariant::Outlined => (theme.background, theme.border),
                CardVariant::Muted => (theme.muted, gpui::transparent_black()),
            };
            let press = window.use_keyed_state("press", cx, |_, _| false);
            let down = *press.read(cx);
            let border = if self.selected {
                theme.primary
            } else if self.interactive && (pointer.hovered || down) {
                theme.border_strong
            } else {
                border
            };
            let background = animated("background", background, SELECT, window, cx);
            let border = animated("border", border, SELECT, window, cx);
            let selected = f32::from(u8::from(self.selected));
            let selected = animated("selected", selected, SELECT, window, cx);
            // A drag that starts from the card, of a sheet around it say, ends the press.
            let pressed =
                self.interactive && down && !cx.has_active_drag() && !motion::reduced_motion(cx);
            let scale = if pressed { 0.985 } else { 1. };
            let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);

            // Heard before the controls inside, which may keep a press or its end to themselves.
            let hold = move |down: bool| {
                let press = press.clone();
                move |button: MouseButton, cx: &mut App| {
                    if button == MouseButton::Left && *press.read(cx) != down {
                        press.write(cx, down);
                    }
                }
            };
            let (begin, end, end_outside) = (hold(true), hold(false), hold(false));
            let mut surface = pointer
                .track(div().id(id))
                .capture_any_mouse_down(move |event, _, cx| begin(event.button, cx))
                .capture_any_mouse_up(move |event, _, cx| end(event.button, cx))
                .on_mouse_up_out(MouseButton::Left, move |event, _, cx| {
                    end_outside(event.button, cx);
                })
                .relative()
                .flex()
                .flex_col()
                .rounded_2xl()
                .border_1()
                .border_color(border)
                .bg(background)
                .text_color(theme.card_foreground)
                .map(|this| match self.size {
                    CardSize::Default => this.gap_6().py_6(),
                    CardSize::Compact => this.gap_4().py_4(),
                })
                .when(self.interactive, |this| this.cursor_pointer())
                .child(bounds.probe())
                .children(self.children);
            surface.style().refine(&self.style);
            let style = surface.style();
            let radius = style
                .corner_radii
                .top_left
                .unwrap_or(AbsoluteLength::Pixels(px(16.)))
                .to_pixels(window.rem_size());
            let clips = [style.overflow.x, style.overflow.y].contains(&Some(Overflow::Hidden));
            // Drawn apart from the content, so that a clip leaves the border alone, as in CSS, and so
            // that the ring can overlap the border: side by side, their corners would show a seam.
            let mut base = div().cover().border_1();
            base.style().corner_radii = style.corner_radii.clone();
            base.style().background = style.background.take();
            base.style().border_color = style.border_color.take();
            let opacity = style.opacity.take().unwrap_or(1.);
            let overlap = selected / 2.;
            let around = div()
                .relative()
                .size_full()
                .child(base)
                .child(div().absolute().inset(px(overlap)).child(box_shadow(
                    (radius - px(overlap)).max(px(0.)),
                    [ring(selected + overlap, alpha(theme.primary, selected))],
                )))
                .when(ringed, |this| {
                    this.child(
                        div()
                            .absolute()
                            .inset(px(-4.))
                            .rounded(radius + px(4.))
                            .border_2()
                            .border_color(theme.foreground),
                    )
                });
            let surface = effect(surface);
            let surface = if clips {
                let inside = div().size_full().bg(gpui::black());
                let inside = inside.rounded((radius - px(1.)).max(px(0.)));
                surface.mask(div().size_full().p_px().child(inside))
            } else {
                surface
            };
            effect(Frame {
                surroundings: Surroundings {
                    size: self.size,
                    bounds,
                    above: Rc::default(),
                    names: Names::default(),
                },
                focus,
                around: around.into_any_element(),
                surface: surface.into_any_element(),
            })
            .transform(crate::Transform::new().scale(scale))
            .opacity(opacity)
        })
    }
}

/// Whether something inside `focus` was focused with the keyboard: CSS `:has(:focus-visible)`.
fn focus_visible_within(focus: &FocusHandle, window: &mut Window, cx: &mut App) -> bool {
    let state = window.use_keyed_state("focus-within", cx, |_, _| (None, false));
    let inside = window
        .focused(cx)
        .filter(|_| focus.contains_focused(window, cx))
        .map(|focused| focused.downgrade());
    let by_keyboard = window.last_input_was_keyboard();
    state.update(cx, |state, _| {
        if state.0 != inside {
            let visible = inside.is_some() && by_keyboard;
            *state = (inside, visible);
        }
        state.1
    })
}

/// A card's surface, with what is drawn around it, telling the parts inside about the card.
struct Frame {
    surroundings: Surroundings,
    focus: FocusHandle,
    around: AnyElement,
    surface: AnyElement,
}

impl Frame {
    fn within<R>(&mut self, run: impl FnOnce(&mut AnyElement) -> R) -> R {
        let outer = SURROUNDINGS.replace(Some(self.surroundings.clone()));
        let result = run(&mut self.surface);
        SURROUNDINGS.set(outer);
        result
    }
}

impl Element for Frame {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let layout = self.within(|surface| surface.request_layout(window, cx));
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
        // Only to know when the focus is inside. `track_focus` would also take it on a press.
        window.set_focus_handle(&self.focus, cx);
        let space = bounds.size.map(AvailableSpace::Definite);
        self.around
            .prepaint_as_root(bounds.origin, space, window, cx);
        // Lists render their items here.
        self.within(|surface| surface.prepaint(window, cx));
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
        self.around.paint(window, cx);
        let outer = SURROUNDINGS.replace(Some(self.surroundings.clone()));
        self.surface.paint(window, cx);
        SURROUNDINGS.set(outer);
        let depth = window.with_global_id("card".into(), |id, _| id.len() - 1);
        for mut above in self.surroundings.above.take() {
            let color = TextStyleRefinement {
                color: Some(above.color),
                ..Default::default()
            };
            window.with_content_mask(Some(above.mask), |window| {
                window.with_text_style(Some(color), |window| {
                    let path = &above.path[depth..above.path.len() - 1];
                    within_path(path, window, &mut |window| {
                        above.element.paint(window, cx);
                    });
                });
            });
        }
    }
}

/// Runs `paint` with `ids` on top of the window's stack of ids.
fn within_path(ids: &[ElementId], window: &mut Window, paint: &mut dyn FnMut(&mut Window)) {
    match ids {
        [] => paint(window),
        [id, rest @ ..] => window.with_id(id.clone(), |window| within_path(rest, window, paint)),
    }
}

type Stretch = Box<dyn FnOnce(Edges<Pixels>) -> AnyElement>;

/// Stretches the control that owns an [`interactive`](Card::interactive) card, such as its checkbox
/// or radio, so that hovering and clicking the card anywhere does so to the control. The control
/// stays where it is.
///
/// It works by padding, so the control's outermost element must have no surface of its own. Put any
/// other control inside the card, such as a link or a menu, in [`above_card_target`].
///
/// ```
/// # use beui::{card::{Card, CardHeader, card_target}, prelude::*};
/// # let checkbox = div();
/// Card::new("invoice")
///     .interactive(true)
///     .child(CardHeader::new().title("Invoice").action(card_target(checkbox)));
/// ```
pub fn card_target(control: impl IntoElement + Styled + 'static) -> CardTarget {
    CardTarget(Box::new(|reach| {
        control
            .flex_none()
            .pt(reach.top)
            .mt(-reach.top)
            .pr(reach.right)
            .mr(-reach.right)
            .pb(reach.bottom)
            .mb(-reach.bottom)
            .pl(reach.left)
            .ml(-reach.left)
            .into_any_element()
    }))
}

/// Made by [`card_target`].
#[derive(IntoElement)]
pub struct CardTarget(Stretch);

impl RenderOnce for CardTarget {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let own = bounds_tracker("card-target", window, cx);
        let card = SURROUNDINGS.with_borrow(|card| card.as_ref()?.bounds.get(cx));
        let reach = match card.zip(own.get(cx)) {
            Some((card, own)) => reach(card, own),
            None => Edges::default(),
        };
        div()
            .relative()
            .flex()
            .flex_none()
            .child(own.probe())
            .child(self.0(reach))
    }
}

/// Keeps another control inside a card above the [`card_target`], so that a click on it isn't also
/// one on the target. Tab reaches it after the rest of the card.
///
/// ```
/// # use beui::{card::{Card, CardFooter, CardHeader, above_card_target, card_target}, prelude::*};
/// # let (checkbox, preview) = (div(), div());
/// Card::new("invoice")
///     .interactive(true)
///     .child(CardHeader::new().title("Invoice").action(card_target(checkbox)))
///     .child(CardFooter::new().child(above_card_target(preview)));
/// ```
pub fn above_card_target(control: impl IntoElement) -> AboveCardTarget {
    let control = div()
        .flex()
        .flex_none()
        .cursor_default()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(control);
    AboveCardTarget(Some(control.into_any_element()))
}

/// Made by [`above_card_target`].
pub struct AboveCardTarget(Option<AnyElement>);

impl Element for AboveCardTarget {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let control = self.0.as_mut().expect("a control that isn't painted yet");
        (control.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(control) = &mut self.0 {
            control.prepaint(window, cx);
        }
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
        let Some(mut element) = self.0.take() else {
            return;
        };
        let above = SURROUNDINGS.with_borrow(|card| Some(card.as_ref()?.above.clone()));
        let Some(above) = above else {
            return element.paint(window, cx);
        };
        // The id only completes a path, of which `Frame::paint` leaves it out.
        let path = window.with_global_id("above".into(), |id, _| id.clone());
        above.borrow_mut().push(Above {
            element,
            path,
            mask: window.content_mask(),
            color: window.text_style().color,
        });
    }
}

/// How far `card` extends past `control` on each side.
fn reach(card: Bounds<Pixels>, control: Bounds<Pixels>) -> Edges<Pixels> {
    Edges {
        top: control.top() - card.top(),
        right: card.right() - control.right(),
        bottom: card.bottom() - control.bottom(),
        left: control.left() - card.left(),
    }
    .map(|edge| (*edge).max(px(0.)))
}

/// A card's title and description, with an optional action at the top right.
#[derive(IntoElement)]
pub struct CardHeader {
    children: Vec<AnyElement>,
    action: Option<AnyElement>,
    style: StyleRefinement,
}

impl CardHeader {
    /// Starts empty; add a title, a description and an action. Its side padding is that of the
    /// [`Card`] around it, 24px outside of one.
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            action: None,
            style: StyleRefinement::default(),
        }
    }

    /// Adds a [`CardTitle`]. Add that as a child instead to style it or make it a heading.
    pub fn title(self, title: impl Into<SharedString>) -> Self {
        self.child(CardTitle::new(title))
    }

    /// Adds a [`CardDescription`].
    pub fn description(self, description: impl Into<SharedString>) -> Self {
        self.child(CardDescription::new(description))
    }

    /// Sits beside the title and description, at the top right.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl ParentElement for CardHeader {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for CardHeader {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CardHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        // beUI's grid always has two rows, so the gap stays when one of them is empty.
        let missing = 2usize.saturating_sub(self.children.len());
        let mut header = div()
            .flex()
            .items_start()
            .gap_1p5()
            .px(inset())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap_1p5()
                    .children(self.children)
                    .children((0..missing).map(|_| div())),
            )
            .children(
                self.action
                    .map(|action| div().flex().flex_none().items_center().child(action)),
            );
        header.style().refine(&self.style);
        header
    }
}

/// The title in a [`CardHeader`]. Children, such as a badge, follow the text in its row.
#[derive(IntoElement)]
pub struct CardTitle {
    title: SharedString,
    icon: Option<AnyElement>,
    children: Vec<AnyElement>,
    level: Option<usize>,
    style: StyleRefinement,
}

impl CardTitle {
    /// 16px text in medium weight that wraps. A screen reader reads it as plain text unless
    /// [`heading`](Self::heading) is set.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            icon: None,
            children: Vec::new(),
            level: None,
            style: StyleRefinement::default(),
        }
    }

    /// Goes before the text.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Makes it a heading of this level, 1 to 6, for a card that starts a section.
    pub fn heading(mut self, level: usize) -> Self {
        self.level = Some(level);
        self
    }
}

impl ParentElement for CardTitle {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for CardTitle {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CardTitle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let title = text(self.title.clone());
        // A heading is read as a whole.
        let title = match self.level {
            Some(_) => title,
            None => title.id("text"),
        };
        let mut title = div()
            .id(name(&self.title))
            .type_px(16., 22.)
            .medium()
            .text_color(cx.theme().foreground)
            .when_some(self.level, |this, level| {
                // beUI's stylesheet sets its larger headings in the display font.
                this.when(level <= 3, |this| this.font_family(crate::font::DISPLAY))
                    .role(gpui::Role::Heading)
                    .aria_level(level)
                    .aria_label(self.title.clone())
            })
            .map(|this| {
                if self.icon.is_none() && self.children.is_empty() {
                    return this.child(title);
                }
                this.flex()
                    .items_center()
                    .gap_2()
                    .children(self.icon)
                    .child(div().min_w_0().child(title))
                    .children(self.children)
            });
        title.style().refine(&self.style);
        title
    }
}

/// The muted text under a [`CardTitle`].
#[derive(IntoElement)]
pub struct CardDescription {
    description: Text,
    /// Its words, unless it has an id of its own.
    words: Option<SharedString>,
    style: StyleRefinement,
}

impl CardDescription {
    /// 14px muted text that wraps. For parts in bold or in another color use [`rich`](Self::rich).
    pub fn new(description: impl Into<SharedString>) -> Self {
        let words = description.into();
        Self {
            words: Some(words.clone()),
            ..Self::rich(text(words))
        }
    }

    /// Text with emphasized parts, from [`rich_text`]. A screen reader reads it if it has an
    /// [`id`](Text::id).
    pub fn rich(description: Text) -> Self {
        Self {
            description,
            words: None,
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for CardDescription {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CardDescription {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let description = match &self.words {
            Some(words) => self.description.id(name(words)),
            None => self.description,
        };
        let mut description = div()
            .type_px(14., 22.75)
            .text_color(cx.theme().muted_foreground)
            .child(description);
        description.style().refine(&self.style);
        description
    }
}

macro_rules! part {
    ($(#[$doc:meta])* $name:ident, $base:expr) => {
        $(#[$doc])*
        #[derive(IntoElement)]
        pub struct $name {
            children: Vec<AnyElement>,
            style: StyleRefinement,
        }

        impl $name {
            /// Starts empty; add children. Its side padding is that of the [`Card`] around it, 24px
            /// outside of one.
            #[expect(
                clippy::new_without_default,
                reason = "every component starts with `new`"
            )]
            pub fn new() -> Self {
                Self {
                    children: Vec::new(),
                    style: StyleRefinement::default(),
                }
            }
        }

        impl ParentElement for $name {
            fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
                self.children.extend(elements);
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.style
            }
        }

        impl RenderOnce for $name {
            fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
                let mut part = $base.px(inset()).children(self.children);
                part.style().refine(&self.style);
                part
            }
        }
    };
}

part!(
    /// The body of a [`Card`], in small text.
    CardContent,
    div().type_sm()
);
part!(
    /// A row at the end of a [`Card`], for its buttons.
    CardFooter,
    div().flex().items_center().gap_2()
);

#[cfg(test)]
mod tests;
