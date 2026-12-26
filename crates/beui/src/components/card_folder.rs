//! A card in a purse pocket.

use crate::{
    Transform,
    interaction::focus_visible,
    number::{DigitSwap, DigitSwapDirection},
    prelude::*,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{
    AbsoluteLength, CursorStyle, DefiniteLength, FocusHandle, Length, Role, Toggled, relative,
};
use std::{f32::consts::PI, rc::Rc};

/// What a [`CardFolder`] says, for translation. `{title}`, `{last_four}` and `{expiry}` stand for
/// those of the card.
#[derive(Clone, Debug, PartialEq)]
pub struct CardFolderLabels {
    /// Name of the folder for screen readers while the card is in it, "Open {title}, card ending in
    /// {last_four}, expires {expiry}" by default. [`CardFolder::aria_label`] wins over it.
    pub open: SharedString,
    /// Name of the folder for screen readers while the card is out, "Close {title}, card ending in
    /// {last_four}, expires {expiry}" by default.
    pub close: SharedString,
    /// Name of the eye button for screen readers while the number is hidden, "Show card details" by
    /// default.
    pub show_details: SharedString,
    /// Name of the eye button for screen readers while the number shows, "Hide card details" by
    /// default.
    pub hide_details: SharedString,
    /// Heading of the expiry date on the pocket, "Expiry" by default. It is written in capitals.
    pub expiry: SharedString,
    /// Heading of the security code on the pocket, "CVV" by default. It is written in capitals.
    pub cvv: SharedString,
    /// Names the actions button. "Open actions for {title}" by default.
    pub actions: SharedString,
}

impl Default for CardFolderLabels {
    fn default() -> Self {
        Self {
            open: "Open {title}, card ending in {last_four}, expires {expiry}".into(),
            close: "Close {title}, card ending in {last_four}, expires {expiry}".into(),
            show_details: "Show card details".into(),
            hide_details: "Hide card details".into(),
            expiry: "Expiry".into(),
            cvv: "CVV".into(),
            actions: "Open actions for {title}".into(),
        }
    }
}

type OnChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type OnClick = Rc<dyn Fn(&mut Window, &mut App)>;

/// A payment card tucked into a stitched pocket. A press folds the pocket away and brings the card
/// forward, and another puts it back. The eye on the pocket shows the card's number and code.
///
/// It is 384px wide, and as high as a card is. Give it another width, not another height.
///
/// ```
/// # use beui::{card_folder::CardFolder, prelude::*};
/// CardFolder::new("card", "Travel card")
///     .card_number("4242 4242 4242 0806")
///     .expiry("08/29")
///     .cvv("123")
///     .card(div().size_full().bg(rgb(0x202120)));
/// ```
#[derive(IntoElement)]
pub struct CardFolder {
    id: ElementId,
    title: SharedString,
    card_number: SharedString,
    expiry: SharedString,
    cvv: SharedString,
    card: Option<AnyElement>,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OnChange>,
    details_visible: Option<bool>,
    default_details_visible: bool,
    on_details_visible_change: Option<OnChange>,
    on_click: Option<OnClick>,
    on_action: Option<OnClick>,
    aria_label: Option<SharedString>,
    action_label: Option<SharedString>,
    disabled: bool,
    labels: CardFolderLabels,
    style: StyleRefinement,
}

impl CardFolder {
    /// The title is on the front of the pocket.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            card_number: SharedString::default(),
            expiry: SharedString::default(),
            cvv: SharedString::default(),
            card: None,
            open: None,
            default_open: false,
            on_open_change: None,
            details_visible: None,
            default_details_visible: false,
            on_details_visible_change: None,
            on_click: None,
            on_action: None,
            aria_label: None,
            action_label: None,
            disabled: false,
            labels: CardFolderLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// The whole number, of which only the last four digits show until it is revealed. All but the
    /// digits is left out.
    pub fn card_number(mut self, number: impl Into<SharedString>) -> Self {
        self.card_number = number.into();
        self
    }

    /// The expiry date as text, such as `"08/29"`.
    pub fn expiry(mut self, expiry: impl Into<SharedString>) -> Self {
        self.expiry = expiry.into();
        self
    }

    /// The security code, hidden until it is revealed.
    pub fn cvv(mut self, cvv: impl Into<SharedString>) -> Self {
        self.cvv = cvv.into();
        self
    }

    /// The face of the card, which fills it.
    pub fn card(mut self, card: impl IntoElement) -> Self {
        self.card = Some(card.into_any_element());
        self
    }

    /// Makes it controlled: the card is out exactly while this is `true`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether the card is out at first.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Called when the card comes out or goes back, or should when controlled.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Makes the details controlled: number and code show exactly while this is `true`.
    pub fn details_visible(mut self, visible: bool) -> Self {
        self.details_visible = Some(visible);
        self
    }

    /// Whether number and code show at first.
    pub fn default_details_visible(mut self, visible: bool) -> Self {
        self.default_details_visible = visible;
        self
    }

    /// Called when number and code are shown or hidden, or should be when controlled.
    pub fn on_details_visible_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_details_visible_change = Some(Rc::new(handler));
        self
    }

    /// Called after a press on the folder has brought the card out or put it back.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Adds a button for further actions to the top right corner. It is light, for a dark card.
    pub fn on_action(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_action = Some(Rc::new(handler));
        self
    }

    /// Names the folder, in place of a description of the card.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Names the actions button.
    pub fn action_label(mut self, label: impl Into<SharedString>) -> Self {
        self.action_label = Some(label.into());
        self
    }

    /// Dims it and stops the folder, the eye and the actions button from being pressed or reached
    /// with Tab. Code can still open it with [`open`](Self::open).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Replaces all texts.
    pub fn labels(mut self, labels: CardFolderLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for CardFolder {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The numbers of a card as they show.
#[derive(Debug, PartialEq)]
struct Digits {
    last_four: String,
    number: String,
    cvv: String,
}

impl Digits {
    fn new(number: &str, cvv: &str, visible: bool) -> Self {
        let digits: Vec<char> = number.chars().filter(char::is_ascii_digit).collect();
        let last = &digits[digits.len().saturating_sub(4)..];
        let last_four: String = std::iter::repeat_n('•', 4 - last.len())
            .chain(last.iter().copied())
            .collect();
        let groups: Vec<String> = digits.chunks(4).map(|four| four.iter().collect()).collect();
        let number = match visible {
            true if groups.is_empty() => last_four.clone(),
            true => groups.join(" "),
            false => format!("•••• •••• •••• {last_four}"),
        };
        let cvv = match visible {
            true => cvv.to_string(),
            false => "•".repeat(cvv.chars().count().max(3)),
        };
        Self {
            last_four,
            number,
            cvv,
        }
    }
}

const WIDTH: f32 = 384.;
/// Width by height, of the whole and of the card.
const RATIO: f32 = 1029. / 592.;
const CARD_RATIO: f32 = 1.586;
/// How far away the viewer is from the pocket's front as that tips over.
const PERSPECTIVE: f32 = 1200.;

const FOLD: Transition = Transition::tween(0.28, Ease::IN_OUT);
/// The pocket fades when there should be less movement.
const FADE: Transition = Transition::tween(0.16, Ease::OUT);
const SWAP_REDUCED: Transition = Transition::tween(0.12, Ease::CSS_OUT);

/// Where everything is at one moment.
struct Fold {
    /// From 0, in the pocket, to 1.
    progress: f32,
    opacity: f32,
}

impl Fold {
    fn new(open: bool, reduce: bool, window: &mut Window, cx: &mut App) -> Self {
        let target = if open { 1. } else { 0. };
        if reduce {
            let shown = animated("faded", 1. - target, FADE, window, cx);
            return Self {
                progress: 0.,
                opacity: shown,
            };
        }
        let progress = animated("fold", target, FOLD, window, cx);
        Self {
            progress,
            opacity: ((1. - progress) / 0.24).min(1.),
        }
    }

    /// The card comes up and goes back down on the way, so it ends where it started.
    fn card(&self, height: f32) -> Transform {
        let lift = (PI * self.progress).sin();
        Transform::new()
            .translate(0., -0.08 * lift * height)
            .scale(1. + 0.01 * lift)
    }

    fn back(&self, height: f32) -> Transform {
        Transform::new()
            .translate(0., 0.18 * self.progress * height)
            .scale_xy(1., 1. - 0.82 * self.progress)
    }

    /// `height` is that of the front, which is half of the whole. The viewer looks at the middle of
    /// the whole, where the front begins.
    fn front(&self, height: f32) -> Transform {
        Transform::new()
            .translate(0., -height)
            .perspective(PERSPECTIVE)
            .translate(0., height)
            .translate(0., 0.18 * self.progress * height)
            .rotate_x(-72. * self.progress)
    }
}

/// A handle that stays with the element, and is skipped by Tab when `enabled` is off.
fn focus_handle(id: &'static str, enabled: bool, window: &mut Window, cx: &mut App) -> FocusHandle {
    let focus = window.use_keyed_state(id, cx, |_, cx| cx.focus_handle());
    focus.read(cx).clone().tab_index(0).tab_stop(enabled)
}

/// How much smaller a control is while it is held.
fn held(id: &'static str, pressed: bool, window: &mut Window, cx: &mut App) -> Transform {
    let pressed = pressed && !motion::reduced_motion(cx);
    let scale = if pressed { 0.96 } else { 1. };
    Transform::new().scale(animated(id, scale, motion::SPRING_PRESS, window, cx))
}

impl RenderOnce for CardFolder {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let (default_open, default_details) = (self.default_open, self.default_details_visible);
            let own_open = window.use_keyed_state("open", cx, |_, _| default_open);
            let own_details = window.use_keyed_state("details", cx, |_, _| default_details);
            let open = self.open.unwrap_or(*own_open.read(cx));
            let details = self.details_visible.unwrap_or(*own_details.read(cx));
            let own_open = self.open.is_none().then_some(own_open);
            let own_details = self.details_visible.is_none().then_some(own_details);

            // Proportions need the size. In the first frame it is only known if it is in pixels.
            let bounds = bounds_tracker("bounds", window, cx);
            let given = match self.style.size.width {
                Some(Length::Definite(DefiniteLength::Absolute(AbsoluteLength::Pixels(width)))) => {
                    width.into()
                }
                _ => WIDTH,
            };
            let width = bounds
                .get(cx)
                .map_or(given, |bounds| bounds.size.width.into());
            let height = width / RATIO;
            let fold = Fold::new(open, motion::reduced_motion(cx), window, cx);
            let digits = Digits::new(&self.card_number, &self.cvv, details);

            let set = |own: Option<gpui::Entity<bool>>, on_change: Option<OnChange>, to: bool| {
                move |window: &mut Window, cx: &mut App| {
                    if let Some(own) = &own {
                        own.update(cx, |own, cx| {
                            *own = to;
                            cx.notify();
                        });
                    }
                    if let Some(on_change) = &on_change {
                        on_change(to, window, cx);
                    }
                }
            };
            let toggle = set(own_open, self.on_open_change.take(), !open);
            let toggle_details = set(own_details, self.on_details_visible_change.take(), !details);

            let folder = self.folder(open, &digits, &fold, (width, height), toggle, window, cx);
            let action = self.action(open, window, cx);
            // Nobody reads what is written on it while it is folded away.
            let front = (fold.opacity > 0.).then(|| {
                let front = div()
                    .id("front")
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .h(px(height / 2.))
                    .child(pocket().cover())
                    .child(self.front(open, details, digits, toggle_details, window, cx));
                effect(front)
                    .transform(fold.front(height / 2.))
                    .origin(0.5, 1.)
                    .opacity(fold.opacity)
            });

            let mut root = div()
                .id(id)
                .relative()
                .flex_none()
                .w(px(WIDTH))
                .max_w_full()
                .aspect_ratio(RATIO)
                .font_family(crate::font::SANS);
            root.style().refine(&self.style);
            root.child(bounds.probe())
                .child(folder)
                .children(action)
                .children(front)
        })
    }
}

impl CardFolder {
    /// The card and the back of the pocket, which take the press.
    #[expect(clippy::too_many_arguments, reason = "all are parts of one render")]
    fn folder(
        &mut self,
        open: bool,
        digits: &Digits,
        fold: &Fold,
        (width, height): (f32, f32),
        toggle: impl Fn(&mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let labels = &self.labels;
        let label = self.aria_label.take().unwrap_or_else(|| {
            let label = if open { &labels.close } else { &labels.open };
            label
                .replace("{title}", &self.title)
                .replace("{last_four}", &digits.last_four)
                .replace("{expiry}", &self.expiry)
                .into()
        });
        let line = alpha(theme.foreground, 0.1);
        let back = div()
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .top(relative(0.1))
            .child(
                effect(
                    div()
                        .size_full()
                        .rounded(px(16.))
                        .border_1()
                        .border_color(line)
                        .bg(theme.background),
                )
                .transform(fold.back(height * 0.9))
                .origin(0.5, 1.)
                .opacity(fold.opacity),
            );
        let card_width = width * (1. - 2. * 0.047);
        let card_height = card_width / CARD_RATIO;
        let face = div().size_full().children(self.card.take());
        let card = div()
            .absolute()
            .top_0()
            .left(relative(0.047))
            .w(px(card_width))
            .h(px(card_height))
            .child(
                effect(
                    div()
                        .size_full()
                        .rounded(px(12.))
                        .border_1()
                        .border_color(line)
                        .bg(theme.background)
                        .child(effect(face).rounded(px(11.)).clip()),
                )
                .transform(fold.card(card_height))
                .origin(0.5, 1.),
            );
        let enabled = !self.disabled;
        let on_click = self.on_click.clone();
        window.with_id("folder", |window| {
            let pointer = pointer("pointer", window, cx);
            let press = held("press", pointer.pressed && enabled, window, cx);
            let focus = focus_handle("focus", enabled, window, cx);
            let ringed = focus_visible("ring", &focus, window, cx) && enabled;
            let folder = div()
                .id("folder")
                .cover()
                .rounded(px(16.))
                .role(Role::Button)
                .aria_label(label)
                .aria_expanded(open)
                .cursor(match enabled {
                    true => CursorStyle::PointingHand,
                    false => CursorStyle::OperationNotAllowed,
                })
                .track_focus(&focus)
                .when(ringed, |this| {
                    let rings = [ring(4., theme.background), ring(6., theme.ring)];
                    this.child(box_shadow(px(16.), rings))
                })
                .child(back)
                .child(card)
                .when(enabled, |this| {
                    this.on_click(move |_, window, cx| {
                        toggle(window, cx);
                        if let Some(on_click) = &on_click {
                            on_click(window, cx);
                        }
                    })
                })
                .when(!enabled, |this| this.aria(|node| node.set_disabled()));
            let folder = effect(pointer.track(folder))
                .transform(press)
                .opacity(if enabled { 1. } else { 0.5 });
            div().cover().child(folder).into_any_element()
        })
    }

    fn action(&mut self, open: bool, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        let on_action = self.on_action.take()?;
        let label = self.action_label.take().unwrap_or_else(|| {
            let label = self.labels.actions.replace("{title}", &self.title);
            label.into()
        });
        let reduce = motion::reduced_motion(cx);
        let enabled = !self.disabled;
        let y = if open && !reduce { -14. } else { 0. };
        let spring = match reduce {
            true => Transition::NONE,
            false => motion::SPRING_LAYOUT,
        };
        window.with_id("action", |window| {
            let y = animated("y", y, spring, window, cx);
            let button = Round {
                id: "action",
                label,
                size: 40.,
                colors: (alpha(gpui::white(), 0.65), gpui::white()),
                hover: alpha(gpui::white(), 0.1),
                ring: ring(2., gpui::white()),
                // It takes the whole button's transition, which is that of its way up.
                spring: motion::SPRING_LAYOUT,
                enabled,
                toggled: None,
            };
            let icon = lucide::ELLIPSIS_VERTICAL.size_4().into_any_element();
            let button = button.build(icon, move |window, cx| on_action(window, cx), window, cx);
            let button = effect(button).opacity(if enabled { 1. } else { 0.5 });
            Some(
                div()
                    .absolute()
                    .right(relative(0.026))
                    .top(relative(0.1))
                    .mt(px(y - 20.))
                    .child(button)
                    .into_any_element(),
            )
        })
    }

    /// What is written on the pocket.
    fn front(
        &self,
        open: bool,
        details: bool,
        digits: Digits,
        toggle_details: impl Fn(&mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::Div {
        let theme = *cx.theme();
        let direction = match details {
            true => DigitSwapDirection::Up,
            false => DigitSwapDirection::Down,
        };
        let key = if details { "revealed" } else { "masked" };
        let labels = &self.labels;
        let label = match details {
            true => &labels.hide_details,
            false => &labels.show_details,
        };
        let enabled = !self.disabled && !open;
        let eye = window.with_id("eye", |window| {
            let button = Round {
                id: "eye",
                label: label.clone(),
                size: 36.,
                colors: (theme.muted_foreground, theme.foreground),
                hover: gpui::transparent_black(),
                ring: ring(2., theme.ring).inset(),
                spring: motion::SPRING_PRESS,
                enabled,
                toggled: Some(details.into()),
            };
            let icon = eye(details, window, cx);
            // The pocket fades with everything on it, and is not itself half gone when disabled.
            let button = button.build(icon, toggle_details, window, cx);
            effect(button).opacity(if self.disabled { 0.5 } else { 1. })
        });
        let field = |name: &SharedString, value: AnyElement| {
            div()
                .flex()
                .flex_col()
                .gap_0p5()
                .child(
                    div()
                        .type_px(11., 11.)
                        .medium()
                        .text_color(alpha(theme.muted_foreground, 0.65))
                        .child(text(name.to_uppercase()).tracking(0.12).nowrap()),
                )
                .child(
                    div()
                        .type_xs()
                        .medium()
                        .text_color(theme.foreground)
                        .child(value),
                )
        };
        let expiry = text(self.expiry.clone()).tabular().nowrap();
        let cvv = DigitSwap::new("cvv", digits.cvv)
            .animation_key(key)
            .direction(direction)
            .type_xs()
            .medium()
            .text_color(theme.foreground);
        let number = DigitSwap::new("number", digits.number)
            .animation_key(key)
            .direction(direction)
            .glyph_color(match details {
                true => theme.foreground,
                false => theme.muted_foreground,
            })
            .suffix_color(4, theme.foreground)
            .tracking(0.08)
            .mono()
            .type_xs();
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(relative(0.05))
            .right(relative(0.05))
            .flex()
            .flex_col()
            .justify_between()
            .py_3()
            .child(
                div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .pr_2()
                    .child(eye)
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_end()
                            .gap_3p5()
                            .pt_1()
                            .child(field(&labels.expiry, expiry.into_any_element()))
                            .child(field(&labels.cvv, cvv.into_any_element())),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .gap_4()
                    .child(
                        div()
                            .min_w_0()
                            .type_px(18., 22.5)
                            .medium()
                            .text_color(theme.foreground)
                            .child(text(self.title.clone()).truncate()),
                    )
                    // On the title's baseline. In full, unlike in beUI, which cuts off its last digits
                    // next to a long title.
                    .child(div().flex_none().mb(px(2.5)).child(number)),
            )
    }
}

/// The eye, or the crossed one, and the other one while it leaves.
fn eye(details: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let reduce = motion::reduced_motion(cx);
    let transition = match reduce {
        true => SWAP_REDUCED,
        false => Transition::spring_for(0.3, 0.),
    };
    let icons = motion::presence_list("icons", &[details], transition, transition, window, cx);
    let icons = icons.into_iter().map(|icon| {
        let shown = match icon.initial && icon.presence.open {
            true => 1.,
            false => icon.presence.progress,
        };
        let look = if icon.key {
            lucide::EYE_OFF
        } else {
            lucide::EYE
        };
        let look = effect(look.size_4()).opacity(shown);
        div().cover().child(match reduce {
            true => look,
            false => look
                .transform(Transform::new().scale(0.25 + 0.75 * shown))
                .blur(4. * (1. - shown).max(0.)),
        })
    });
    let icons: Vec<_> = icons.collect();
    div().relative().size_4().children(icons).into_any_element()
}

/// A round button with an icon.
struct Round {
    id: &'static str,
    label: SharedString,
    size: f32,
    /// At rest and under the pointer.
    colors: (Hsla, Hsla),
    /// The background under the pointer.
    hover: Hsla,
    ring: crate::shadow::Shadow,
    spring: Transition,
    enabled: bool,
    /// For a button that turns something on and off.
    toggled: Option<Toggled>,
}

impl Round {
    fn build(
        self,
        icon: AnyElement,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> crate::Effect {
        let pointer = pointer("pointer", window, cx);
        let hovered = pointer.hovered && self.enabled;
        let (color, background) = match hovered {
            true => (self.colors.1, self.hover),
            false => (self.colors.0, gpui::transparent_black()),
        };
        let color = animated("color", color, Transition::CSS, window, cx);
        let background = animated("background", background, Transition::CSS, window, cx);
        let pressed = pointer.pressed && self.enabled && !motion::reduced_motion(cx);
        let scale = if pressed { 0.96 } else { 1. };
        let scale = animated("press", scale, self.spring, window, cx);
        let focus = focus_handle("focus", self.enabled, window, cx);
        let ringed = focus_visible("ring", &focus, window, cx) && self.enabled;
        let button = div()
            .id(self.id)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(self.size))
            .rounded_full()
            .bg(background)
            .text_color(color)
            .role(Role::Button)
            .aria_label(self.label)
            .when_some(self.toggled, |this, toggled| this.aria_toggled(toggled))
            .when(!self.enabled, |this| this.aria(|node| node.set_disabled()))
            .track_focus(&focus)
            .when(ringed, |this| {
                this.child(box_shadow(px(self.size / 2.), [self.ring]))
            })
            .child(icon)
            .when(self.enabled, |this| {
                this.cursor(CursorStyle::PointingHand)
                    // The folder is below.
                    .occlude()
                    .on_click(move |_, window, cx| on_click(window, cx))
            });
        effect(pointer.track(button)).transform(Transform::new().scale(scale))
    }
}

/// The front of the pocket: its outline and the seam in it. beUI draws them 384 by 110 and
/// stretches that, but not the lines.
fn pocket() -> gpui::Canvas<()> {
    drawing(|bounds, window, cx| {
        let theme = *cx.theme();
        let (x, y) = (
            f32::from(bounds.size.width) / 384.,
            f32::from(bounds.size.height) / 110.,
        );
        let at = Placement::at(bounds.origin, 1.);
        let edge = outline(&EDGE, x, y);
        edge.fill(at, theme.background, window);
        edge.stroke(Stroke::new(1.), at, alpha(theme.foreground, 0.12), window);
        outline(&SEAM, x, y).stroke(
            Stroke::round(1.).dash(5., 5., 0.),
            at,
            alpha(theme.foreground, 0.22),
            window,
        );
    })
}

/// A closed outline: where it starts, and its curves, of which straight ones have three equal
/// points.
type Outline = ([f32; 2], [[[f32; 2]; 3]; 14]);

const fn line(to: [f32; 2]) -> [[f32; 2]; 3] {
    [to; 3]
}

const EDGE: Outline = (
    [0., 17.],
    [
        [[15., 7.], [31., 4.], [49., 4.]],
        line([87., 4.]),
        [[110., 4.], [126., 17.], [144., 32.]],
        line([158., 44.]),
        [[176., 59.], [206., 59.], [225., 43.]],
        line([240., 30.]),
        [[257., 16.], [271., 4.], [295., 4.]],
        line([335., 4.]),
        [[354., 4.], [370., 8.], [384., 18.]],
        line([384., 94.]),
        [[384., 103.], [377., 110.], [368., 110.]],
        line([16., 110.]),
        [[7., 110.], [0., 103.], [0., 94.]],
        line([0., 17.]),
    ],
);

const SEAM: Outline = (
    [10., 21.],
    [
        [[22., 13.], [35., 11.], [51., 11.]],
        line([85., 11.]),
        [[105., 11.], [120., 23.], [137., 37.]],
        line([153., 50.]),
        [[175., 68.], [208., 68.], [231., 49.]],
        line([246., 36.]),
        [[262., 23.], [275., 11.], [297., 11.]],
        line([333., 11.]),
        [[350., 11.], [363., 14.], [374., 22.]],
        line([374., 89.]),
        [[374., 97.], [369., 101.], [360., 101.]],
        line([24., 101.]),
        [[15., 101.], [10., 96.], [10., 89.]],
        line([10., 21.]),
    ],
);

fn outline((start, curves): &Outline, x: f32, y: f32) -> SvgPath {
    let at = |point: [f32; 2]| [point[0] * x, point[1] * y];
    let [left, top] = at(*start);
    let mut path = SvgPath::builder().move_to(left, top);
    for [a, b, to] in curves {
        path = if a == to {
            let [x, y] = at(*to);
            path.line_to(x, y)
        } else {
            path.cubic_to(at(*a), at(*b), at(*to))
        };
    }
    path.close().build()
}

#[cfg(test)]
mod tests;
