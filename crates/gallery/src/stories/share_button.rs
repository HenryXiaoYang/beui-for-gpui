use crate::autoplay::autoplay;
use beui::{
    prelude::*,
    share_button::{ShareAction, ShareButton, ShareButtonHandle},
};
use gpui::Task;

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let handle = window.use_keyed_state("handle", cx, |_, _| ShareButtonHandle::default());
    let handle = handle.read(cx).clone();
    // Fans out, chooses Copy link (the button only reports it, nothing is copied), lets it fold
    // back, and repeats.
    let (tick, stage) = autoplay(1.3, window, cx);
    if tick && handle.is_open() {
        handle.choose("copy", window, cx);
    } else if tick {
        handle.toggle(window, cx);
    }
    let preview = stage
        // Room above for the fan to open into.
        .pt_20()
        .child(ShareButton::new("share").sound().handle(&handle));
    // What the preview doesn't show.
    let actions = [
        ShareAction::new("save", "Save", lucide::BOOKMARK).done_label("Saved"),
        ShareAction::new("like", "Like", lucide::HEART),
        ShareAction::new("star", "Star it for later", lucide::STAR),
        ShareAction::new("send", "Send", lucide::SEND),
        ShareAction::new("bell", "Remind me", lucide::BELL),
    ];
    let variant = ShareButton::new("five")
        .actions(actions)
        .on_action(|action, _, _| {
            Task::ready(match action.as_ref() {
                "send" => Err(std::io::Error::other("offline").into()),
                _ => Ok(()),
            })
        });
    let variant = div().absolute().left(px(120.)).top(px(130.)).child(variant);
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(preview)
        .child(variant)
        .into_any_element()
}
