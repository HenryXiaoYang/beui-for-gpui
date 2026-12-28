//! Wallet Card.

mod accounts;
mod balance;
mod morph;
mod search;
#[cfg(test)]
mod tests;

use crate::{
    action_swap::ActionSwapText,
    button::{Button, ButtonSize, ButtonVariant},
    color::oklch,
    format::NumberFormat,
    in_sight::in_sight,
    prelude::*,
};
use beui_enhance::Transform;
use gpui::{Role, Stateful, linear_color_stop, linear_gradient};
use std::rc::Rc;

/// How far the content of the card is from the inside of its border.
const PADDING: f32 = 24.;
/// The inside of the card, until it has been measured.
const WIDTH: f32 = 318.;
const TWO_DECIMALS: NumberFormat = NumberFormat::new().decimals(2);

type OnPress = Rc<dyn Fn(&mut Window, &mut App)>;
type OnText = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type Avatar = Rc<dyn Fn() -> AnyElement>;

/// An account of a [`WalletCard`].
#[derive(Clone)]
pub struct WalletAccount {
    id: SharedString,
    name: SharedString,
    address: SharedString,
    avatar: Option<Avatar>,
}

impl WalletAccount {
    /// `address` is shown shortened and copied in full.
    pub fn new(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        address: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            address: address.into(),
            avatar: None,
        }
    }

    /// A picture of your own, 28 pixels wide. It is drawn more than once, so this takes a function:
    /// `.avatar(|| gpui::img("me.png").size_7().rounded_full())`.
    ///
    /// Without it the card draws one from the id. beUI loads that from dicebear.com, which would tell
    /// a third party about the account.
    pub fn avatar<E: IntoElement>(mut self, avatar: impl Fn() -> E + 'static) -> Self {
        self.avatar = Some(Rc::new(move || avatar().into_any_element()));
        self
    }

    fn picture(&self) -> AnyElement {
        if let Some(avatar) = &self.avatar {
            return avatar();
        }
        let seed = if self.id.is_empty() {
            &self.address
        } else {
            &self.id
        };
        let [angle, from, to] = tints(seed);
        div()
            .flex_none()
            .size_7()
            .rounded_full()
            .bg(linear_gradient(
                angle,
                linear_color_stop(oklch(0.82, 0.12, from), 0.),
                linear_color_stop(oklch(0.6, 0.17, to), 1.),
            ))
            .into_any_element()
    }
}

/// The angle and the two hues, all in degrees, of the picture for `seed`. The same ones for ever, as
/// people know their accounts by them.
fn tints(seed: &str) -> [f32; 3] {
    // FNV-1a, whose result is written down, unlike that of Rust's own hasher.
    let hash = (seed.bytes()).fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    let part = |at: u32, of: u64| (hash >> at & 0xffff) as f32 / 65536. * of as f32;
    let hue = part(0, 360);
    // Far enough apart to be two colors.
    [part(16, 360), hue, (hue + 60. + part(32, 240)) % 360.]
}

/// The two ends of an address with more than twelve characters.
fn shortened(address: &str) -> String {
    let characters: Vec<char> = address.chars().collect();
    if characters.len() <= 12 {
        return address.into();
    }
    let start: String = characters[..6].iter().collect();
    let end: String = characters[characters.len() - 4..].iter().collect();
    format!("{start}…{end}")
}

/// The card's texts, for translation.
#[derive(Clone, Debug, PartialEq)]
pub struct WalletCardLabels {
    /// Name of the bell for screen readers, "Notifications" by default.
    pub notifications: SharedString,
    /// Above the balance, "Balance" by default.
    pub balance: SharedString,
    /// Name of the eye button while the balance is hidden, for screen readers, "Show balance" by
    /// default.
    pub show_balance: SharedString,
    /// Name of the eye button while the balance shows, for screen readers, "Hide balance" by
    /// default.
    pub hide_balance: SharedString,
    /// Name of the search button and its field for screen readers, "Search" by default.
    pub search: SharedString,
    /// Shown in the empty search field, "Search" by default. [`WalletCard::search_placeholder`]
    /// replaces it.
    pub search_placeholder: SharedString,
    /// Shown when no recent search has what is typed in it, "No matches" by default.
    pub no_matches: SharedString,
    /// Shown before anything is typed when there are no recent searches, "No recent searches" by
    /// default.
    pub no_recent: SharedString,
    /// Name of the list of accounts for screen readers, "Select account" by default.
    pub select_account: SharedString,
    /// On the first button below the balance, "Send" by default.
    pub send: SharedString,
    /// On the second button below the balance, "Deposit" by default.
    pub deposit: SharedString,
    /// On the third button below the balance, "Swap" by default.
    pub swap: SharedString,
    /// On the last button below the balance, "Buy" by default.
    pub buy: SharedString,
    /// Read out after an address was copied, and the button's name for that moment, "Copied" by
    /// default.
    pub copied: SharedString,
    /// Name of the button that copies an account's address, for screen readers, "Copy address" by
    /// default.
    pub copy_address: SharedString,
}

impl Default for WalletCardLabels {
    fn default() -> Self {
        Self {
            notifications: "Notifications".into(),
            balance: "Balance".into(),
            show_balance: "Show balance".into(),
            hide_balance: "Hide balance".into(),
            search: "Search".into(),
            search_placeholder: "Search".into(),
            no_matches: "No matches".into(),
            no_recent: "No recent searches".into(),
            select_account: "Select account".into(),
            send: "Send".into(),
            deposit: "Deposit".into(),
            swap: "Swap".into(),
            buy: "Buy".into(),
            copied: "Copied".into(),
            copy_address: "Copy address".into(),
        }
    }
}

/// An overview of a wallet: a switcher for its accounts and a search, which both grow out of their
/// buttons, the balance with its last change, and buttons for what to do with it.
///
/// ```
/// # use beui::{prelude::*, wallet_card::{WalletAccount, WalletCard}};
/// # let balance = 12_480.32;
/// WalletCard::new("wallet", balance)
///     .accounts([
///         WalletAccount::new("main", "Main Wallet", "0x8f3Cb1a29e4D7c6F1B2a3E9d0C4b5A6f7D8e9C0b"),
///         WalletAccount::new("cold", "Cold Storage", "0x9F8e7D6c5B4a3E2d1C0b9A8f7E6d5C4b3A2e1F0d"),
///     ])
///     .default_change(124.5)
///     .on_send(|_, _| println!("send"));
/// ```
#[derive(IntoElement)]
pub struct WalletCard {
    id: ElementId,
    accounts: Vec<WalletAccount>,
    account: Option<SharedString>,
    default_account: Option<SharedString>,
    on_account_change: Option<OnText>,
    balance: f64,
    balance_prefix: SharedString,
    default_change: f64,
    default_balance_hidden: bool,
    on_send: Option<OnPress>,
    on_deposit: Option<OnPress>,
    on_swap: Option<OnPress>,
    on_buy: Option<OnPress>,
    search_placeholder: Option<SharedString>,
    search_recent: Vec<SharedString>,
    on_search_change: Option<OnText>,
    on_search_submit: Option<OnText>,
    has_notifications: bool,
    on_notifications: Option<OnPress>,
    labels: WalletCardLabels,
    style: StyleRefinement,
}

impl WalletCard {
    /// `balance` is shown with two decimals. When it changes, the card says by how much.
    pub fn new(id: impl Into<ElementId>, balance: f64) -> Self {
        Self {
            id: id.into(),
            accounts: Vec::new(),
            account: None,
            default_account: None,
            on_account_change: None,
            balance,
            balance_prefix: "$".into(),
            default_change: 0.,
            default_balance_hidden: false,
            on_send: None,
            on_deposit: None,
            on_swap: None,
            on_buy: None,
            search_placeholder: None,
            search_recent: Vec::new(),
            on_search_change: None,
            on_search_submit: None,
            has_notifications: false,
            on_notifications: None,
            labels: WalletCardLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// The accounts to switch between. Their ids have to be unique.
    pub fn accounts(mut self, accounts: impl IntoIterator<Item = WalletAccount>) -> Self {
        self.accounts = accounts.into_iter().collect();
        self
    }

    /// The id of the active account, for keeping it yourself. Pair it with
    /// [`on_account_change`](Self::on_account_change).
    pub fn account(mut self, id: impl Into<SharedString>) -> Self {
        self.account = Some(id.into());
        self
    }

    /// The id of the account that is active at first: the first one by default.
    pub fn default_account(mut self, id: impl Into<SharedString>) -> Self {
        self.default_account = Some(id.into());
        self
    }

    /// Called with the id of an account when it is picked.
    pub fn on_account_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_account_change = Some(Rc::new(handler));
        self
    }

    /// What goes before the balance and its change. "$" by default.
    pub fn balance_prefix(mut self, prefix: impl Into<SharedString>) -> Self {
        self.balance_prefix = prefix.into();
        self
    }

    /// The change to show until the balance changes. None by default.
    pub fn default_change(mut self, change: f64) -> Self {
        self.default_change = change;
        self
    }

    /// Starts with the balance hidden behind asterisks.
    pub fn default_balance_hidden(mut self, hidden: bool) -> Self {
        self.default_balance_hidden = hidden;
        self
    }

    /// Called when "Send" is pressed. The button is there without it too, but does nothing.
    pub fn on_send(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_send = Some(Rc::new(handler));
        self
    }

    /// Called when "Deposit" is pressed. The button is there without it too, but does nothing.
    pub fn on_deposit(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_deposit = Some(Rc::new(handler));
        self
    }

    /// Called when "Swap" is pressed. The button is there without it too, but does nothing.
    pub fn on_swap(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_swap = Some(Rc::new(handler));
        self
    }

    /// Called when "Buy" is pressed. The button is there without it too, but does nothing.
    pub fn on_buy(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_buy = Some(Rc::new(handler));
        self
    }

    /// Shown in the empty search field, in place of the one in the [`labels`](Self::labels).
    pub fn search_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.search_placeholder = Some(placeholder.into());
        self
    }

    /// Searches to offer below the search field, filtered by what is typed.
    pub fn search_recent<S: Into<SharedString>>(
        mut self,
        searches: impl IntoIterator<Item = S>,
    ) -> Self {
        self.search_recent = searches.into_iter().map(Into::into).collect();
        self
    }

    /// Called with the text as it is typed, or with a recent search that is picked.
    pub fn on_search_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_search_change = Some(Rc::new(handler));
        self
    }

    /// Called with the trimmed text on Enter, or with a recent search that is picked.
    pub fn on_search_submit(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_search_submit = Some(Rc::new(handler));
        self
    }

    /// Shows a pulsing dot on the bell.
    pub fn has_notifications(mut self, has: bool) -> Self {
        self.has_notifications = has;
        self
    }

    /// Called when the bell is pressed. The bell is there without it too, but does nothing.
    pub fn on_notifications(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_notifications = Some(Rc::new(handler));
        self
    }

    /// Replaces the card's texts, which are English by default.
    pub fn labels(mut self, labels: WalletCardLabels) -> Self {
        self.labels = labels;
        self
    }
}

/// Styles the card.
impl Styled for WalletCard {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for WalletCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let labels = self.labels;
        let mut root = div()
            .id(self.id.clone())
            .relative()
            .w_full()
            .max_w(px(320.))
            .rounded(px(32.))
            .border_1()
            .border_color(theme.border)
            .p(px(PADDING));
        root.style().refine(&self.style);
        window.with_id(self.id, |window| {
            let bounds = bounds_tracker("card", window, cx);
            let width = bounds
                .get(cx)
                .map_or(WIDTH, |bounds| bounds.size.width.into());

            let own_account = window.use_keyed_state("account", cx, |_, _| {
                let first = self.accounts.first().map(|account| account.id.clone());
                self.default_account.or(first)
            });
            let active = self.account.clone().or(own_account.read(cx).clone());
            let active = (self.accounts.iter())
                .position(|account| Some(&account.id) == active.as_ref())
                .unwrap_or(0);
            let own_account = self.account.is_none().then_some(own_account);
            let on_change = self.on_account_change;
            let select = move |id: &SharedString, window: &mut Window, cx: &mut App| {
                if let Some(own) = &own_account {
                    own.update(cx, |own, cx| {
                        *own = Some(id.clone());
                        cx.notify();
                    });
                }
                if let Some(on_change) = &on_change {
                    on_change(id, window, cx);
                }
            };

            // Without accounts there are only the round buttons.
            let row_height = if self.accounts.is_empty() { 32. } else { 40. };
            let search = search::Search {
                placeholder: self
                    .search_placeholder
                    .unwrap_or(labels.search_placeholder.clone()),
                recent: self.search_recent,
                on_change: self.on_search_change,
                on_submit: self.on_search_submit,
            };
            let search = search.render(width, row_height, &labels, window, cx);
            let accounts = accounts::switcher(
                &self.accounts,
                active,
                width,
                Rc::new(select),
                &labels,
                window,
                cx,
            );

            let on_bell = self.on_notifications;
            let bell = Button::new("notifications")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Icon)
                .aria_label(labels.notifications.clone())
                .on_click(move |_, window, cx| {
                    if let Some(on_bell) = &on_bell {
                        on_bell(window, cx);
                    }
                })
                .child(lucide::BELL.size_4());
            let bell = div()
                .relative()
                .child(bell)
                .when(self.has_notifications, |this| {
                    this.child(unread(window, cx))
                });
            let row = div()
                .h(px(row_height))
                .flex()
                .items_center()
                .justify_end()
                .child(bell);

            let hidden = window.use_keyed_state("hidden", cx, |_, _| self.default_balance_hidden);
            let is_hidden = *hidden.read(cx);
            let shown = TWO_DECIMALS.format(self.balance);
            let shown = SharedString::from(format!("{}{shown}", self.balance_prefix));
            let (key, figure) = if is_hidden {
                ("hidden".into(), "*******".into())
            } else {
                (shown.clone(), shown)
            };
            let change = balance::change(
                self.balance,
                self.default_change,
                &self.balance_prefix,
                is_hidden,
                window,
                cx,
            );
            let balance = div()
                .mt_8()
                .flex()
                .flex_col()
                .items_center()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .child(
                            div()
                                .type_xs()
                                .text_color(theme.muted_foreground)
                                .child(text(labels.balance.clone()).id("balance-label")),
                        )
                        .child(
                            eye(is_hidden, &labels, window, cx).on_click(move |_, _, cx| {
                                hidden.update(cx, |hidden, cx| {
                                    *hidden = !*hidden;
                                    cx.notify();
                                })
                            }),
                        ),
                )
                .child(
                    ActionSwapText::new("balance", key, figure)
                        .cascade()
                        .type_3xl()
                        .semibold()
                        .text_color(theme.foreground),
                )
                .child(change);

            let actions = [
                ("send", &labels.send, lucide::ARROW_UP, self.on_send),
                (
                    "deposit",
                    &labels.deposit,
                    lucide::ARROW_DOWN_TO_LINE,
                    self.on_deposit,
                ),
                ("swap", &labels.swap, lucide::REPEAT, self.on_swap),
                ("buy", &labels.buy, lucide::CREDIT_CARD, self.on_buy),
            ];
            let actions = actions
                .map(|(id, label, icon, on_press)| action(id, label, icon, on_press, window, cx));
            let actions = div()
                .mt_8()
                .flex()
                .items_start()
                .justify_between()
                .gap_2()
                .children(actions);

            let open = accounts.panel.is_some() || search.panel.is_some();
            let layers = [
                ("search-button", search.button),
                ("account-button", accounts.button),
                ("account-panel", accounts.panel),
                ("search-panel", search.panel),
            ];
            let layers = layers
                .into_iter()
                .filter_map(|(id, layer)| Some(div().id(id).cover().child(layer?)));
            let layers = div().cover().children(layers);
            root.child(bounds.probe())
                .child(row)
                .child(balance)
                .child(actions)
                .child(if open {
                    // A long list reaches the card's corners.
                    effect(layers).rounded(px(31.)).clip().into_any_element()
                } else {
                    layers.into_any_element()
                })
        })
    }
}

/// The dot on the bell, and the one that grows out of it once a second: `animate-ping`.
fn unread(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let color = cx.theme().primary;
    const GROWS: f32 = 0.75;
    let still = motion::reduced_motion(cx);
    let passed = motion::elapsed_exact("ping", (), Some(0.), window, cx);
    // A hair before the second is over is the next one, or it would wait for that again and again.
    let passed = passed.fract() as f32 % 1.;
    let grows = !still && passed < GROWS;
    let (scale, opacity) = if still {
        (1., 0.6)
    } else {
        if !grows {
            let next = motion::now(cx) + f64::from(1. - passed);
            motion::wake("next-ping", next, window, cx);
        }
        let grown = Ease(0., 0., 0.2, 1.).at((passed / GROWS).min(1.));
        (1. + grown, 0.6 * (1. - grown))
    };
    let dot = || div().absolute().size_full().rounded_full().bg(color);
    let dots = div()
        .absolute()
        .top_1p5()
        .right_1p5()
        .size_2()
        .child(
            effect(dot())
                .transform(Transform::new().scale(scale))
                .opacity(opacity),
        )
        .child(dot());
    in_sight(grows, dots)
}

/// A button without a look. beUI doesn't show where the focus is here either.
fn plain(
    id: impl Into<ElementId>,
    label: SharedString,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<gpui::Div> {
    let id = id.into();
    let focus = window.with_id(id.clone(), |window| {
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
        focus.read(cx).clone()
    });
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .track_focus(&focus.tab_stop(true))
        .cursor_pointer()
}

fn eye(
    hidden: bool,
    labels: &WalletCardLabels,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<gpui::Div> {
    let theme = *cx.theme();
    let label = if hidden {
        &labels.show_balance
    } else {
        &labels.hide_balance
    };
    let pointer = pointer("eye-pointer", window, cx);
    let color = if pointer.hovered {
        theme.foreground
    } else {
        theme.muted_foreground
    };
    let color = animated("eye-color", color, Transition::CSS, window, cx);
    let icon = if hidden { lucide::EYE_OFF } else { lucide::EYE };
    let button = plain("eye", label.clone(), window, cx);
    pointer
        .track(button)
        .aria_toggled(if hidden {
            gpui::Toggled::True
        } else {
            gpui::Toggled::False
        })
        .text_color(color)
        .child(icon.size_3p5())
}

fn action(
    id: &'static str,
    label: &SharedString,
    icon: Icon,
    on_press: Option<OnPress>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    window.with_id(id, |window| {
        let pointer = pointer("pointer", window, cx);
        let pressed = pointer.pressed && !motion::reduced_motion(cx);
        let scale = if pressed { 0.94 } else { 1. };
        let scale = animated("press", scale, motion::SPRING_PRESS, window, cx);
        let face = div()
            .flex()
            .flex_col()
            .items_center()
            .gap_2()
            .child(
                div()
                    .flex()
                    .size_12()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(theme.muted)
                    .text_color(theme.foreground)
                    .child(icon.size_5()),
            )
            .child(
                div()
                    .type_xs()
                    .medium()
                    .text_color(theme.muted_foreground)
                    .child(text(label.clone()).nowrap()),
            );
        pointer
            .track(plain(id, label.clone(), window, cx))
            .flex_1()
            .on_click(move |_, window, cx| {
                if let Some(on_press) = &on_press {
                    on_press(window, cx);
                }
            })
            .child(effect(face).transform(Transform::new().scale(scale)))
    })
}
