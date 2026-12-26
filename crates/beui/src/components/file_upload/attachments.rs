use super::{
    files::{
        Batch, FileRejection, Intake, OnRejected, Picked, fill, format_megabytes, opens_dialog,
        takes_drops,
    },
    parts::{Stops, offset_ring},
    preview::{Shared, dialog},
    row::{Row, RowState, row},
    rows::Rows,
};
use crate::{Transform, interaction::focus_visible, prelude::*, vector::dashed_border};
use gpui::{CursorStyle, Entity, FocusHandle, ImageSource, Role};
use std::{path::PathBuf, rc::Rc, time::Duration};

/// What an attachment is, which decides how its row looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttachmentKind {
    /// Shows an icon, the name and the size.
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
    /// At rest, with a remove button. The other statuses have none.
    #[default]
    Idle,
    /// Fills the row with green and has no button at its end.
    Uploading,
    /// Shows a green check in place of the remove button. Go back to [`Idle`](Self::Idle) for a row
    /// that can be removed.
    Complete,
    /// Shows [`AttachmentUploadItem::error`] and a retry button, or only a warning icon without
    /// [`AttachmentUpload::on_retry`]. The row can't be removed meanwhile.
    Failed,
}

/// One row of an [`AttachmentUpload`].
#[derive(Clone, Default)]
pub struct AttachmentUploadItem {
    /// Tells it from the others in the list, so it must be unique there.
    pub id: SharedString,
    /// The file name or title to show. It also names the row's buttons for screen readers.
    pub name: SharedString,
    /// What the row looks like, [`AttachmentKind::File`] by default.
    pub kind: AttachmentKind,
    /// File size in bytes. Not shown for links and recordings.
    pub size: Option<u64>,
    /// What a link opens, and the source of an image that has no `preview`. Links have their button
    /// only for `http`, `https` and `mailto`, so that an address from elsewhere can't start an app
    /// or open a file.
    pub href: Option<SharedString>,
    /// The picture of an image, for its thumbnail and the preview. [`href`](Self::href) is used
    /// without it.
    pub preview: Option<ImageSource>,
    /// The position in a recording.
    pub current_time: Duration,
    /// The length of a recording.
    pub duration: Duration,
    /// How its upload is going, [`AttachmentStatus::Idle`] by default.
    pub status: AttachmentStatus,
    /// What went wrong, shown while the status is [`AttachmentStatus::Failed`]. Without it
    /// [`AttachmentLabels::upload_failed`] shows.
    pub error: Option<SharedString>,
    /// Where the file is on this computer, set only for one that the user chose here.
    pub path: Option<PathBuf>,
}

impl AttachmentUploadItem {
    /// `id` is unique in the list, `name` is shown, and `kind` decides what the row looks like.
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

    /// File size in bytes. Not shown for links and recordings.
    pub fn size(mut self, size: u64) -> Self {
        self.size = Some(size);
        self
    }

    /// What a link opens, and the source of an image that has no preview.
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// The picture of an image.
    pub fn preview(mut self, preview: impl Into<ImageSource>) -> Self {
        self.preview = Some(preview.into());
        self
    }

    /// The position in a recording.
    pub fn current_time(mut self, current_time: Duration) -> Self {
        self.current_time = current_time;
        self
    }

    /// The length of a recording.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    /// How its upload is going, [`AttachmentStatus::Idle`] by default.
    pub fn status(mut self, status: AttachmentStatus) -> Self {
        self.status = status;
        self
    }

    /// What went wrong, shown while the status is [`AttachmentStatus::Failed`].
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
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
    /// Heading of the dropzone, "Drag and drop or browse files" by default.
    pub title: SharedString,
    /// Line under the heading of the dropzone, "Maximum {size} file size" by default. `{size}` is
    /// the largest file allowed.
    pub description: SharedString,
    /// Heading over the list and its name for screen readers, "Attachments" by default.
    pub attachments: SharedString,
    /// Heading of the dropzone while the list is full, "Attachment limit reached" by default.
    pub limit_title: SharedString,
    /// Line under the heading while the list is full, "{count} of {max} attachments added" by
    /// default.
    pub limit_description: SharedString,
    /// Name of a row's progress for screen readers, "Uploading {name}" by default.
    pub uploading: SharedString,
    /// Tooltip of the check at the end of a row, "Upload complete" by default.
    pub upload_complete: SharedString,
    /// Read out by screen readers when an upload is complete, "Upload complete for {name}" by
    /// default.
    pub upload_complete_for: SharedString,
    /// Tooltip of the spinner while a row is on its way out, "Removing attachment" by default.
    pub removing_attachment: SharedString,
    /// Read out by screen readers while a row is on its way out, "Removing {name}" by default.
    pub removing: SharedString,
    /// Shown in the row of a failed attachment that has no error text, "Upload failed" by default.
    /// Also the tooltip of its warning icon.
    pub upload_failed: SharedString,
    /// Read out by screen readers when an upload failed and there is no retry button, "Upload
    /// failed for {name}" by default.
    pub upload_failed_for: SharedString,
    /// Tooltip of the retry button, "Retry upload" by default.
    pub retry_upload: SharedString,
    /// Name of the retry button for screen readers, "Retry {name}" by default.
    pub retry: SharedString,
    /// Tooltip of the remove button, "Remove attachment" by default.
    pub remove_attachment: SharedString,
    /// Name of the remove button for screen readers, "Remove {name}" by default.
    pub remove: SharedString,
    /// Text in the tooltip of an image's thumbnail, "Click to preview" by default.
    pub click_to_preview: SharedString,
    /// Name of an image's thumbnail for screen readers, "Preview {name}" by default.
    pub preview: SharedString,
    /// Name of the open preview for screen readers, "Preview of {name}" by default.
    pub preview_of: SharedString,
    /// Name of what closes the preview, for screen readers: its button and the area around it.
    /// "Close image preview" by default.
    pub close_preview: SharedString,
    /// Name of a recording's button for screen readers while it doesn't play, "Play {name}" by
    /// default.
    pub play: SharedString,
    /// Name of a recording's button for screen readers while it plays, "Pause {name}" by default.
    pub pause: SharedString,
    /// Name of the button that opens a link, for screen readers. "Open {name}" by default.
    pub open: SharedString,
    /// Shown at the end of a link's row, where files have their size. "Web" by default.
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

/// A dropzone over a list of attachments: files, links, images with a preview, and recordings.
///
/// Files come from the Finder or, when the dropzone is pressed, from the system's dialog. New ones
/// show a short upload of their own, which lasts as long as the app gives them
/// [`AttachmentStatus::Uploading`], and ends at once if it gives them
/// [`AttachmentStatus::Failed`]. For uploads whose progress should show, or that the user can
/// cancel, use [`FileUpload`](super::FileUpload): a row here has no remove button while it uploads.
///
/// ```
/// # use beui::{file_upload::*, prelude::*};
/// AttachmentUpload::new("attachments")
///     .default_value([
///         AttachmentUploadItem::new("brief", "launch-brief.pdf", AttachmentKind::File)
///             .size(32_400_000),
///     ])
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
    on_change: Option<OnItems>,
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
    /// `id` is unique among its siblings: the list and its uploads are kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: Vec::new(),
            handlers: Handlers {
                on_change: None,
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

    /// Makes the list controlled: it shows these, whose ids must differ. Nothing is added or
    /// removed unless you do it, such as in [`on_change`](Self::on_change).
    pub fn value(mut self, items: impl IntoIterator<Item = AttachmentUploadItem>) -> Self {
        self.value = Some(items.into_iter().collect());
        self
    }

    /// The attachments in the list at first, when no [`value`](Self::value) is given.
    pub fn default_value(mut self, items: impl IntoIterator<Item = AttachmentUploadItem>) -> Self {
        self.default_value = items.into_iter().collect();
        self
    }

    /// Called with the whole list when attachments are added or removed.
    pub fn on_change(
        mut self,
        handler: impl Fn(&[AttachmentUploadItem], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.handlers.on_change = Some(Rc::new(handler));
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

    /// Called with what was chosen or dropped and not added, once for each reason. The list itself
    /// says nothing about it.
    pub fn on_files_rejected(
        mut self,
        handler: impl Fn(&[PathBuf], FileRejection, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.handlers.on_files_rejected = Some(Rc::new(handler));
        self
    }

    /// Called with an attachment about 0.4 seconds after its remove button was pressed, when it
    /// leaves the list.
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

    /// The heading over the list, in place of the one in [`labels`](Self::labels).
    pub fn attachments_label(mut self, label: impl Into<SharedString>) -> Self {
        self.attachments_label = Some(label.into());
        self
    }

    /// Replaces all texts. [`title`](Self::title), [`description`](Self::description) and
    /// [`attachments_label`](Self::attachments_label) win over the ones in here.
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
    stops: Stops,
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

    /// The focus of the last button in the row of `id`.
    pub fn focus(&self, id: &SharedString) -> Option<FocusHandle> {
        self.stops.row(id)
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
        let on_change = this.update(cx, |this, cx| {
            this.items.clone_from(&items);
            cx.notify();
            this.handlers.on_change.clone()
        });
        if let Some(on_change) = on_change {
            on_change(&items, window, cx);
        }
    }

    fn add(this: &Entity<Self>, mut batch: Batch, window: &mut Window, cx: &mut App) {
        let list = this.read(cx);
        let (handlers, count) = (list.handlers.clone(), list.items.len());
        if handlers.disabled {
            return;
        }
        let free = handlers.max_files.saturating_sub(count);
        let free = if handlers.multiple { free } else { free.min(1) };
        batch.limit(free, handlers.max_file_size);
        batch.report(handlers.on_files_rejected.as_ref(), window, cx);
        if batch.files.is_empty() {
            return;
        }
        let files = batch.files.into_iter();
        let added: Vec<_> = files.map(AttachmentUploadItem::picked).collect();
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

impl RenderOnce for AttachmentUpload {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let default_value = std::mem::take(&mut self.default_value);
            let shared = window.use_keyed_state("shared", cx, |_, _| Shared::default());
            let labels = Rc::new(self.labels.clone());
            let list = window.use_keyed_state("list", cx, |_, cx| List {
                items: default_value,
                handlers: self.handlers.clone(),
                labels: labels.clone(),
                shared: shared.clone(),
                uploading: Vec::new(),
                complete: Vec::new(),
                removing: Vec::new(),
                stops: Stops::new(cx),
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

            if items.is_empty() {
                list.update(cx, |list, cx| list.stops.follow([], window, cx));
            }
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
                let ids = shown.iter().map(|row| &row.item.id);
                list.update(cx, |list, cx| list.stops.follow(ids, window, cx));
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
                            .child(text(heading).id("heading")),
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
            let focus = list.read(cx).stops.dropzone(enabled);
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
                        .child(
                            // Over the border, which is transparent.
                            div()
                                .absolute()
                                .inset(px(-1.))
                                .child(dashed_border(16., border)),
                        ),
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
            let list = list.downgrade();
            let add = Rc::new(move |batch, window: &mut Window, cx: &mut App| {
                if let Some(list) = list.upgrade() {
                    List::add(&list, batch, window, cx);
                }
            });
            // A full list refuses files, a disabled one leaves them to what is around it.
            if !disabled {
                button = takes_drops(button, &intake, add.clone());
            }
            if enabled {
                button = button.cursor(CursorStyle::PointingHand);
                button = opens_dialog(button, &intake, self.accept.clone(), multiple, add);
            } else {
                button = button.aria_disabled(true);
            }
            effect(button)
                .transform(Transform::new().scale(scale))
                .opacity(if enabled { 1. } else { 0.55 })
        })
    }
}
