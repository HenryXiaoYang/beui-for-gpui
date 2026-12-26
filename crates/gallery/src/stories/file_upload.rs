use beui::{
    file_upload::{FileUpload, FileUploadItem, FileUploadStatus, FileUploadVariant},
    interaction::focus_visible,
    prelude::*,
    shadow::browser_ring,
};
use gpui::{Context, Div, Entity, Task};
use std::{collections::HashMap, time::Duration};

struct Package {
    items: Vec<FileUploadItem>,
    variant: FileUploadVariant,
    uploads: HashMap<SharedString, Task<()>>,
}

fn initial() -> Vec<FileUploadItem> {
    vec![
        FileUploadItem {
            mime: Some("application/zip".into()),
            progress: 100.,
            status: FileUploadStatus::Success,
            ..FileUploadItem::new("brand-assets", "brand-assets.zip", 18_400_000)
        },
        FileUploadItem {
            mime: Some("video/quicktime".into()),
            progress: 58.,
            status: FileUploadStatus::Uploading,
            ..FileUploadItem::new("release-video", "release-cut.mov", 84_200_000)
        },
        FileUploadItem {
            mime: Some("application/pdf".into()),
            progress: 32.,
            status: FileUploadStatus::Error,
            error: Some("Connection lost".into()),
            ..FileUploadItem::new("contracts", "vendor-contract.pdf", 2_800_000)
        },
    ]
}

impl Package {
    fn new(cx: &mut Context<Self>) -> Self {
        let mut package = Self {
            items: initial(),
            variant: FileUploadVariant::Centered,
            uploads: HashMap::new(),
        };
        package.start("release-video".into(), cx);
        package
    }

    fn start(&mut self, id: SharedString, cx: &mut Context<Self>) {
        let uploading = id.clone();
        let task = cx.spawn(async move |this, cx| {
            loop {
                let timer = cx.background_executor().timer(Duration::from_millis(520));
                timer.await;
                let more = this.update(cx, |this, cx| this.step(&uploading, cx));
                if !more.unwrap_or(false) {
                    break;
                }
            }
        });
        self.uploads.insert(id, task);
    }

    /// Returns whether there is more to upload.
    fn step(&mut self, id: &SharedString, cx: &mut Context<Self>) -> bool {
        let uploading = |item: &&mut FileUploadItem| {
            item.id == *id && item.status == FileUploadStatus::Uploading
        };
        let Some(item) = self.items.iter_mut().find(uploading) else {
            return false;
        };
        item.progress = (item.progress + 7. + beui::env::random(cx) * 12.).min(100.);
        if item.progress >= 100. {
            item.status = FileUploadStatus::Success;
        }
        cx.notify();
        item.status == FileUploadStatus::Uploading
    }
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let package = window.use_keyed_state("package", cx, |_, cx| Package::new(cx));
    let (items, variant) = {
        let package = package.read(cx);
        (package.items.clone(), package.variant)
    };
    let ready = items.iter();
    let ready = ready.filter(|item| item.status == FileUploadStatus::Success);
    let count = format!("{} of {} files ready", ready.count(), items.len());

    let variants = [
        (FileUploadVariant::Centered, "Centered"),
        (FileUploadVariant::Default, "Row"),
    ];
    let mut switch = div()
        .flex()
        .rounded_full()
        .border_1()
        .border_color(theme.border)
        .bg(theme.muted)
        .p_1();
    for (option, label) in variants {
        let selected = option == variant;
        let look = div().h_7().px_3().type_xs().medium();
        let look = look.child(text(label).nowrap());
        let choose = move |package: &mut Package, _: &mut Context<Package>| {
            package.variant = option;
        };
        switch = switch.child(control(label, look, selected, &package, choose, window, cx));
    }
    let look = div().size_9().border_1().border_color(theme.border);
    let look = look.child(lucide::ROTATE_CCW.size_3p5());
    let restart = |package: &mut Package, cx: &mut Context<Package>| {
        let variant = package.variant;
        *package = Package::new(cx);
        package.variant = variant;
    };
    let reset = control(
        "Reset upload queue",
        look,
        false,
        &package,
        restart,
        window,
        cx,
    );

    let title = match variant {
        FileUploadVariant::Centered => "Drop files to upload",
        FileUploadVariant::Default => "Drop release files",
    };
    let [changed, added, retried, removed] = [(); 4].map(|_| package.clone());
    let upload = FileUpload::new("upload")
        .value(items)
        .variant(variant)
        .on_value_change(move |items, _, cx| {
            changed.update(cx, |package, cx| {
                package.items = items.to_vec();
                cx.notify();
            });
        })
        .on_files_added(move |items, _, cx| {
            added.update(cx, |package, cx| {
                for item in items {
                    package.start(item.id.clone(), cx);
                }
            });
        })
        .on_retry(move |item, _, cx| {
            retried.update(cx, |package, cx| package.start(item.id.clone(), cx));
        })
        .on_remove(move |item, _, cx| {
            removed.update(cx, |package, _| {
                package.uploads.remove(&item.id);
            });
        })
        .max_files(5)
        .title(title)
        .description("PDF, images, video or zipped assets");

    let heading = div()
        .child(
            div()
                .type_sm()
                .medium()
                .text_color(theme.foreground)
                .child(text("Upload package")),
        )
        .child(
            div()
                .type_xs()
                .text_color(theme.muted_foreground)
                .child(text(count)),
        );
    div()
        .flex()
        .min_h(px(480.))
        .w_full()
        .items_center()
        .justify_center()
        .child(
            div()
                .w_full()
                .max_w(px(448.))
                .relative()
                .rounded(px(32.))
                .bg(theme.background)
                .p(px(13.))
                // Rows that glide pass over the border.
                .child(
                    div()
                        .cover()
                        .rounded(px(32.))
                        .border_1()
                        .border_color(theme.border),
                )
                .child(
                    div()
                        .mb_3()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .px_1()
                        .child(heading)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1p5()
                                .child(switch)
                                .child(reset),
                        ),
                )
                .child(upload),
        )
        .into_any_element()
}

/// A round button above the queue.
fn control(
    id: &'static str,
    look: Div,
    selected: bool,
    package: &Entity<Package>,
    press: impl Fn(&mut Package, &mut Context<Package>) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = *cx.theme();
    window.with_id(id, |window| {
        let pointer = pointer("pointer", window, cx);
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx).clone().tab_index(0).tab_stop(true);
        let ringed = focus_visible("ring", &focus, window, cx);
        let background = match selected {
            true => theme.background,
            false => gpui::transparent_black(),
        };
        let color = match selected || pointer.hovered {
            true => theme.foreground,
            false => theme.muted_foreground,
        };
        let background = animated("background", background, Transition::CSS, window, cx);
        let color = animated("color", color, Transition::CSS, window, cx);
        let package = package.clone();
        let button = look
            .id(id)
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(background)
            .text_color(color)
            .role(gpui::Role::Button)
            .aria_label(id)
            .cursor_pointer()
            .track_focus(&focus)
            .when(ringed, |this| this.child(browser_ring(px(9999.), 0.)))
            .on_click(move |_, _, cx| {
                package.update(cx, |package, cx| {
                    press(package, cx);
                    cx.notify();
                });
            });
        let scale = if pointer.pressed { 0.95 } else { 1. };
        effect(pointer.track(button))
            .transform(beui::Transform::new().scale(scale))
            .into_any_element()
    })
}
