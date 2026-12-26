use super::{
    files::{Intake, Picked, fill, format_megabytes, takes_files},
    parts::{dashes, focus_handle, offset_ring},
    preview::{Shared, dialog},
    row::{Row, RowState, row},
    rows::Rows,
};
use crate::{Transform, interaction::focus_visible, prelude::*};
use gpui::{CursorStyle, Entity, ImageSource, Role};
use std::{path::PathBuf, rc::Rc, time::Duration};

/// What an attachment is, which decides how its row looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttachmentKind {
    #[default]
    File,
    /// Has a button that opens its [`href`](AttachmentUploadItem::href).
    Link,
    /// Has a thumbnail that opens a preview.
    Image,
    /// Has a play button and shows the position. The app does the playing.
    Audio,
}

/// How far along an attachment is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttachmentStatus {
    #[default]
    Idle,
    Uploading,
    Complete,
    /// Shows [`AttachmentUploadItem::error`].
    Failed,
}

/// Why files were turned away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachmentRejection {
    /// Larger than [`max_file_size`](AttachmentUpload::max_file_size).
    TooLarge,
    /// The list is full, or takes one file at a time.
    MaxFiles,
}

/// One row of an [`AttachmentUpload`].
#[derive(Clone, Default)]
pub struct AttachmentUploadItem {
    /// Tells it from the others in the list.
    pub id: SharedString,
    pub name: SharedString,
    pub kind: AttachmentKind,
    /// In bytes. Not shown for links.
    pub size: Option<u64>,
    /// What a link opens, and the source of an image that has no `preview`.
    pub href: Option<SharedString>,
    /// The picture of an image.
    pub preview: Option<ImageSource>,
    /// The position in a recording, in seconds.
    pub current_time: f32,
    /// The length of a recording, in seconds.
    pub duration: f32,
    pub status: AttachmentStatus,
    /// What went wrong, shown while the status is [`AttachmentStatus::Failed`].
    pub error: Option<SharedString>,
    /// Where the file is, if the user chose it here.
    pub path: Option<PathBuf>,
}

impl AttachmentUploadItem {
    pub fn new(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        kind: AttachmentKind,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind,
            ..Self::default()
        }
    }

    fn picked(file: Picked) -> Self {
        let kind = if file.mime.starts_with("image/") {
            AttachmentKind::Image
        } else if file.mime.starts_with("audio/") {
            AttachmentKind::Audio
        } else {
            AttachmentKind::File
        };
        Self {
            size: Some(file.size),
            preview: (kind == AttachmentKind::Image).then(|| file.path.clone().into()),
            path: Some(file.path.clone()),
            ..Self::new(file.id(), file.name, kind)
        }
    }
}

/// What an [`AttachmentUpload`] says, for translation. `{name}` stands for the name of an
/// attachment.
#[derive(Clone, Debug, PartialEq)]
pub struct AttachmentLabels {
    pub title: SharedString,
    /// With `{size}` for the largest file allowed.
    pub description: SharedString,
    pub attachments: SharedString,
    /// Shown when the list is full.
    pub limit_title: SharedString,
    /// The same, with `{count}` and `{max}`.
    pub limit_description: SharedString,
    pub uploading: SharedString,
    pub upload_complete: SharedString,
    pub upload_complete_for: SharedString,
    pub removing_attachment: SharedString,
    pub removing: SharedString,
    pub upload_failed: SharedString,
    pub upload_failed_for: SharedString,
    pub retry_upload: SharedString,
    pub retry: SharedString,
    pub remove_attachment: SharedString,
    pub remove: SharedString,
    pub click_to_preview: SharedString,
    pub preview: SharedString,
    pub preview_of: SharedString,
    pub close_preview: SharedString,
    pub play: SharedString,
    pub pause: SharedString,
    pub open: SharedString,
    /// Shown in place of a link's size.
    pub web: SharedString,
}

impl Default for AttachmentLabels {
    fn default() -> Self {
        Self {
            title: "Drag and drop or browse files".into(),
            description: "Maximum {size} file size".into(),
            attachments: "Attachments".into(),
            limit_title: "Attachment limit reached".into(),
            limit_description: "{count} of {max} attachments added".into(),
            uploading: "Uploading {name}".into(),
            upload_complete: "Upload complete".into(),
            upload_complete_for: "Upload complete for {name}".into(),
            removing_attachment: "Removing attachment".into(),
            removing: "Removing {name}".into(),
            upload_failed: "Upload failed".into(),
            upload_failed_for: "Upload failed for {name}".into(),
            retry_upload: "Retry upload".into(),
            retry: "Retry {name}".into(),
            remove_attachment: "Remove attachment".into(),
            remove: "Remove {name}".into(),
            click_to_preview: "Click to preview".into(),
            preview: "Preview {name}".into(),
            preview_of: "Preview of {name}".into(),
            close_preview: "Close image preview".into(),
            play: "Play {name}".into(),
            pause: "Pause {name}".into(),
            open: "Open {name}".into(),
            web: "Web".into(),
        }
    }
}

type OnItems = Rc<dyn Fn(&[AttachmentUploadItem], &mut Window, &mut App)>;
type OnItem = Rc<dyn Fn(&AttachmentUploadItem, &mut Window, &mut App)>;
type OnRejected = Rc<dyn Fn(&[PathBuf], AttachmentRejection, &mut Window, &mut App)>;

/// A dropzone over a list of attachments: files, links, images with a preview, and recordings.
///
/// Files come from the Finder or, when the dropzone is pressed, from the system's dialog. New ones
/// show a short upload of their own, which lasts as long as the app gives them
/// [`AttachmentStatus::Uploading`], and ends at once if it gives them
/// [`AttachmentStatus::Failed`]. For uploads whose progress should show, use
/// [`FileUpload`](super::FileUpload).
///
/// ```
/// # use beui::{file_upload::*, prelude::*};
/// AttachmentUpload::new("attachments")
///     .default_value([AttachmentUploadItem {
///         size: Some(32_400_000),
///         ..AttachmentUploadItem::new("brief", "launch-brief.pdf", AttachmentKind::File)
///     }])
///     .on_files_added(|added, _, _| {
///         for file in added {
///             println!("uploading {:?}", file.path);
///         }
///     });
/// ```
#[derive(IntoElement)]
pub struct AttachmentUpload {
    id: ElementId,
    value: Option<Vec<AttachmentUploadItem>>,
    default_value: Vec<AttachmentUploadItem>,
    handlers: Handlers,
    playing: Option<SharedString>,
    accept: Option<SharedString>,
    title: Option<SharedString>,
    description: Option<SharedString>,
    attachments_label: Option<SharedString>,
    labels: AttachmentLabels,
    style: StyleRefinement,
}

/// What the list does about changes.
#[derive(Clone)]
struct Handlers {
    on_value_change: Option<OnItems>,
    on_files_added: Option<OnItems>,
    on_files_rejected: Option<OnRejected>,
    on_remove: Option<OnItem>,
    on_retry: Option<OnItem>,
    on_audio_toggle: Option<OnItem>,
    multiple: bool,
    max_files: usize,
    max_file_size: u64,
    disabled: bool,
}

impl AttachmentUpload {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: Vec::new(),
            handlers: Handlers {
                on_value_change: None,
                on_files_added: None,
                on_files_rejected: None,
                on_remove: None,
                on_retry: None,
                on_audio_toggle: None,
                multiple: true,
                max_files: 12,
                max_file_size: 500 * 1024 * 1024,
                disabled: false,
            },
            playing: None,
            accept: None,
            title: None,
            description: None,
            attachments_label: None,
            labels: AttachmentLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// The list, for an app that keeps it. The ids must differ.
    pub fn value(mut self, items: impl IntoIterator<Item = AttachmentUploadItem>) -> Self {
        self.value = Some(items.into_iter().collect());
        self
    }

    /// The list at first, when it is kept here.
    pub fn default_value(mut self, items: impl IntoIterator<Item = AttachmentUploadItem>) -> Self {
        self.default_value = items.into_iter().collect();
        self
    }

    /// Called with the whole list when attachments are added or removed.
    pub fn on_value_change(
        mut self,
        handler: impl Fn(&[AttachmentUploadItem], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.handlers.on_value_change = Some(Rc::new(handler));
        self
    }

    /// Called with the new files, whose [`path`](AttachmentUploadItem::path) says where they are.
    pub fn on_files_added(
        mut self,
        handler: impl Fn(&[AttachmentUploadItem], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.handlers.on_files_added = Some(Rc::new(handler));
        self
    }

    /// Called with files that are too large, or too many.
    pub fn on_files_rejected(
        mut self,
        handler: impl Fn(&[PathBuf], AttachmentRejection, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.handlers.on_files_rejected = Some(Rc::new(handler));
        self
    }

    /// Called with an attachment once it has been removed, for cancelling its upload.
    pub fn on_remove(
        mut self,
        handler: impl Fn(&AttachmentUploadItem, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.handlers.on_remove = Some(Rc::new(handler));
        self
    }

    /// Called with a failed attachment when its retry button is pressed. Without this it has none.
    pub fn on_retry(
        mut self,
        handler: impl Fn(&AttachmentUploadItem, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.handlers.on_retry = Some(Rc::new(handler));
        self
    }

    /// Called with a recording when its play or pause button is pressed.
    pub fn on_audio_toggle(
        mut self,
        handler: impl Fn(&AttachmentUploadItem, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.handlers.on_audio_toggle = Some(Rc::new(handler));
        self
    }

    /// The id of the recording that is playing, if any.
    pub fn playing(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.playing = id.map(Into::into);
        self
    }

    /// The files that can be chosen in the dialog, as HTML has it: `"image/*,.pdf"`. It leaves the
    /// others out of what was chosen. As in beUI, dropped files are not checked.
    pub fn accept(mut self, accept: impl Into<SharedString>) -> Self {
        self.accept = Some(accept.into());
        self
    }

    /// Whether several files can be chosen or dropped at once, as by default.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.handlers.multiple = multiple;
        self
    }

    /// The most attachments the list takes, after which the dropzone locks. 12 by default.
    pub fn max_files(mut self, max: usize) -> Self {
        self.handlers.max_files = max;
        self
    }

    /// The largest file allowed, in bytes. 500 MB by default.
    pub fn max_file_size(mut self, bytes: u64) -> Self {
        self.handlers.max_file_size = bytes;
        self
    }

    /// Turns the dropzone off. Attachments can still be removed.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.handlers.disabled = disabled;
        self
    }

    /// The heading in the dropzone, in place of the one in [`labels`](Self::labels).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The line under that heading, which is the largest size by default.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The heading over the list.
    pub fn attachments_label(mut self, label: impl Into<SharedString>) -> Self {
        self.attachments_label = Some(label.into());
        self
    }

    /// Replaces all texts.
    pub fn labels(mut self, labels: AttachmentLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for AttachmentUpload {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The list as of the last render or change, and what its rows are busy with.
pub(super) struct List {
    items: Vec<AttachmentUploadItem>,
    handlers: Handlers,
    labels: Rc<AttachmentLabels>,
    shared: Entity<Shared>,
    /// Files that pretend to upload, in the order they came.
    uploading: Vec<SharedString>,
    complete: Vec<SharedString>,
    removing: Vec<SharedString>,
}

/// How long a new file seems to upload, says that it has, and a removed one lingers.
pub(super) const UPLOAD: Duration = Duration::from_millis(900);
const COMPLETE: Duration = Duration::from_millis(1000);
const REMOVE: Duration = Duration::from_millis(420);
/// The first and last of them when there should be less movement.
const REDUCED: Duration = Duration::from_millis(140);

pub(super) const ITEM: Transition = Transition::tween(0.2, Ease::OUT);
const CSS_200: Transition = Transition::css(0.2, Ease::TAILWIND);

impl List {
    pub fn labels(&self) -> Rc<AttachmentLabels> {
        self.labels.clone()
    }

    pub fn shared(&self) -> Entity<Shared> {
        self.shared.clone()
    }

    pub fn retryable(&self) -> bool {
        self.handlers.on_retry.is_some()
    }

    fn state(&self, item: &AttachmentUploadItem) -> RowState {
        let is = |ids: &[SharedString]| ids.contains(&item.id);
        if is(&self.removing) {
            RowState::Removing
        } else if item.status == AttachmentStatus::Failed {
            // beUI would say that a file has been uploaded which failed in its first moments.
            RowState::Failed
        } else if is(&self.uploading) || item.status == AttachmentStatus::Uploading {
            RowState::Uploading
        } else if is(&self.complete) || item.status == AttachmentStatus::Complete {
            RowState::Complete
        } else {
            RowState::Idle
        }
    }

    fn row(&self, item: &AttachmentUploadItem, playing: bool, initial: bool) -> Row {
        Row {
            item: item.clone(),
            state: self.state(item),
            playing,
            open: true,
            // Only a list that starts with an upload lets its first rows in.
            new: !initial || !self.uploading.is_empty(),
            arrival: self.uploading.iter().position(|id| *id == item.id),
        }
    }

    /// Runs `then` later, unless the list is gone by then.
    fn later(
        this: &Entity<Self>,
        delay: Duration,
        window: &Window,
        cx: &App,
        then: impl FnOnce(&Entity<Self>, &mut Window, &mut App) + 'static,
    ) {
        let this = this.downgrade();
        window
            .spawn(cx, async move |cx| {
                cx.background_executor().timer(delay).await;
                cx.update(|window, cx| {
                    if let Some(this) = this.upgrade() {
                        then(&this, window, cx);
                    }
                })
                .ok();
            })
            .detach();
    }

    /// Changes the list, and tells the app. A controlled one goes back to the app's own value in
    /// the next render.
    fn commit(
        this: &Entity<Self>,
        items: Vec<AttachmentUploadItem>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let on_value_change = this.update(cx, |this, cx| {
            this.items.clone_from(&items);
            cx.notify();
            this.handlers.on_value_change.clone()
        });
        if let Some(on_value_change) = on_value_change {
            on_value_change(&items, window, cx);
        }
    }

    fn add(this: &Entity<Self>, files: Vec<Picked>, window: &mut Window, cx: &mut App) {
        let list = this.read(cx);
        let (handlers, count) = (list.handlers.clone(), list.items.len());
        if handlers.disabled || files.is_empty() {
            return;
        }
        let mut reject = |files: Vec<Picked>, reason| {
            let paths: Vec<_> = files.into_iter().map(|file| file.path).collect();
            if let Some(rejected) = handlers
                .on_files_rejected
                .as_ref()
                .filter(|_| !paths.is_empty())
            {
                rejected(&paths, reason, window, cx);
            }
        };
        let free = handlers.max_files.saturating_sub(count);
        let sorted = sort(files, free, handlers.multiple, handlers.max_file_size);
        reject(sorted.too_large, AttachmentRejection::TooLarge);
        reject(sorted.too_many, AttachmentRejection::MaxFiles);
        if sorted.accepted.is_empty() {
            return;
        }
        let accepted = sorted.accepted.into_iter();
        let added: Vec<_> = accepted.map(AttachmentUploadItem::picked).collect();
        let items = [this.read(cx).items.as_slice(), &added].concat();
        let ids: Vec<_> = added.iter().map(|item| item.id.clone()).collect();
        this.update(cx, |this, _| this.uploading.extend(ids.iter().cloned()));
        Self::commit(this, items, window, cx);

        let upload = if motion::reduced_motion(cx) {
            REDUCED
        } else {
            UPLOAD
        };
        Self::later(this, upload, window, cx, move |this, window, cx| {
            this.update(cx, |this, cx| {
                this.uploading.retain(|id| !ids.contains(id));
                this.complete.extend(ids.iter().cloned());
                cx.notify();
            });
            Self::later(this, COMPLETE, window, cx, move |this, _, cx| {
                this.update(cx, |this, cx| {
                    this.complete.retain(|id| !ids.contains(id));
                    cx.notify();
                });
            });
        });
        if let Some(on_files_added) = handlers.on_files_added {
            on_files_added(&added, window, cx);
        }
    }

    pub fn remove(
        this: &Entity<Self>,
        item: &AttachmentUploadItem,
        window: &mut Window,
        cx: &mut App,
    ) {
        if this.read(cx).removing.contains(&item.id) {
            return;
        }
        this.update(cx, |this, cx| {
            this.removing.push(item.id.clone());
            cx.notify();
        });
        let delay = if motion::reduced_motion(cx) {
            REDUCED
        } else {
            REMOVE
        };
        let item = item.clone();
        Self::later(this, delay, window, cx, move |this, window, cx| {
            let (items, on_remove) = this.update(cx, |this, _| {
                for ids in [&mut this.uploading, &mut this.complete, &mut this.removing] {
                    ids.retain(|id| *id != item.id);
                }
                let mut items = this.items.clone();
                items.retain(|other| other.id != item.id);
                (items, this.handlers.on_remove.clone())
            });
            Self::commit(this, items, window, cx);
            if let Some(on_remove) = on_remove {
                on_remove(&item, window, cx);
            }
        });
    }

    pub fn retry(
        this: &Entity<Self>,
        item: &AttachmentUploadItem,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(on_retry) = this.read(cx).handlers.on_retry.clone() {
            on_retry(item, window, cx);
        }
    }

    pub fn toggle_audio(
        this: &Entity<Self>,
        item: &AttachmentUploadItem,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(on_audio_toggle) = this.read(cx).handlers.on_audio_toggle.clone() {
            on_audio_toggle(item, window, cx);
        }
    }
}

struct Sorted {
    accepted: Vec<Picked>,
    too_large: Vec<Picked>,
    too_many: Vec<Picked>,
}

/// Which files are taken when `free` more fit. Too large ones take up a place, as in beUI.
fn sort(mut files: Vec<Picked>, free: usize, multiple: bool, max_size: u64) -> Sorted {
    let taken = if multiple { free } else { free.min(1) };
    let too_many = files.split_off(taken.min(files.len()));
    let (accepted, too_large) = files.into_iter().partition(|file| file.size <= max_size);
    Sorted {
        accepted,
        too_large,
        too_many,
    }
}

impl RenderOnce for AttachmentUpload {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let default_value = std::mem::take(&mut self.default_value);
            let shared = window.use_keyed_state("shared", cx, |_, _| Shared::default());
            let labels = Rc::new(self.labels.clone());
            let list = window.use_keyed_state("list", cx, |_, _| List {
                items: default_value,
                handlers: self.handlers.clone(),
                labels: labels.clone(),
                shared: shared.clone(),
                uploading: Vec::new(),
                complete: Vec::new(),
                removing: Vec::new(),
            });
            let items = list.update(cx, |list, _| {
                if let Some(value) = self.value.take() {
                    list.items = value;
                }
                list.handlers = self.handlers.clone();
                list.labels = labels.clone();
                list.items.clone()
            });
            shared.update(cx, |shared, _| {
                if !items.iter().any(|item| shared.shows(&item.id)) {
                    shared.close();
                }
            });
            Shared::advance(&shared, window, cx);
            let rows = window.use_keyed_state("rows", cx, |_, _| Rows::default());
            let dropzone = self.dropzone(items.len(), &list, window, cx);

            // The list goes at once with its last row.
            let section = (!items.is_empty()).then(|| {
                // Rows that leave stay in the list as they were until they are gone.
                let last = window.use_keyed_state("last", cx, |_, _| Vec::<Row>::new());
                let keys: Vec<_> = items.iter().map(|item| item.id.clone()).collect();
                let leave = if reduce { Transition::NONE } else { ITEM };
                let present =
                    motion::presence_list("present", &keys, Transition::NONE, leave, window, cx);
                let shown: Vec<_> = present
                    .iter()
                    .filter_map(|row| {
                        if let Some(item) = items.iter().find(|item| item.id == row.key) {
                            let playing = self.playing.as_ref() == Some(&item.id);
                            return Some(list.read(cx).row(item, playing, row.initial));
                        }
                        let left = last.read(cx).iter().find(|left| left.item.id == row.key);
                        Some(Row {
                            open: false,
                            ..left?.clone()
                        })
                    })
                    .collect();
                last.update(cx, |last, _| last.clone_from(&shown));
                let shown = shown.into_iter().map(|shown| {
                    let id = ElementId::from(shown.item.id.clone());
                    window.with_id(id, |window| row(shown, &list, &rows, window, cx))
                });
                let list_rows: Vec<_> = shown.collect();
                let heading = self.attachments_label.clone();
                let heading = heading.unwrap_or_else(|| labels.attachments.clone());
                div()
                    .id("section")
                    .mt_8()
                    .role(Role::Region)
                    .aria_label(heading.clone())
                    .child(
                        div()
                            .font_family(crate::font::DISPLAY)
                            .type_sm()
                            .medium()
                            .text_color(theme.foreground)
                            .child(text(heading)),
                    )
                    .child(
                        div()
                            .id("rows")
                            .role(Role::List)
                            .mt_3()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .children(list_rows),
                    )
            });
            let dialog = dialog(&list, window, cx);

            let mut root = div().id(id).relative().w_full();
            root.style().refine(&self.style);
            root.child(Rows::probe(&rows))
                .child(dropzone)
                .children(section)
                .children(dialog)
        })
    }
}

impl AttachmentUpload {
    fn dropzone(
        &self,
        count: usize,
        list: &Entity<List>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let Handlers {
            multiple,
            max_files,
            max_file_size,
            disabled,
            ..
        } = self.handlers;
        let full = count >= max_files;
        let enabled = !disabled && !full;
        let labels = &self.labels;
        let (title, description) = if full {
            let (count, max) = (count.to_string(), max_files.to_string());
            let values = [("count", count.as_str()), ("max", &max)];
            (
                labels.limit_title.clone(),
                fill(&labels.limit_description, &values),
            )
        } else {
            let largest = || {
                let size = format_megabytes(max_file_size);
                fill(&labels.description, &[("size", &size)])
            };
            (
                self.title.clone().unwrap_or_else(|| labels.title.clone()),
                self.description.clone().unwrap_or_else(largest),
            )
        };

        window.with_id("dropzone", |window| {
            let intake = window.use_keyed_state("intake", cx, |_, _| Intake::default());
            let dragging = Intake::dragging(&intake, cx) && enabled;
            let pointer = pointer("pointer", window, cx);
            let hovered = pointer.hovered && enabled;
            let pick = |dragged: Hsla, hover: Hsla, rest: Hsla| match (dragging, hovered) {
                (true, _) => dragged,
                (_, true) => hover,
                _ => rest,
            };
            let mut colored =
                |id: &'static str, color: Hsla| animated(id, color, CSS_200, window, cx);
            let muted = theme.muted;
            let around = colored(
                "around",
                pick(muted, alpha(muted, 0.85), alpha(muted, 0.65)),
            );
            let quiet = |amount| alpha(theme.muted_foreground, amount);
            let border = pick(alpha(theme.foreground, 0.65), quiet(0.45), quiet(0.25));
            let border = colored("border", border);
            let inside = pick(alpha(muted, 0.2), theme.background, theme.background);
            let inside = colored("inside", inside);
            let bubble = colored("bubble", pick(theme.primary, alpha(muted, 0.8), muted));
            let icon = pick(theme.primary_foreground, theme.foreground, theme.foreground);
            let icon = colored("icon", icon);
            let (y, grown, scale) = match (reduce, dragging, pointer.pressed && enabled) {
                (true, ..) => (0., 1., 1.),
                (_, true, _) => (-4., 1.08, 1.006),
                (_, _, true) => (0., 1., 0.995),
                _ => (0., 1., 1.),
            };
            let y = animated("y", y, ITEM, window, cx);
            let grown = animated("grown", grown, ITEM, window, cx);
            let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);
            let focus = focus_handle(enabled, window, cx);
            let ringed = focus_visible("ring", &focus, window, cx) && enabled;

            let mut button = div()
                .id("dropzone")
                .relative()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .w_full()
                .min_h(px(208.))
                .p_2()
                .rounded(px(24.))
                .bg(around)
                .text_center()
                .role(Role::Button)
                .aria_label(title.clone())
                .aria_description(description.clone())
                .track_focus(&focus)
                .when(ringed, |this| {
                    this.child(box_shadow(px(24.), offset_ring(cx)))
                })
                .child(
                    div()
                        .absolute()
                        .inset_2()
                        .rounded(px(16.))
                        .border_1()
                        .border_color(gpui::transparent_black())
                        .bg(inside)
                        .child(dashes(16., border)),
                )
                .child(
                    effect(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size_11()
                            .rounded_full()
                            .bg(bubble)
                            .text_color(icon)
                            .child(lucide::UPLOAD.px(18.)),
                    )
                    .transform(Transform::new().translate(0., y).scale(grown)),
                )
                .child(
                    div()
                        // Not in a box of the text's width, which would land on a whole pixel.
                        .w_full()
                        .mt_3()
                        .type_sm()
                        .medium()
                        .text_color(theme.foreground)
                        .child(text(title).tracking(-0.01)),
                )
                .child(
                    div()
                        .w_full()
                        .mt_1()
                        .type_px(12., 20.)
                        .text_color(theme.muted_foreground)
                        .child(text(description)),
                );
            button = pointer.track(button);
            if enabled {
                button = button.cursor(CursorStyle::PointingHand);
                let list = list.downgrade();
                let add = move |files, window: &mut Window, cx: &mut App| {
                    if let Some(list) = list.upgrade() {
                        List::add(&list, files, window, cx);
                    }
                };
                let accept = self.accept.clone();
                button = takes_files(button, &intake, accept, multiple, Rc::new(add));
            }
            effect(button)
                .transform(Transform::new().scale(scale))
                .opacity(if enabled { 1. } else { 0.55 })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_sorted_by_room_and_size() {
        let files = |sizes: &[u64]| -> Vec<_> {
            let file = |size: &u64| Picked {
                path: PathBuf::from(format!("/{size}")),
                name: size.to_string().into(),
                size: *size,
                mime: "",
            };
            sizes.iter().map(file).collect()
        };
        let sizes = |files: Vec<Picked>| files.iter().map(|file| file.size).collect::<Vec<_>>();
        for (free, multiple, expected) in [
            (4, true, [vec![1, 10], vec![11], vec![]]),
            (2, true, [vec![1], vec![11], vec![10]]),
            (2, false, [vec![1], vec![], vec![11, 10]]),
            (0, true, [vec![], vec![], vec![1, 11, 10]]),
        ] {
            let sorted = sort(files(&[1, 11, 10]), free, multiple, 10);
            let sorted = [sorted.accepted, sorted.too_large, sorted.too_many].map(sizes);
            assert_eq!(sorted, expected);
        }
    }
}
