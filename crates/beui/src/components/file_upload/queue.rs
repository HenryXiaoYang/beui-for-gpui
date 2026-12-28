use super::{
    files::{
        Batch, FileRejection, Intake, OnRejected, Picked, extension, fill, format_bytes,
        opens_dialog, takes_drops,
    },
    near::{LONG, Sights, near},
    parts::{RoundButton, Stops, offset_ring},
    rows::{Rows, Shift, gliding},
    turn::turn,
};
use crate::{
    Transform, aria::spoken, icon::IconElement, in_sight::in_sight, palette, prelude::*,
    tooltip::Tooltip, vector::dashed_border,
};
use gpui::{CursorStyle, Entity, Role};
use std::{collections::HashMap, path::PathBuf, rc::Rc};

/// How far along a file is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FileUploadStatus {
    /// Waits for its upload, without a progress bar.
    #[default]
    Queued,
    /// Shows a spinner and a bar with [`FileUploadItem::progress`].
    Uploading,
    /// Shows a green check and a full bar.
    Success,
    /// Shows [`FileUploadItem::error`] and a retry button.
    Error,
}

/// A file in the queue of a [`FileUpload`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileUploadItem {
    /// Tells it from the others in the queue, so it must be unique there.
    pub id: SharedString,
    /// Its extension picks the icon and the kind that the row shows.
    pub name: SharedString,
    /// File size in bytes, written after the kind as KB, MB and so on.
    pub size: u64,
    /// The MIME type, for the icon and for a name without an extension.
    pub mime: Option<SharedString>,
    /// How much is uploaded, from 0 to 100. Only shown while uploading: a file that is done always
    /// shows 100.
    pub progress: f32,
    /// How far its upload is, [`FileUploadStatus::Queued`] by default.
    pub status: FileUploadStatus,
    /// What went wrong, shown while the status is [`FileUploadStatus::Error`].
    pub error: Option<SharedString>,
    /// Where the file is on this computer, set only for one that the user chose here.
    pub path: Option<PathBuf>,
}

impl FileUploadItem {
    /// A file that waits for its upload. `id` is unique in the queue, and `size` is in bytes.
    pub fn new(id: impl Into<SharedString>, name: impl Into<SharedString>, size: u64) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            size,
            ..Self::default()
        }
    }

    /// Its type, such as "application/pdf", which the icon goes by.
    pub fn mime(mut self, mime: impl Into<SharedString>) -> Self {
        self.mime = Some(mime.into());
        self
    }

    /// How much is uploaded, from 0 to 100. Only shown while the status is
    /// [`FileUploadStatus::Uploading`].
    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = progress;
        self
    }

    /// How far its upload is, [`FileUploadStatus::Queued`] by default.
    pub fn status(mut self, status: FileUploadStatus) -> Self {
        self.status = status;
        self
    }

    /// What went wrong, shown while the status is [`FileUploadStatus::Error`].
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    fn picked(file: Picked) -> Self {
        Self {
            mime: (!file.mime.is_empty()).then(|| file.mime.into()),
            status: FileUploadStatus::Uploading,
            path: Some(file.path.clone()),
            ..Self::new(file.id(), file.name, file.size)
        }
    }

    fn mime_type(&self) -> &str {
        self.mime.as_deref().unwrap_or_default()
    }

    /// How high its row is, unless what it says takes a second line.
    fn height(&self) -> Pixels {
        match self.status {
            FileUploadStatus::Uploading | FileUploadStatus::Success => px(82.),
            FileUploadStatus::Queued | FileUploadStatus::Error => px(70.),
        }
    }

    /// The progress to show, from 0 to 1.
    fn ratio(&self) -> f32 {
        if self.status == FileUploadStatus::Success {
            1.
        } else if self.progress.is_nan() {
            0.
        } else {
            self.progress.clamp(0., 100.) / 100.
        }
    }

    fn kind(&self) -> String {
        let of_type = || {
            self.mime_type()
                .rsplit('/')
                .next()
                .filter(|kind| !kind.is_empty())
        };
        extension(&self.name)
            .filter(|extension| !extension.is_empty())
            .or_else(of_type)
            .unwrap_or("file")
            .to_uppercase()
    }

    fn icon(&self) -> Icon {
        let extension = extension(&self.name).unwrap_or_default().to_lowercase();
        let extension = extension.as_str();
        let mime = self.mime_type();
        if mime.starts_with("image/") {
            lucide::FILE_IMAGE
        } else if mime.starts_with("video/") {
            lucide::FILE_PLAY
        } else if mime.starts_with("audio/") {
            lucide::FILE_HEADPHONE
        } else if mime.contains("zip")
            || mime.contains("compressed")
            || matches!(extension, "zip" | "rar" | "7z" | "tar" | "gz")
        {
            lucide::FILE_ARCHIVE
        } else if mime.contains("spreadsheet")
            || mime.contains("excel")
            || matches!(extension, "csv" | "xls" | "xlsx")
        {
            lucide::FILE_SPREADSHEET
        } else if mime.contains("pdf")
            || mime.starts_with("text/")
            || matches!(extension, "pdf" | "doc" | "docx" | "md" | "txt")
        {
            lucide::FILE_TEXT
        } else if matches!(
            extension,
            "css" | "html" | "js" | "jsx" | "json" | "mdx" | "ts" | "tsx" | "xml" | "yaml" | "yml"
        ) {
            lucide::FILE_CODE_CORNER
        } else {
            lucide::FILE
        }
    }
}

/// How the dropzone of a [`FileUpload`] is laid out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FileUploadVariant {
    /// A row.
    #[default]
    Default,
    /// A tall block with everything in its middle.
    Centered,
}

/// What a [`FileUpload`] says, for translation. `{name}` stands for the name of a file.
#[derive(Clone, Debug, PartialEq)]
pub struct FileUploadLabels {
    /// Heading of the dropzone, "Drop files here" by default.
    pub title: SharedString,
    /// Line under the heading of the dropzone, "Add files to the upload queue" by default.
    pub description: SharedString,
    /// Text of the pill in the dropzone that looks like a button, "Browse" by default.
    pub browse: SharedString,
    /// Heading of the dropzone while the queue is full, "Upload limit reached" by default.
    pub limit_title: SharedString,
    /// Line under the heading while the queue is full, "{count} of {max} files added" by default.
    pub limit_description: SharedString,
    /// Name of a waiting file's status icon for screen readers, "Queued" by default.
    pub queued: SharedString,
    /// Name of the spinner for screen readers while a file uploads, "Uploading" by default.
    pub uploading: SharedString,
    /// Name of an uploaded file's check for screen readers, "Uploaded" by default.
    pub success: SharedString,
    /// Name of a failed file's status icon for screen readers, "Failed" by default.
    pub error: SharedString,
    /// Tooltip and name of the retry button, "Retry {name}" by default.
    pub retry: SharedString,
    /// Tooltip and name of the remove button, "Remove {name}" by default.
    pub remove: SharedString,
    /// Name of a file's progress bar for screen readers, "{name} upload progress" by default.
    pub progress: SharedString,
}

impl Default for FileUploadLabels {
    fn default() -> Self {
        Self {
            title: "Drop files here".into(),
            description: "Add files to the upload queue".into(),
            browse: "Browse".into(),
            limit_title: "Upload limit reached".into(),
            limit_description: "{count} of {max} files added".into(),
            queued: "Queued".into(),
            uploading: "Uploading".into(),
            success: "Uploaded".into(),
            error: "Failed".into(),
            retry: "Retry {name}".into(),
            remove: "Remove {name}".into(),
            progress: "{name} upload progress".into(),
        }
    }
}

type OnItems = Rc<dyn Fn(&[FileUploadItem], &mut Window, &mut App)>;
type OnItem = Rc<dyn Fn(&FileUploadItem, &mut Window, &mut App)>;

/// A dropzone over a queue of files, each with its progress, a way to remove it and, when it
/// failed, to try again.
///
/// Files come from the Finder or, when the dropzone is pressed, from the system's dialog. The app
/// uploads them: it starts in [`on_files_added`](Self::on_files_added) and
/// [`on_retry`](Self::on_retry), stops in [`on_remove`](Self::on_remove), and reports by changing
/// the items it gives to [`value`](Self::value).
///
/// ```
/// # use beui::{file_upload::*, prelude::*};
/// # struct Assets { files: Vec<FileUploadItem> }
/// # impl Assets { fn upload(&mut self, _: &FileUploadItem, _: &mut gpui::Context<Self>) {} }
/// # impl Render for Assets {
/// fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
///     FileUpload::new("assets")
///         .value(self.files.clone())
///         .on_files_added(cx.listener(|this, added: &[FileUploadItem], _, cx| {
///             this.files.extend_from_slice(added);
///             for file in added {
///                 this.upload(file, cx);
///             }
///             cx.notify();
///         }))
///         .on_remove(cx.listener(|this, removed: &FileUploadItem, _, cx| {
///             this.files.retain(|file| file.id != removed.id);
///             cx.notify();
///         }))
/// }
/// # }
/// ```
#[derive(IntoElement)]
pub struct FileUpload {
    id: ElementId,
    value: Option<Vec<FileUploadItem>>,
    default_value: Vec<FileUploadItem>,
    on_change: Option<OnItems>,
    on_files_added: Option<OnItems>,
    on_files_rejected: Option<OnRejected>,
    on_remove: Option<OnItem>,
    on_retry: Option<OnItem>,
    accept: Option<SharedString>,
    multiple: bool,
    max_files: Option<usize>,
    disabled: bool,
    variant: FileUploadVariant,
    title: Option<SharedString>,
    description: Option<SharedString>,
    browse_label: Option<SharedString>,
    labels: FileUploadLabels,
    style: StyleRefinement,
}

impl FileUpload {
    /// `id` is unique among its siblings: the queue is kept under it, unless [`value`](Self::value)
    /// is given.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: Vec::new(),
            on_change: None,
            on_files_added: None,
            on_files_rejected: None,
            on_remove: None,
            on_retry: None,
            accept: None,
            multiple: true,
            max_files: None,
            disabled: false,
            variant: FileUploadVariant::default(),
            title: None,
            description: None,
            browse_label: None,
            labels: FileUploadLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Makes the queue controlled: it shows these, whose ids must differ. Needed to show progress,
    /// which the app reports by changing the items.
    pub fn value(mut self, items: impl IntoIterator<Item = FileUploadItem>) -> Self {
        self.value = Some(items.into_iter().collect());
        self
    }

    /// The files in the queue at first, when no [`value`](Self::value) is given.
    pub fn default_value(mut self, items: impl IntoIterator<Item = FileUploadItem>) -> Self {
        self.default_value = items.into_iter().collect();
        self
    }

    /// Called with the whole queue when files are added, removed or tried again. It is based on
    /// what was last drawn: where uploads change the items all the time, make each change to your
    /// own list in the other handlers instead, or the last bit of progress may be undone.
    pub fn on_change(
        mut self,
        handler: impl Fn(&[FileUploadItem], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Called with the new files, whose [`path`](FileUploadItem::path) says where they are. They
    /// show as uploading.
    pub fn on_files_added(
        mut self,
        handler: impl Fn(&[FileUploadItem], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_files_added = Some(Rc::new(handler));
        self
    }

    /// Called with what was chosen or dropped and not added, once for each reason. The queue
    /// itself says nothing about it.
    pub fn on_files_rejected(
        mut self,
        handler: impl Fn(&[PathBuf], FileRejection, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_files_rejected = Some(Rc::new(handler));
        self
    }

    /// Called with a file when its remove button is pressed, for cancelling its upload.
    pub fn on_remove(
        mut self,
        handler: impl Fn(&FileUploadItem, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_remove = Some(Rc::new(handler));
        self
    }

    /// Called with a file when its retry button is pressed, reset to uploading. Failed files have
    /// that button also without this.
    pub fn on_retry(
        mut self,
        handler: impl Fn(&FileUploadItem, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_retry = Some(Rc::new(handler));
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
        self.multiple = multiple;
        self
    }

    /// The most files the queue takes. More are left out, and the dropzone locks once it is full.
    pub fn max_files(mut self, max: usize) -> Self {
        self.max_files = Some(max);
        self
    }

    /// Turns the dropzone off. Files in the queue can still be removed.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// How the dropzone is laid out, [`FileUploadVariant::Default`] by default.
    pub fn variant(mut self, variant: FileUploadVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The heading in the dropzone, in place of the one in [`labels`](Self::labels).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The line under the heading, in place of the one in [`labels`](Self::labels).
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The text of the pill that looks like a button, in place of the one in
    /// [`labels`](Self::labels).
    pub fn browse_label(mut self, label: impl Into<SharedString>) -> Self {
        self.browse_label = Some(label.into());
        self
    }

    /// Replaces all texts. [`title`](Self::title), [`description`](Self::description) and
    /// [`browse_label`](Self::browse_label) win over the ones in here.
    pub fn labels(mut self, labels: FileUploadLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for FileUpload {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The queue as of the last render or change, and what to do about changes.
struct Queue {
    items: Vec<FileUploadItem>,
    on_change: Option<OnItems>,
    on_files_added: Option<OnItems>,
    on_files_rejected: Option<OnRejected>,
    on_remove: Option<OnItem>,
    on_retry: Option<OnItem>,
    /// How many files a choice or drop may add.
    batch: usize,
    max_files: usize,
    disabled: bool,
    stops: Stops,
}

impl Queue {
    /// Changes the queue, and tells the app. A controlled one goes back to the app's own value in
    /// the next render.
    fn commit(this: &Entity<Self>, items: Vec<FileUploadItem>, window: &mut Window, cx: &mut App) {
        let on_change = this.update(cx, |this, cx| {
            this.items.clone_from(&items);
            cx.notify();
            this.on_change.clone()
        });
        if let Some(on_change) = on_change {
            on_change(&items, window, cx);
        }
    }

    fn add(this: &Entity<Self>, mut batch: Batch, window: &mut Window, cx: &mut App) {
        let queue = this.read(cx);
        if queue.disabled {
            return;
        }
        let free = queue.max_files.saturating_sub(queue.items.len());
        batch.limit(free.min(queue.batch), u64::MAX);
        let on_files_rejected = queue.on_files_rejected.clone();
        batch.report(on_files_rejected.as_ref(), window, cx);
        if batch.files.is_empty() {
            return;
        }
        let files = batch.files.into_iter();
        let added: Vec<_> = files.map(FileUploadItem::picked).collect();
        let queue = this.read(cx);
        let items = [queue.items.as_slice(), &added].concat();
        let on_files_added = queue.on_files_added.clone();
        Self::commit(this, items, window, cx);
        if let Some(on_files_added) = on_files_added {
            on_files_added(&added, window, cx);
        }
    }

    fn remove(this: &Entity<Self>, item: &FileUploadItem, window: &mut Window, cx: &mut App) {
        let queue = this.read(cx);
        let mut items = queue.items.clone();
        items.retain(|other| other.id != item.id);
        let on_remove = queue.on_remove.clone();
        Self::commit(this, items, window, cx);
        if let Some(on_remove) = on_remove {
            on_remove(item, window, cx);
        }
    }

    fn retry(this: &Entity<Self>, item: &FileUploadItem, window: &mut Window, cx: &mut App) {
        let item = FileUploadItem {
            error: None,
            progress: 0.,
            status: FileUploadStatus::Uploading,
            ..item.clone()
        };
        let queue = this.read(cx);
        let mut items = queue.items.clone();
        for other in items.iter_mut().filter(|other| other.id == item.id) {
            *other = item.clone();
        }
        let on_retry = queue.on_retry.clone();
        // The button goes, and its neighbor stays.
        if let Some(focus) = queue.stops.row(&item.id) {
            focus.focus(window, cx);
        }
        Self::commit(this, items, window, cx);
        if let Some(on_retry) = on_retry {
            on_retry(&item, window, cx);
        }
    }
}

const ROW: Transition = Transition::tween(0.22, Ease::OUT);
const FAST: Transition = Transition::tween(0.16, Ease::OUT);
const FILL: Transition = Transition::tween(0.28, Ease::OUT);
const CSS_200: Transition = Transition::css(0.2, Ease::TAILWIND);

impl RenderOnce for FileUpload {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reduce = motion::reduced_motion(cx);
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let default_value = std::mem::take(&mut self.default_value);
            let queue = window.use_keyed_state("queue", cx, |_, cx| Queue {
                items: default_value,
                on_change: None,
                on_files_added: None,
                on_files_rejected: None,
                on_remove: None,
                on_retry: None,
                batch: 0,
                max_files: 0,
                disabled: false,
                stops: Stops::new(cx),
            });
            let items = queue.update(cx, |queue, _| {
                if let Some(value) = self.value.take() {
                    queue.items = value;
                }
                queue.on_change = self.on_change.take();
                queue.on_files_added = self.on_files_added.take();
                queue.on_files_rejected = self.on_files_rejected.take();
                queue.on_remove = self.on_remove.take();
                queue.on_retry = self.on_retry.take();
                queue.batch = if self.multiple { usize::MAX } else { 1 };
                queue.max_files = self.max_files.unwrap_or(usize::MAX);
                queue.disabled = self.disabled;
                queue.items.clone()
            });
            let labels = Rc::new(self.labels.clone());
            let rows = window.use_keyed_state("rows", cx, |_, _| Rows::default());
            let dropzone = self.dropzone(items.len(), &queue, window, cx);

            // Rows that leave stay in the list until they are gone.
            let last = window.use_keyed_state("last", cx, |_, _| Vec::<FileUploadItem>::new());
            let keys: Vec<_> = items.iter().map(|item| item.id.clone()).collect();
            let present =
                motion::presence_list("present", &keys, Transition::NONE, ROW, window, cx);
            let shown: Vec<_> = last.update(cx, |last, _| {
                let known: HashMap<_, _> = last
                    .iter()
                    .chain(&items)
                    .map(|item| (&item.id, item))
                    .collect();
                let shown = present.iter().filter_map(|row| {
                    let item = FileUploadItem::clone(known.get(&row.key)?);
                    Some((item, row.presence.open, row.initial))
                });
                let shown: Vec<_> = shown.collect();
                *last = shown.iter().map(|(item, ..)| item.clone()).collect();
                shown
            });

            let ids = shown.iter().map(|(item, ..)| &item.id);
            let focused = queue.update(cx, |queue, cx| {
                queue.stops.follow(ids, window, cx);
                queue.stops.focused(window)
            });
            let sights = window.use_keyed_state("sights", cx, |_, _| Sights::default());
            sights.update(cx, |sights, _| sights.keep(&keys));

            // A screen reader only finds what is built.
            let long = shown.len() > LONG && !window.is_a11y_active();
            let list = shown
                .into_iter()
                .enumerate()
                .map(|(at, (item, open, initial))| {
                    let key = item.id.clone();
                    // Tab goes on to the rows beside the one that has the focus.
                    let wanted = !long
                        || sights.read(cx).was_near(&key)
                        || focused.is_some_and(|focused| focused.abs_diff(at) <= 1);
                    let guess = item.height();
                    let (queue, rows, labels) = (queue.clone(), rows.clone(), labels.clone());
                    near(
                        key.clone(),
                        &sights,
                        wanted,
                        guess,
                        move |known, window, cx| {
                            let initial = initial || known;
                            window.with_id(ElementId::from(key.clone()), |window| {
                                let from = if initial { 1. } else { 0. };
                                let to = if open { 1. } else { 0. };
                                let opacity = animated_from("opacity", from, to, ROW, window, cx);
                                let y = match (initial, open) {
                                    (_, false) => (0., -6.),
                                    (false, true) => (8., 0.),
                                    (true, true) => (0., 0.),
                                };
                                let y = animated_from("y", y.0, y.1, ROW, window, cx);
                                let y = if reduce { 0. } else { y };
                                let row = row(item, open, &queue, &labels, window, cx);
                                gliding(
                                    effect(row).opacity(opacity),
                                    (!reduce).then_some(rows),
                                    &key,
                                    ROW,
                                    Shift::new(y, 1.),
                                )
                                .or_own()
                                .into_any_element()
                            })
                        },
                    )
                });
            let list: Vec<_> = list.collect();

            let mut root = div().id(id).relative().flex().flex_col().gap_3().w_full();
            root.style().refine(&self.style);
            root.child(Rows::probe(&rows)).child(dropzone).child(
                div()
                    .id("list")
                    .role(Role::List)
                    .flex()
                    .flex_col()
                    .gap_2()
                    .children(list),
            )
        })
    }
}

impl FileUpload {
    fn dropzone(
        &self,
        count: usize,
        queue: &Entity<Queue>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let full = self.max_files.is_some_and(|max| count >= max);
        let enabled = !self.disabled && !full;
        let centered = self.variant == FileUploadVariant::Centered;
        let labels = &self.labels;
        let (title, description) = if full {
            let (count, max) = (count.to_string(), self.max_files.unwrap_or_default());
            let max = max.to_string();
            let values = [("count", count.as_str()), ("max", &max)];
            (
                labels.limit_title.clone(),
                fill(&labels.limit_description, &values),
            )
        } else {
            (
                self.title.clone().unwrap_or_else(|| labels.title.clone()),
                self.description
                    .clone()
                    .unwrap_or_else(|| labels.description.clone()),
            )
        };
        let browse = self.browse_label.clone();
        let browse = browse.unwrap_or_else(|| labels.browse.clone());

        window.with_id("dropzone", |window| {
            let intake = window.use_keyed_state("intake", cx, |_, _| Intake::default());
            let dragging = Intake::dragging(&intake, cx) && enabled;
            let pointer = pointer("pointer", window, cx);
            let hovered = pointer.hovered && enabled;
            let border = if dragging {
                theme.foreground
            } else if hovered {
                alpha(theme.foreground, 0.4)
            } else {
                theme.border
            };
            let border = animated("border", border, CSS_200, window, cx);
            let lift = if dragging && !reduce { -2. } else { 0. };
            let lift = animated("lift", lift, FAST, window, cx);
            let pill = if hovered {
                theme.muted
            } else {
                gpui::transparent_black()
            };
            let pill = animated("pill", pill, Transition::CSS, window, cx);
            let focus = queue.read(cx).stops.dropzone(enabled);
            let ringed = crate::interaction::focus_visible("ring", &focus, window, cx) && enabled;

            let bubble = div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(theme.muted)
                .text_color(theme.foreground)
                .map(|this| {
                    if centered {
                        this.size_16()
                            .border_1()
                            .border_color(theme.border)
                            .child(lucide::CLOUD_UPLOAD.px(28.))
                    } else {
                        this.size(px(56.)).child(lucide::CLOUD_UPLOAD.px(24.))
                    }
                });
            let words = div()
                .min_w_0()
                .child(
                    div()
                        .medium()
                        .text_color(theme.foreground)
                        .map(|this| match centered {
                            true => this.type_base(),
                            false => this.type_sm(),
                        })
                        .child(text(title.clone())),
                )
                .child(
                    div()
                        .text_color(theme.muted_foreground)
                        .map(|this| match centered {
                            true => this.mt_1().type_px(12., 20.),
                            false => this.mt_0p5().type_xs(),
                        })
                        .child(text(description.clone())),
                )
                .map(|this| match centered {
                    // Text that is centred in a box of its own width would land on a whole pixel.
                    true => this.w_full().max_w(px(320.)),
                    false => this.flex_1(),
                });
            let pill = div()
                .flex_none()
                .rounded_full()
                .border_1()
                .border_color(theme.border)
                .bg(pill)
                .py_2()
                .type_xs()
                .medium()
                .text_color(theme.foreground)
                .map(|this| match centered {
                    true => this.mt_1().px_4(),
                    false => this.px(px(14.)),
                })
                .child(text(browse).nowrap());

            let mut button = div()
                .id("dropzone")
                .relative()
                .flex()
                .items_center()
                .w_full()
                .rounded(px(16.))
                .border_1()
                .border_color(gpui::transparent_black())
                .bg(theme.background)
                .role(Role::Button)
                .aria_label(title)
                .aria_description(description)
                .track_focus(&focus)
                .map(|this| match centered {
                    true => this
                        .min_h(px(224.))
                        .flex_col()
                        .justify_center()
                        .gap_3()
                        .p_7()
                        .text_center(),
                    false => this.gap_4().p_5().text_left(),
                })
                .when(ringed, |this| {
                    this.child(box_shadow(px(16.), offset_ring(cx)).border(1.))
                })
                .child(
                    // Over the border, which is transparent.
                    div()
                        .absolute()
                        .inset(px(-1.))
                        .child(dashed_border(16., border)),
                )
                .child(effect(bubble).transform(Transform::new().translate(0., lift)))
                .child(words)
                .child(pill);
            button = pointer.track(button);
            let queue = queue.downgrade();
            let add = Rc::new(move |batch, window: &mut Window, cx: &mut App| {
                if let Some(queue) = queue.upgrade() {
                    Queue::add(&queue, batch, window, cx);
                }
            });
            // A full queue refuses files, a disabled one leaves them to what is around it.
            if !self.disabled {
                button = takes_drops(button, &intake, add.clone());
            }
            if enabled {
                let accept = self.accept.clone();
                button = button.cursor(CursorStyle::PointingHand);
                button = opens_dialog(button, &intake, accept, self.multiple, add);
            } else {
                button = button.aria_disabled(true);
            }
            let scale = if pointer.pressed && enabled { 0.99 } else { 1. };
            effect(button)
                .transform(Transform::new().scale(scale))
                .opacity(if enabled { 1. } else { 0.55 })
        })
    }
}

fn row(
    item: FileUploadItem,
    open: bool,
    queue: &Entity<Queue>,
    labels: &FileUploadLabels,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let status = item.status;
    let name = |template: &SharedString| fill(template, &[("name", &item.name)]);

    let mut meta = format!("{} · {}", item.kind(), format_bytes(item.size, 5));
    if status == FileUploadStatus::Error
        && let Some(error) = item.error.as_ref().filter(|error| !error.is_empty())
    {
        meta = format!("{meta} · {error}");
    }
    let failed = status == FileUploadStatus::Error;
    let retry_focus = failed.then(|| queue.update(cx, |queue, cx| queue.stops.first(&item.id, cx)));
    let (retry, remove) = (item.clone(), item.clone());
    let (retried, removed) = (queue.clone(), queue.clone());
    let button = |id: &'static str, label: SharedString, icon: IconElement| {
        RoundButton::new(id, label, icon, 28., cx)
    };
    let retry = failed.then(|| {
        let label = name(&labels.retry);
        let button = button("retry", label.clone(), lucide::ROTATE_CCW.size_3p5());
        let button = button.focus(retry_focus);
        Tooltip::new("retry-tip")
            .label(label)
            .child(button.on_click(move |window, cx| {
                if open {
                    Queue::retry(&retried, &retry, window, cx);
                }
            }))
    });
    let label = name(&labels.remove);
    let remove_button = button("remove", label.clone(), lucide::X.size_3p5());
    let remove_button = remove_button.focus(queue.read(cx).stops.row(&item.id));
    let remove = Tooltip::new("remove-tip")
        .label(label)
        .child(remove_button.on_click(move |window, cx| {
            if open {
                Queue::remove(&removed, &remove, window, cx);
            }
        }));

    let progress = matches!(
        status,
        FileUploadStatus::Uploading | FileUploadStatus::Success
    )
    .then(|| {
        let ratio = item.ratio();
        let transition = match motion::reduced_motion(cx) {
            true => Transition::NONE,
            false => FILL,
        };
        let shown = animated("progress", ratio, transition, window, cx);
        let color = match status {
            FileUploadStatus::Success => theme.success,
            _ => theme.primary,
        };
        let fill = div().size_full().rounded_full().bg(color);
        let fill = effect(fill)
            .transform(Transform::new().scale_xy(shown, 1.))
            .origin(0., 0.5);
        let track = div()
            .id("progress")
            .w_full()
            .h_1p5()
            .rounded_full()
            .bg(theme.muted)
            .role(Role::ProgressIndicator)
            .aria_label(name(&labels.progress))
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(100.)
            .aria_numeric_value(f64::from((ratio * 100.).round()))
            .child(fill);
        div().mt_3().child(effect(track).rounded(px(3.)).clip())
    });

    div()
        .id(item.id.clone())
        .role(Role::ListItem)
        .rounded(px(16.))
        .border_1()
        .border_color(theme.border)
        .bg(theme.background)
        .p_3()
        .flex()
        .items_center()
        .gap_3()
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size_11()
                .rounded_full()
                .bg(theme.muted)
                .text_color(theme.muted_foreground)
                .child(item.icon().size_5()),
        )
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .flex()
                        .items_start()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .min_w_0()
                                .child(
                                    div()
                                        .type_sm()
                                        .medium()
                                        .text_color(theme.foreground)
                                        .child(text(item.name.clone()).id("name").truncate()),
                                )
                                .child(
                                    div()
                                        .mt_0p5()
                                        .type_xs()
                                        .text_color(theme.muted_foreground)
                                        .child(text(meta).id("meta")),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .gap_1()
                                .child(status_icon(status, labels, window, cx))
                                .children(retry)
                                .child(remove),
                        ),
                )
                .children(progress),
        )
}

fn status_icon(
    status: FileUploadStatus,
    labels: &FileUploadLabels,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let reduce = motion::reduced_motion(cx);
    let turn = turn("status", status, FAST, window, cx);
    let label = match status {
        FileUploadStatus::Queued => &labels.queued,
        FileUploadStatus::Uploading => &labels.uploading,
        FileUploadStatus::Success => &labels.success,
        FileUploadStatus::Error => &labels.error,
    };
    let (icon, color) = match turn.shown {
        FileUploadStatus::Queued => (lucide::FILE.size_4(), theme.muted_foreground),
        FileUploadStatus::Uploading => {
            let angle = match reduce {
                true => 0.,
                false => {
                    360. * motion::elapsed_exact("spin", (), Some(0.), window, cx).fract() as f32
                }
            };
            (
                lucide::LOADER_CIRCLE.size_4().rotate(angle),
                theme.foreground,
            )
        }
        FileUploadStatus::Success => {
            let color = if theme.dark {
                palette::EMERALD_400
            } else {
                palette::EMERALD_600
            };
            (lucide::CIRCLE_CHECK.size_4(), color.into())
        }
        FileUploadStatus::Error => (lucide::CIRCLE_ALERT.size_4(), theme.destructive),
    };
    let away = if turn.leaving { -4. } else { 4. };
    let y = if reduce {
        0.
    } else {
        away * (1. - turn.progress)
    };
    let icon = spoken(div().id("status"), label.clone())
        .flex()
        .items_center()
        .justify_center()
        .size_6()
        .text_color(color)
        .child(in_sight(
            !reduce && turn.shown == FileUploadStatus::Uploading,
            icon,
        ));
    effect(icon)
        .transform(Transform::new().translate(0., y))
        .opacity(turn.progress)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(name: &'static str, mime: &'static str) -> FileUploadItem {
        FileUploadItem {
            mime: (!mime.is_empty()).then(|| mime.into()),
            ..FileUploadItem::new("id", name, 1)
        }
    }

    #[test]
    fn kinds_come_from_the_name_and_then_the_type() {
        for (name, mime, kind) in [
            ("a.tar.gz", "", "GZ"),
            ("scan", "application/pdf", "PDF"),
            ("scan.", "image/png", "PNG"),
            ("README", "", "FILE"),
        ] {
            assert_eq!(item(name, mime).kind(), kind);
        }
    }

    #[test]
    fn icons_go_by_the_type_and_then_the_extension() {
        for (name, mime, icon) in [
            ("a.ts", "video/mp2t", lucide::FILE_PLAY),
            ("a.ts", "", lucide::FILE_CODE_CORNER),
            ("A.CSV", "", lucide::FILE_SPREADSHEET),
            ("a", "text/plain", lucide::FILE_TEXT),
            ("a.7z", "", lucide::FILE_ARCHIVE),
            ("a.bin", "", lucide::FILE),
        ] {
            assert!(item(name, mime).icon() == icon, "{name} {mime}");
        }
    }

    #[test]
    fn progress_stays_in_range() {
        let ratio = |progress, status| {
            let item = FileUploadItem {
                progress,
                status,
                ..item("a", "")
            };
            item.ratio()
        };
        assert_eq!(ratio(-5., FileUploadStatus::Uploading), 0.);
        assert_eq!(ratio(250., FileUploadStatus::Uploading), 1.);
        assert_eq!(ratio(f32::NAN, FileUploadStatus::Uploading), 0.);
        assert_eq!(ratio(3., FileUploadStatus::Success), 1.);
    }
}
