//! Files from the system: choosing and dropping them, and what a browser would say about them.

use crate::{format::to_fixed, prelude::*};
use gpui::{Div, DragMoveEvent, Entity, ExternalPaths, Hitbox, PathPromptOptions, Stateful};
use std::{
    fs,
    path::PathBuf,
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

/// A file the user has chosen.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Picked {
    pub path: PathBuf,
    pub name: SharedString,
    pub size: u64,
    pub mime: &'static str,
}

impl Picked {
    fn read(path: PathBuf) -> Result<Self, (PathBuf, FileRejection)> {
        let Ok(data) = fs::metadata(&path) else {
            return Err((path, FileRejection::Unreadable));
        };
        let name = path.file_name().filter(|_| data.is_file());
        let Some(name) = name.map(|name| name.to_string_lossy().into_owned()) else {
            return Err((path, FileRejection::NotAFile));
        };
        Ok(Self {
            size: data.len(),
            mime: mime_type(&name),
            name: name.into(),
            path,
        })
    }

    /// An id no other file gets, also in lists that are kept from one run to the next.
    pub fn id(&self) -> SharedString {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let now = now.map_or(0, |now| now.as_millis());
        format!("{now}-{count}-{}", self.name).into()
    }
}

/// Why files were turned away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileRejection {
    /// Folders, and other things that aren't files.
    NotAFile,
    /// They are gone, or the app isn't allowed to look at them.
    Unreadable,
    /// They were chosen in the dialog although `accept` leaves them out.
    NotAccepted,
    /// Larger than [`max_file_size`](super::AttachmentUpload::max_file_size).
    TooLarge,
    /// There is no room for them, or only one can be added at a time.
    TooMany,
}

pub(super) type OnRejected = Rc<dyn Fn(&[PathBuf], FileRejection, &mut Window, &mut App)>;

/// What the user chose or dropped.
#[derive(Default)]
pub(super) struct Batch {
    pub files: Vec<Picked>,
    refused: Vec<(PathBuf, FileRejection)>,
}

impl Batch {
    fn read(paths: Vec<PathBuf>, accept: &str) -> Self {
        let mut batch = Self::default();
        for path in paths {
            match Picked::read(path) {
                Ok(file) if accepts(accept, &file.name, file.mime) => batch.files.push(file),
                Ok(file) => batch.refuse([file], FileRejection::NotAccepted),
                Err(refused) => batch.refused.push(refused),
            }
        }
        batch
    }

    fn refuse(&mut self, files: impl IntoIterator<Item = Picked>, reason: FileRejection) {
        let files = files.into_iter().map(|file| (file.path, reason));
        self.refused.extend(files);
    }

    /// Keeps the first `room` files. Too large ones among them take up a place, as in beUI.
    pub fn limit(&mut self, room: usize, max_size: u64) {
        let too_many = self.files.split_off(room.min(self.files.len()));
        self.refuse(too_many, FileRejection::TooMany);
        let files = std::mem::take(&mut self.files).into_iter();
        let (files, too_large) = files.partition(|file| file.size <= max_size);
        self.files = files;
        self.refuse(too_large, FileRejection::TooLarge);
    }

    /// Tells the app what was turned away, once for each reason.
    pub fn report(&mut self, handler: Option<&OnRejected>, window: &mut Window, cx: &mut App) {
        let mut refused = std::mem::take(&mut self.refused);
        let Some(handler) = handler else { return };
        refused.sort_by_key(|(_, reason)| *reason as u8);
        for group in refused.chunk_by(|a, b| a.1 == b.1) {
            let paths: Vec<_> = group.iter().map(|(path, _)| path.clone()).collect();
            handler(&paths, group[0].1, window, cx);
        }
    }
}

/// The part of `name` after its last dot.
pub(super) fn extension(name: &str) -> Option<&str> {
    name.rsplit_once('.').map(|(_, extension)| extension)
}

/// The type browsers give a file by its name, or nothing for one they don't know.
fn mime_type(name: &str) -> &'static str {
    let extension = extension(name).unwrap_or_default().to_lowercase();
    match extension.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "svg" => "image/svg+xml",
        "bmp" => "image/bmp",
        "ico" => "image/x-icon",
        "tif" | "tiff" => "image/tiff",
        "heic" => "image/heic",
        "heif" => "image/heif",
        "mp4" => "video/mp4",
        "m4v" => "video/x-m4v",
        "mov" => "video/quicktime",
        "webm" => "video/webm",
        "avi" => "video/x-msvideo",
        "mpg" | "mpeg" => "video/mpeg",
        "mkv" => "video/x-matroska",
        "mp3" => "audio/mpeg",
        "m4a" => "audio/x-m4a",
        "aac" => "audio/aac",
        "wav" => "audio/wav",
        "flac" => "audio/flac",
        "ogg" | "oga" => "audio/ogg",
        "opus" => "audio/opus",
        "aif" | "aiff" => "audio/aiff",
        "txt" => "text/plain",
        "md" | "markdown" => "text/markdown",
        "csv" => "text/csv",
        "css" => "text/css",
        "html" | "htm" => "text/html",
        "js" | "mjs" => "text/javascript",
        "xml" => "text/xml",
        "json" => "application/json",
        "pdf" => "application/pdf",
        "zip" => "application/zip",
        "gz" => "application/gzip",
        "tar" => "application/x-tar",
        "rtf" => "application/rtf",
        "doc" => "application/msword",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xls" => "application/vnd.ms-excel",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "ppt" => "application/vnd.ms-powerpoint",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        _ => "",
    }
}

/// Whether HTML's `accept` lets a file through: extensions, types and `image/*`, with commas.
fn accepts(accept: &str, name: &str, mime: &str) -> bool {
    let mut any = false;
    for rule in accept.split(',').map(str::trim).filter(|r| !r.is_empty()) {
        any = true;
        let rule = rule.to_lowercase();
        let fits = if rule.starts_with('.') {
            name.to_lowercase().ends_with(&rule)
        } else if let Some(kind) = rule.strip_suffix('*') {
            kind == "*/" || mime.starts_with(kind)
        } else {
            mime == rule
        };
        if fits {
            return true;
        }
    }
    !any
}

const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];

/// `units` is how many of `B`, `KB`, `MB`, `GB` and `TB` it may use.
pub(super) fn format_bytes(bytes: u64, units: usize) -> String {
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024. && unit + 1 < units.min(UNITS.len()) {
        value /= 1024.;
        unit += 1;
    }
    let digits = usize::from(value < 10. && unit > 0);
    format!("{} {}", to_fixed(value, digits), UNITS[unit])
}

pub(super) fn format_megabytes(bytes: u64) -> String {
    let megabytes = bytes as f64 / (1024. * 1024.);
    let digits = usize::from(megabytes.fract() != 0.);
    format!("{} MB", to_fixed(megabytes, digits))
}

/// What the user is doing with files over a dropzone.
#[derive(Default)]
pub(super) struct Intake {
    /// The files that are being dragged over it.
    over: Option<ExternalPaths>,
    /// The system's dialog is open.
    choosing: bool,
    /// Where the dropzone is.
    hitbox: Option<Hitbox>,
}

impl Intake {
    /// Whether files are being dragged over the dropzone.
    pub fn dragging(this: &Entity<Self>, cx: &mut App) -> bool {
        // GPUI doesn't say when files leave the window, but then nothing is dragged any more.
        let dragging = cx.has_active_drag();
        this.update(cx, |this, _| {
            this.over = this.over.take().filter(|_| dragging);
            this.over.is_some()
        })
    }
}

pub(super) type Add = Rc<dyn Fn(Batch, &mut Window, &mut App)>;

/// Lets files be dropped on `target`.
pub(super) fn takes_drops(
    target: Stateful<Div>,
    intake: &Entity<Intake>,
    add: Add,
) -> Stateful<Div> {
    let [over, landing, placed, held] = [(); 4].map(|_| intake.clone());
    let land = move |paths: &ExternalPaths, window: &mut Window, cx: &mut App| {
        landing.update(cx, |intake, cx| {
            intake.over = None;
            cx.notify();
        });
        let (paths, add) = (paths.paths().to_vec(), add.clone());
        window
            .spawn(cx, async move |cx| receive(paths, None, add, cx).await)
            .detach();
    };
    // GPUI lets nothing be dropped while the keyboard was used last, and dragging files into the
    // window doesn't count as using the pointer.
    let after_keys = land.clone();
    let after_keys = gpui::canvas(
        move |bounds, window, cx| {
            let hitbox = window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal);
            placed.update(cx, |intake, _| intake.hitbox = Some(hitbox.clone()));
            hitbox
        },
        move |_, hitbox, window, _| {
            window.on_mouse_event(move |event: &gpui::MouseUpEvent, phase, window, cx| {
                if phase != gpui::DispatchPhase::Capture
                    || !window.last_input_was_keyboard()
                    || !cx.has_active_drag()
                    || !hitbox.is_hovered_at(event.position, window)
                {
                    return;
                }
                if let Some(paths) = held.update(cx, |intake, _| intake.over.take()) {
                    cx.stop_active_drag(window);
                    cx.stop_propagation();
                    after_keys(&paths, window, cx);
                }
            });
        },
    );
    target
        .child(after_keys.cover())
        .on_drag_move::<ExternalPaths>(move |event: &DragMoveEvent<ExternalPaths>, window, cx| {
            // Not by the bounds, which something else may cover.
            let hitbox = over.read(cx).hitbox.as_ref();
            let inside = hitbox.is_some_and(|it| it.is_hovered_at(event.event.position, window));
            let paths = inside.then(|| event.drag(cx).clone());
            over.update(cx, |intake, cx| {
                if intake.over.is_some() != inside {
                    intake.over = paths;
                    cx.notify();
                }
            });
        })
        .on_drop::<ExternalPaths>(land)
}

/// Opens the system's dialog when `button` is pressed. `accept` only applies to that, as in a
/// browser.
pub(super) fn opens_dialog(
    button: Stateful<Div>,
    intake: &Entity<Intake>,
    accept: Option<SharedString>,
    multiple: bool,
    add: Add,
) -> Stateful<Div> {
    let intake = intake.clone();
    button.on_click(move |_, window, cx| {
        if intake.update(cx, |intake, _| {
            std::mem::replace(&mut intake.choosing, true)
        }) {
            return;
        }
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple,
            prompt: None,
        });
        let (intake, accept, add) = (intake.downgrade(), accept.clone(), add.clone());
        window
            .spawn(cx, async move |cx| {
                // A dialog that can't be shown counts as one that was cancelled.
                let paths = chosen.await.ok().and_then(Result::ok).flatten();
                intake.update(cx, |intake, _| intake.choosing = false).ok();
                if let Some(paths) = paths {
                    receive(paths, accept, add, cx).await;
                }
            })
            .detach();
    })
}

/// Looks at the files in the background, since they may be on a slow disk. Only at what the system
/// knows about them: what is in them is the app's business.
async fn receive(
    paths: Vec<PathBuf>,
    accept: Option<SharedString>,
    add: Add,
    cx: &mut gpui::AsyncWindowContext,
) {
    let read = async move { Batch::read(paths, accept.as_deref().unwrap_or_default()) };
    let batch = cx.background_executor().spawn(read).await;
    cx.update(|window, cx| add(batch, window, cx)).ok();
}

/// `template` with each `{key}` filled in.
pub(super) fn fill(template: &str, values: &[(&str, &str)]) -> SharedString {
    let mut out = template.to_string();
    for (key, value) in values {
        out = out.replace(&format!("{{{key}}}"), value);
    }
    out.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_read_as_in_beui() {
        for (bytes, shown) in [
            (0, "0 B"),
            (1023, "1023 B"),
            (1024, "1.0 KB"),
            (10_240, "10 KB"),
            (2_800_000, "2.7 MB"),
            (18_400_000, "18 MB"),
            (3 << 40, "3.0 TB"),
        ] {
            assert_eq!(format_bytes(bytes, 5), shown);
        }
        assert_eq!(format_bytes(3 << 40, 4), "3072 GB");
        assert_eq!(format_megabytes(500 << 20), "500 MB");
        assert_eq!(format_megabytes(3 << 19), "1.5 MB");
    }

    #[test]
    fn accept_takes_extensions_types_and_wildcards() {
        let photo = |accept| accepts(accept, "Photo.JPG", mime_type("Photo.JPG"));
        assert!(
            [
                "",
                " , ",
                ".jpg",
                "image/*",
                "image/jpeg",
                ".png, .jpg",
                "*/*"
            ]
            .map(photo)
                == [true; 7]
        );
        assert!(["image/png", ".jpeg", "video/*", "jpg"].map(photo) == [false; 4]);
        assert!(!accepts("image/*", "README", mime_type("README")));
    }

    #[test]
    fn a_batch_is_limited_by_room_and_size() {
        let file = |size: &u64| Picked {
            path: PathBuf::from(format!("/{size}")),
            name: size.to_string().into(),
            size: *size,
            mime: "",
        };
        for (room, kept, large, many) in [
            (4, vec![1, 10], vec![11], vec![]),
            (2, vec![1], vec![11], vec![10]),
            (1, vec![1], vec![], vec![11, 10]),
            (0, vec![], vec![], vec![1, 11, 10]),
        ] {
            let mut batch = Batch::default();
            batch.files.extend([1, 11, 10].iter().map(file));
            batch.limit(room, 10);
            let sizes: Vec<_> = batch.files.iter().map(|file| file.size).collect();
            assert_eq!(sizes, kept);
            let refused = |reason| {
                let refused = batch.refused.iter().filter(move |(_, why)| *why == reason);
                refused.map(|(path, _)| path.clone()).collect::<Vec<_>>()
            };
            let paths =
                |sizes: Vec<u64>| -> Vec<_> { sizes.iter().map(|s| file(s).path).collect() };
            assert_eq!(refused(FileRejection::TooLarge), paths(large));
            assert_eq!(refused(FileRejection::TooMany), paths(many));
        }
    }

    #[test]
    fn templates_are_filled() {
        let filled = fill("{count} of {max}", &[("count", "2"), ("max", "5")]);
        assert_eq!(filled.as_ref(), "2 of 5");
    }
}
