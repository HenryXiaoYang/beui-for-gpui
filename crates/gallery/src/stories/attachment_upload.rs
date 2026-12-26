use beui::{
    file_upload::{AttachmentKind, AttachmentStatus, AttachmentUpload, AttachmentUploadItem},
    prelude::*,
};
use gpui::{Context, Task};
use std::time::Duration;

struct Launch {
    items: Vec<AttachmentUploadItem>,
    playing: Option<SharedString>,
    playback: Option<Task<()>>,
    retries: Vec<Task<()>>,
}

impl Launch {
    fn new() -> Self {
        let photo = "https://images.unsplash.com/photo-1490750967868-88aa4486c946?auto=format&fit=crop&w=1200&q=85";
        Self {
            items: vec![
                AttachmentUploadItem {
                    size: Some(32_400_000),
                    href: Some("data:application/pdf,beUI%20launch%20brief".into()),
                    status: AttachmentStatus::Failed,
                    error: Some("Upload failed".into()),
                    ..AttachmentUploadItem::new("brief", "launch-brief.pdf", AttachmentKind::File)
                },
                AttachmentUploadItem {
                    size: Some(9_800_000),
                    preview: Some(photo.into()),
                    ..AttachmentUploadItem::new(
                        "flowers",
                        "orange-flowers.jpg",
                        AttachmentKind::Image,
                    )
                },
                AttachmentUploadItem {
                    current_time: 12.,
                    duration: 48.,
                    ..AttachmentUploadItem::new(
                        "voice-note",
                        "launch-note.m4a",
                        AttachmentKind::Audio,
                    )
                },
            ],
            playing: None,
            playback: None,
            retries: Vec::new(),
        }
    }

    fn item(&mut self, id: &SharedString) -> Option<&mut AttachmentUploadItem> {
        self.items.iter_mut().find(|item| item.id == *id)
    }

    fn retry(&mut self, id: SharedString, cx: &mut Context<Self>) {
        if let Some(item) = self.item(&id) {
            item.status = AttachmentStatus::Uploading;
            item.error = None;
        }
        cx.notify();
        self.retries.push(cx.spawn(async move |this, cx| {
            for (ms, status) in [
                (900, AttachmentStatus::Complete),
                (1000, AttachmentStatus::Idle),
            ] {
                let timer = cx.background_executor().timer(Duration::from_millis(ms));
                timer.await;
                let update = this.update(cx, |this, cx| {
                    if let Some(item) = this.item(&id) {
                        item.status = status;
                    }
                    cx.notify();
                });
                if update.is_err() {
                    return;
                }
            }
        }));
    }

    fn toggle(&mut self, id: SharedString, cx: &mut Context<Self>) {
        cx.notify();
        if self.playing.as_ref() == Some(&id) {
            (self.playing, self.playback) = (None, None);
            return;
        }
        self.playing = Some(id.clone());
        self.playback = Some(cx.spawn(async move |this, cx| {
            loop {
                let timer = cx.background_executor().timer(Duration::from_secs(1));
                timer.await;
                let playing = this.update(cx, |this, cx| {
                    cx.notify();
                    let item = this.item(&id)?;
                    item.current_time = (item.current_time + 1.).min(item.duration);
                    if item.current_time >= item.duration {
                        this.playing = None;
                    }
                    this.playing.clone()
                });
                if !matches!(playing, Ok(Some(_))) {
                    return;
                }
            }
        }));
    }
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let launch = window.use_keyed_state("launch", cx, |_, _| Launch::new());
    let (items, playing) = {
        let launch = launch.read(cx);
        (launch.items.clone(), launch.playing.clone())
    };
    let [changed, retried, toggled] = [(); 3].map(|_| launch.clone());
    div()
        .w_full()
        .max_w(px(672.))
        .px_6()
        .py_6()
        .child(
            AttachmentUpload::new("attachments")
                .value(items)
                .on_value_change(move |items, _, cx| {
                    changed.update(cx, |launch, cx| {
                        launch.items = items.to_vec();
                        cx.notify();
                    });
                })
                .on_retry(move |item, _, cx| {
                    retried.update(cx, |launch, cx| launch.retry(item.id.clone(), cx));
                })
                .playing(playing)
                .on_audio_toggle(move |item, _, cx| {
                    toggled.update(cx, |launch, cx| launch.toggle(item.id.clone(), cx));
                })
                .attachments_label("Attachments:"),
        )
        .into_any_element()
}
