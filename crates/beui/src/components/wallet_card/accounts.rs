//! The switcher between accounts.

use super::{
    OnText, PADDING, WalletAccount, WalletCardLabels,
    morph::{Face, Rect, entering, travel},
    plain, shortened,
};
use crate::{
    action_swap::{ActionSwapIcon, SwapContent},
    aria::announcement,
    modal::{inert, trap_focus},
    overlay::overlay,
    palette,
    prelude::*,
};
use gpui::{ClipboardItem, Role, Task, accesskit::HasPopup};
use std::time::Duration;

/// How long after opening the rows take the pointer, so that the panel doesn't light one up as it
/// comes out under it.
const ARMED: f32 = 0.28;
const COPIED: Duration = Duration::from_millis(1400);
/// The height of the button, and of the row that it becomes in the panel.
const HEAD: f32 = 40.;
/// The two buttons on the right with the gap between them, which a long name leaves free. In beUI it
/// goes over them.
const ICONS: f32 = 68.;

/// What goes over the card.
pub(super) struct Layers {
    pub button: Option<AnyElement>,
    /// While it is there, or on its way.
    pub panel: Option<AnyElement>,
}

pub(super) fn switcher(
    accounts: &[WalletAccount],
    active: usize,
    card: f32,
    select: OnText,
    labels: &WalletCardLabels,
    window: &mut Window,
    cx: &mut App,
) -> Layers {
    if accounts.is_empty() {
        return Layers {
            button: None,
            panel: None,
        };
    }
    let theme = *cx.theme();
    window.with_id("accounts", |window| {
        let state = window.use_keyed_state("open", cx, |_, _| false);
        let open = *state.read(cx);
        let trap = trap_focus(open, window, cx);
        let set_open = move |open: bool, cx: &mut App| {
            state.update(cx, |state, cx| {
                *state = open;
                cx.notify();
            })
        };
        let account = accounts.get(active);

        let button_bounds = bounds_tracker("button-bounds", window, cx);
        let panel_bounds = bounds_tracker("panel-bounds", window, cx);
        let button_width = button_bounds
            .get(cx)
            .map_or(0., |bounds| bounds.size.width.into());
        let height = panel_bounds.get(cx).map(|bounds| bounds.size.height.into());
        let left = PADDING - 8.;
        let button_rect: Rect = [left, PADDING, button_width, HEAD];
        let panel_rect: Rect = [left, PADDING, card - 2. * left, height.unwrap_or(HEAD)];
        let surface = travel(
            open,
            (button_rect, 20.),
            (panel_rect, 24.),
            height.filter(|_| open),
            window,
            cx,
        );

        let button_shown = surface.button > 0. || !open;
        let name = |account: Option<&WalletAccount>, shown: bool| {
            let name = account.map(|account| account.name.clone());
            let line = text(name.unwrap_or_default()).truncate();
            let label = div().min_w_0().type_sm().medium().child(line);
            label
                .text_color(theme.foreground)
                .when(!shown, |this| this.invisible())
        };
        // Stretched or not, both halves are laid out alike.
        let head = |account: Option<&WalletAccount>, stretched: bool| {
            div()
                .flex()
                .h(px(HEAD))
                .items_center()
                .gap_2()
                .px_2()
                .children(account.map(|account| {
                    let picture = div().flex_none().child(account.picture());
                    picture.when(!stretched, |this| this.invisible())
                }))
        };
        let chevron = lucide::CHEVRON_DOWN
            .size_4()
            .text_color(theme.muted_foreground);
        let label = account.map_or(&labels.select_account, |account| &account.name);
        // Also while it isn't shown, so that focus can come back to it.
        let hit = plain("button", label.clone(), window, cx);
        let button = button_shown.then(|| {
            // In here, as nothing tells it that the pointer has left while there is no button.
            let hover = pointer("hover", window, cx);
            let lit = if hover.hovered && !open { 0.6 } else { 0. };
            let lit = animated("lit", alpha(theme.muted, lit), Transition::CSS, window, cx);
            let open_it = set_open.clone();
            let face = Face {
                rect: button_rect,
                opacity: surface.button,
                background: lit,
                border: None,
                stretched: head(account, true).into_any_element(),
                apart: head(account, false)
                    .child(name(account, true))
                    .child(chevron)
                    .into_any_element(),
                leaving: open,
            };
            let hit = hit
                .aria_expanded(false)
                .aria(|node| node.set_has_popup(HasPopup::Listbox))
                .absolute()
                .left(px(left))
                .top(px(PADDING))
                .h(px(HEAD))
                .max_w(px(card - 2. * PADDING - ICONS))
                .child(button_bounds.probe())
                // Gives it its size, which the drawing over it takes.
                .child(
                    head(account, false)
                        .child(name(account, false))
                        .child(div().flex_none().size_4()),
                )
                .on_click(move |_, _, cx| open_it(true, cx));
            let button = div()
                .cover()
                .child(face.draw(&surface))
                .child(hover.track(hit));
            inert(button, open).into_any_element()
        });

        let panel_shown = open || (!surface.still && surface.panel > 0.);
        let panel = panel_shown.then(|| {
            let armed = motion::elapsed("armed", open, Some(ARMED), window, cx) >= ARMED
                || motion::reduced_motion(cx);
            let turn = if motion::reduced_motion(cx) {
                Transition::NONE
            } else {
                motion::spring_morph()
            };
            let turn = animated_from("turn", 0., 180., turn, window, cx);
            // On its way out it stays as it was before another one was picked.
            let kept = window.use_keyed_state("kept", cx, |_, _| active);
            if open {
                kept.update(cx, |kept, _| *kept = active);
            }
            let active = *kept.read(cx);
            let account = accounts.get(active);
            let rows: Vec<_> = accounts
                .iter()
                .enumerate()
                .map(|(at, account)| {
                    let (select, set_open) = (select.clone(), set_open.clone());
                    let id = account.id.clone();
                    window.with_id(("account", at), |window| {
                        let row = row(account, at, at == active, armed, labels, window, cx)
                            .on_click(move |_, window, cx| {
                                select(&id, window, cx);
                                set_open(false, cx);
                            });
                        entering(row, at, window, cx)
                    })
                })
                .collect();
            let label = account.map_or(&labels.select_account, |account| &account.name);
            let close = set_open.clone();
            let head_button = plain("head", label.clone(), window, cx)
                .aria_expanded(true)
                .aria(|node| node.set_has_popup(HasPopup::Listbox))
                .on_click(move |_, _, cx| close(false, cx))
                .child(head(account, true).h(px(HEAD)));
            let list = div()
                .id("list")
                .max_h(px(256.))
                .overflow_y_scroll()
                .p_2()
                .child(inert(div().children(rows), !armed));
            let content = div()
                .id("panel")
                .track_focus(&trap)
                .role(Role::ListBox)
                .aria_label(labels.select_account.clone())
                .occlude()
                .relative()
                .border_1()
                .border_color(gpui::transparent_black())
                .child(div().absolute().inset(px(-1.)).child(panel_bounds.probe()))
                .child(head_button)
                .child(list);
            let apart = div().p(px(1.)).child(
                head(account, false)
                    .child(name(account, true).flex_1())
                    .child(chevron_turned(turn, cx)),
            );
            let face = Face {
                rect: panel_rect,
                opacity: surface.panel,
                background: theme.background,
                border: Some(alpha(theme.border, 0.3)),
                stretched: content.into_any_element(),
                apart: inert(apart, true).into_any_element(),
                leaving: !open,
            };
            let layer = open.then(|| {
                overlay("layer", gpui::Empty)
                    .panel(&panel_bounds)
                    .on_dismiss(move |_, _, cx| set_open(false, cx))
            });
            let panel = inert(face.draw(&surface), !open);
            div()
                .cover()
                .child(panel)
                .children(layer)
                .into_any_element()
        });
        Layers { button, panel }
    })
}

fn chevron_turned(degrees: f32, cx: &App) -> impl IntoElement + use<> {
    lucide::CHEVRON_DOWN
        .size_4()
        .text_color(cx.theme().muted_foreground)
        .rotate(degrees)
}

fn row(
    account: &WalletAccount,
    at: usize,
    selected: bool,
    armed: bool,
    labels: &WalletCardLabels,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Stateful<gpui::Div> {
    let theme = *cx.theme();
    let pointer = pointer("pointer", window, cx);
    let lit = selected || armed && pointer.hovered;
    let (background, color) = if lit {
        (theme.muted, theme.foreground)
    } else {
        (alpha(theme.muted, 0.), theme.muted_foreground)
    };
    let background = animated("background", background, Transition::CSS, window, cx);
    let color = animated("color", color, Transition::CSS, window, cx);
    let copy = copy_button(&account.address, labels, window, cx);
    pointer
        .track(plain(("row", at), account.name.clone(), window, cx))
        .role(Role::ListBoxOption)
        .aria_description(shortened(&account.address))
        .aria_selected(selected)
        .flex()
        .items_center()
        .rounded_full()
        .bg(background)
        .pr_2()
        .type_sm()
        .text_color(color)
        .child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap_2p5()
                .px_2()
                .py_2()
                .child(div().flex_none().child(account.picture()))
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_w_0()
                        .flex_col()
                        .child(div().medium().child(text(account.name.clone()).truncate()))
                        .child(
                            div()
                                .type_xs()
                                .text_color(theme.muted_foreground)
                                .child(text(shortened(&account.address)).truncate()),
                        ),
                )
                .when(selected, |this| {
                    this.child(lucide::CHECK.size_4().text_color(theme.foreground))
                }),
        )
        .child(copy)
}

fn copy_button(
    address: &SharedString,
    labels: &WalletCardLabels,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    // While it is there, the address has just been copied.
    let copied = window.use_keyed_state("copied", cx, |_, _| None::<Task<()>>);
    let done = copied.read(cx).is_some();
    let pointer = pointer("copy-pointer", window, cx);
    let (background, color) = if pointer.hovered {
        (theme.muted, theme.foreground)
    } else {
        (alpha(theme.muted, 0.), theme.muted_foreground)
    };
    let background = animated("copy-background", background, Transition::CSS, window, cx);
    let color = animated("copy-color", color, Transition::CSS, window, cx);
    let (key, label) = if done {
        ("check", &labels.copied)
    } else {
        ("copy", &labels.copy_address)
    };
    let icon = SwapContent::new(move |_, _| {
        if done {
            lucide::CHECK.size_3p5().text_color(palette::EMERALD_500)
        } else {
            lucide::COPY.size_3p5()
        }
    });
    let address = address.clone();
    pointer
        .track(plain("copy", label.clone(), window, cx))
        .flex()
        .flex_none()
        .size_7()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(background)
        .text_color(color)
        .child(ActionSwapIcon::new("icon", key, icon).cascade().size_3p5())
        .when(done, |this| {
            this.child(announcement("announcement", labels.copied.clone()))
        })
        .on_click(move |_, _, cx| {
            // The row is not picked.
            cx.stop_propagation();
            cx.write_to_clipboard(ClipboardItem::new_string(address.to_string()));
            copied.update(cx, |copied, cx| {
                *copied = Some(cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(COPIED).await;
                    this.update(cx, |copied, cx| {
                        *copied = None;
                        cx.notify();
                    })
                    .ok();
                }));
                cx.notify();
            });
        })
}
