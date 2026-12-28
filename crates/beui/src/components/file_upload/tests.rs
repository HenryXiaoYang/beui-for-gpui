use super::*;
use crate::prelude::*;
use crate::testing::frames;
use gpui::{
    Context, ExternalPaths, FileDropEvent, Global, Modifiers, Render, TestAppContext,
    VisualTestContext,
};
use std::{fs, path::PathBuf, time::Duration};

#[derive(Default)]
struct Log {
    queue: Vec<FileUploadItem>,
    events: Vec<String>,
    accept: &'static str,
    gone: bool,
    /// Something lies over everything.
    covered: bool,
}

impl Global for Log {}

fn log(cx: &mut App, event: String) {
    cx.global_mut::<Log>().events.push(event);
}

fn log_rejected(paths: &[PathBuf], reason: FileRejection, _: &mut Window, cx: &mut App) {
    log(cx, format!("rejected {} {reason:?}", paths.len()));
}

/// A controlled queue that takes three files.
struct Queue;

impl Render for Queue {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let names = |items: &[FileUploadItem]| {
            let names: Vec<_> = items.iter().map(|item| item.name.to_string()).collect();
            names.join(" ")
        };
        let upload = FileUpload::new("queue")
            .value(cx.global::<Log>().queue.clone())
            .accept(cx.global::<Log>().accept)
            .max_files(3)
            .on_change(move |items, _, cx| {
                cx.global_mut::<Log>().queue = items.to_vec();
                log(cx, format!("change {}", names(items)));
            })
            .on_files_added(move |items, _, cx| {
                assert!(items.iter().all(|item| {
                    item.path.is_some() && item.status == FileUploadStatus::Uploading
                }));
                log(cx, format!("added {}", names(items)));
            })
            .on_files_rejected(log_rejected)
            .on_retry(|item, _, cx| log(cx, format!("retry {} {}", item.name, item.progress)))
            .on_remove(|item, _, cx| log(cx, format!("remove {}", item.name)));
        let window_wide = div()
            .id("window")
            .size_full()
            .on_drop::<ExternalPaths>(|_, _, cx| log(cx, "window".into()))
            .child(upload)
            .when(cx.global::<Log>().covered, |this| {
                this.child(div().absolute().inset_0().occlude())
            });
        crate::interaction::browser_focus(div().size_full().child(window_wide), window, cx)
    }
}

/// Attachments that keep themselves, of which three fit and none may be larger than ten bytes.
struct Attachments;

impl Render for Attachments {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let list = AttachmentUpload::new("list")
            .max_files(3)
            .max_file_size(10)
            .on_files_added(|items, _, cx| {
                let kinds: Vec<_> = items.iter().map(|item| item.kind).collect();
                log(cx, format!("added {kinds:?}"));
            })
            .on_files_rejected(log_rejected)
            .on_remove(|item, _, cx| log(cx, format!("remove {}", item.name)));
        let gone = cx.global::<Log>().gone;
        let root = div().size_full().when(!gone, |this| this.child(list));
        crate::interaction::browser_focus(root, window, cx)
    }
}

fn stage<V: Render>(view: V, log: Log, cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(log);
    });
    let (_, cx) = cx.add_window_view(|_, _| view);
    frames(cx, 1);
    cx
}

fn events(cx: &mut VisualTestContext) -> Vec<String> {
    cx.run_until_parked();
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Log>().events))
}

/// Presses keys, the last of which is Enter, and lets that one go.
fn keys(keys: &str, cx: &mut VisualTestContext) {
    cx.simulate_keystrokes(keys);
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
}

/// Files of these sizes in a folder of their own, and that folder last.
fn files(test: &str, files: &[(&str, usize)]) -> Vec<PathBuf> {
    let folder = std::env::temp_dir().join(format!("beui-{test}-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let mut paths = Vec::new();
    for (name, size) in files {
        let path = folder.join(name);
        fs::write(&path, vec![0; *size]).unwrap();
        paths.push(path);
    }
    paths.push(folder);
    paths
}

fn drop_files(paths: &[PathBuf], cx: &mut VisualTestContext) {
    let position = point(px(100.), px(40.));
    cx.simulate_event(FileDropEvent::Entered {
        position,
        paths: ExternalPaths(paths.iter().cloned().collect()),
    });
    cx.simulate_event(FileDropEvent::Pending { position });
    cx.simulate_event(FileDropEvent::Submit { position });
}

#[gpui::test]
fn dropped_files_fill_the_queue(cx: &mut TestAppContext) {
    let log = Log {
        queue: vec![FileUploadItem::new("old", "old", 1)],
        // Only the dialog minds this.
        accept: ".zip",
        ..Log::default()
    };
    let cx = stage(Queue, log, cx);
    let mut paths = files("drop", &[("a.png", 1), ("b.txt", 2), ("c", 3)]);
    paths.insert(1, "/gone/before/it/was/dropped".into());
    drop_files(&paths, cx);
    let expected = [
        "rejected 1 NotAFile",
        "rejected 1 Unreadable",
        "rejected 1 TooMany",
        "change old a.png b.txt",
        "added a.png b.txt",
    ];
    assert_eq!(events(cx), expected);
    let added = cx.update(|_, cx| cx.global::<Log>().queue[1].clone());
    assert_eq!((added.size, added.mime.as_deref()), (1, Some("image/png")));
    // It is full.
    drop_files(&files("drop", &[("d", 1)])[..1], cx);
    assert_eq!(events(cx), ["rejected 1 TooMany"]);
    cx.simulate_click(point(px(100.), px(40.)), Modifiers::default());
    assert!(events(cx).is_empty() && !cx.did_prompt_for_paths());
}

#[gpui::test]
fn chosen_files_are_checked(cx: &mut TestAppContext) {
    let accept = "image/*";
    let log = Log {
        accept,
        ..Log::default()
    };
    let cx = stage(Queue, log, cx);
    let paths = files("choose", &[("a.txt", 1), ("b.png", 1)]);
    let at = point(px(100.), px(40.));
    cx.simulate_click(at, Modifiers::default());
    assert!(cx.did_prompt_for_paths());
    // The dialog is open already.
    cx.simulate_click(at, Modifiers::default());
    cx.simulate_path_prompt_response(|options| {
        assert!(options.multiple && options.files && !options.directories);
        Some(paths)
    });
    let expected = [
        "rejected 1 NotAFile",
        "rejected 1 NotAccepted",
        "change b.png",
        "added b.png",
    ];
    assert_eq!(events(cx), expected);
    assert!(!cx.did_prompt_for_paths());
    // Cancelled, and then from the keyboard.
    cx.simulate_click(at, Modifiers::default());
    cx.simulate_path_prompt_response(|_| None);
    assert!(events(cx).is_empty());
    keys("enter", cx);
    assert!(cx.did_prompt_for_paths());
}

#[gpui::test]
fn files_are_retried_and_removed_from_the_keyboard(cx: &mut TestAppContext) {
    let failed = |name: &'static str| FileUploadItem {
        status: FileUploadStatus::Error,
        progress: 40.,
        ..FileUploadItem::new(name, name, 1)
    };
    let log = Log {
        queue: vec![failed("a"), failed("b")],
        ..Log::default()
    };
    let cx = stage(Queue, log, cx);
    // Past the dropzone. The button goes as the file is tried again, and the focus moves on.
    keys("tab tab enter", cx);
    frames(cx, 20);
    assert_eq!(events(cx), ["change a b", "retry a 0"]);
    keys("enter", cx);
    frames(cx, 20);
    assert_eq!(events(cx), ["change b", "remove a"]);
    keys("enter", cx);
    frames(cx, 20);
    assert_eq!(events(cx), ["change ", "remove b"]);
    // Only the dropzone is left.
    keys("enter", cx);
    assert!(cx.did_prompt_for_paths());
}

#[gpui::test]
fn attachments_are_sorted_out(cx: &mut TestAppContext) {
    let cx = stage(Attachments, Log::default(), cx);
    let names = [
        ("a.png", 1),
        ("b.mp3", 11),
        ("c.mp3", 9),
        ("d", 1),
        ("e", 1),
    ];
    drop_files(&files("attach", &names), cx);
    let expected = [
        "rejected 1 NotAFile",
        "rejected 1 TooLarge",
        "rejected 2 TooMany",
        "added [Image, Audio]",
    ];
    assert_eq!(events(cx), expected);
    // Nothing can be removed until it has been uploaded.
    frames(cx, 30);
    keys("tab tab tab enter", cx);
    frames(cx, 100);
    assert!(events(cx).is_empty());
    // Also right after a key was pressed.
    drop_files(&files("attach-more", &[("f", 1), ("g", 1)]), cx);
    let expected = ["rejected 1 NotAFile", "rejected 1 TooMany", "added [File]"];
    assert_eq!(events(cx), expected);
}

#[gpui::test]
fn a_list_that_is_gone_removes_nothing(cx: &mut TestAppContext) {
    let cx = stage(Attachments, Log::default(), cx);
    drop_files(&files("gone", &[("a.txt", 1)]), cx);
    frames(cx, 130);
    events(cx);
    // Dropzone, then the row's remove button, which lingers.
    keys("tab tab enter", cx);
    frames(cx, 10);
    assert!(events(cx).is_empty());
    frames(cx, 30);
    assert_eq!(events(cx), ["remove a.txt"]);
    // The focus stayed with the row, and is now on the dropzone.
    keys("enter", cx);
    assert!(cx.did_prompt_for_paths());
    cx.simulate_path_prompt_response(|_| None);

    drop_files(&files("gone", &[("b.txt", 1)]), cx);
    frames(cx, 130);
    events(cx);
    keys("tab enter", cx);
    cx.update(|window, cx| {
        cx.global_mut::<Log>().gone = true;
        window.refresh();
    });
    frames(cx, 60);
    assert!(events(cx).is_empty());
}

#[gpui::test]
fn a_drop_reaches_the_dropzone_or_what_is_around_it(cx: &mut TestAppContext) {
    let cx = stage(Queue, Log::default(), cx);
    let paths = &files("nested", &[("a", 1)])[..1];
    let added = ["change a", "added a"];
    drop_files(paths, cx);
    assert_eq!(events(cx), added);
    cx.update(|window, cx| {
        cx.global_mut::<Log>().queue.clear();
        window.refresh();
    });
    // GPUI takes the pointer for out of use after a key.
    cx.simulate_keystrokes("tab");
    drop_files(paths, cx);
    assert_eq!(events(cx), added);
    cx.update(|window, cx| {
        cx.global_mut::<Log>().queue.clear();
        cx.global_mut::<Log>().covered = true;
        window.refresh();
    });
    cx.run_until_parked();
    for press in [false, true] {
        if press {
            cx.simulate_keystrokes("tab");
        }
        drop_files(paths, cx);
        assert!(!events(cx).iter().any(|event| event.contains("added")));
    }
}

#[gpui::test]
fn any_number_and_size_of_files_is_taken(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let (_, cx) = {
        let seen = seen.clone();
        cx.add_window_view(move |_, _| Many(seen))
    };
    frames(cx, 1);
    let names: Vec<_> = (0..198)
        .map(|n| match n {
            0 => "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467} \u{1f389}.png".to_string(),
            1 => format!("{}.pdf", "long name ".repeat(24)),
            _ => format!("{n}.txt"),
        })
        .collect();
    let names: Vec<_> = names.iter().map(|name| (name.as_str(), 1)).collect();
    let mut paths = files("many", &names);
    // Five gigabytes that take no room on the disk.
    let huge = paths.pop().unwrap().join("huge.png");
    fs::File::create(&huge).unwrap().set_len(5 << 30).unwrap();
    paths.extend([huge.clone(), huge.clone()]);
    drop_files(&paths, cx);
    frames(cx, 3);
    fs::remove_file(huge).unwrap();
    let seen = seen.borrow();
    assert_eq!(seen.len(), 200);
    assert_eq!(seen[199].size, Some(5 << 30));
    let ids: std::collections::HashSet<_> = seen.iter().map(|item| item.id.clone()).collect();
    assert_eq!(ids.len(), 200);
}

/// Attachments without limits.
struct Many(std::rc::Rc<std::cell::RefCell<Vec<AttachmentUploadItem>>>);

impl Render for Many {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let seen = self.0.clone();
        AttachmentUpload::new("list")
            .max_files(1000)
            .max_file_size(u64::MAX)
            .on_files_added(move |items, _, _| *seen.borrow_mut() = items.to_vec())
    }
}

/// An app that uploads: each file for as many steps of 100ms as it has bytes. It fails when the
/// file has gone.
#[derive(Default)]
struct Uploader {
    files: Vec<FileUploadItem>,
    tasks: std::collections::HashMap<SharedString, gpui::Task<()>>,
}

impl Uploader {
    fn upload(&mut self, file: &FileUploadItem, cx: &mut Context<Self>) {
        let (id, path, size) = (file.id.clone(), file.path.clone().unwrap(), file.size);
        let task = cx.spawn(async move |this, cx| {
            for step in 1..=size {
                let timer = cx.background_executor().timer(Duration::from_millis(100));
                timer.await;
                let gone = !path.exists();
                let update = this.update(cx, |this, cx| {
                    let file = this.files.iter_mut().find(|file| file.id == id);
                    let file = file.expect("a file that was removed is not uploaded");
                    file.progress = step as f32 / size as f32 * 100.;
                    if gone {
                        file.status = FileUploadStatus::Error;
                        file.error = Some("The file is gone".into());
                    } else if step == size {
                        file.status = FileUploadStatus::Success;
                    }
                    cx.notify();
                });
                if gone || update.is_err() {
                    return;
                }
            }
        });
        self.tasks.insert(file.id.clone(), task);
    }
}

impl Render for Uploader {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let upload = FileUpload::new("queue")
            .value(self.files.clone())
            .on_files_added(cx.listener(|this, added: &[FileUploadItem], _, cx| {
                this.files.extend_from_slice(added);
                added.iter().for_each(|file| this.upload(file, cx));
                cx.notify();
            }))
            .on_retry(cx.listener(|this, again: &FileUploadItem, _, cx| {
                for file in this.files.iter_mut().filter(|file| file.id == again.id) {
                    file.clone_from(again);
                }
                this.upload(again, cx);
                cx.notify();
            }))
            .on_remove(cx.listener(|this, removed: &FileUploadItem, _, cx| {
                this.files.retain(|file| file.id != removed.id);
                this.tasks.remove(&removed.id);
                cx.notify();
            }));
        crate::interaction::browser_focus(div().size_full().child(upload), window, cx)
    }
}

#[gpui::test]
fn an_app_uploads_fails_retries_and_cancels(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let (app, cx) = cx.add_window_view(|_, _| Uploader::default());
    frames(cx, 1);
    let paths = files("uploads", &[("short", 2), ("lost", 4), ("long", 90)]);
    drop_files(&paths[..3], cx);
    fs::remove_file(&paths[1]).unwrap();
    frames(cx, 30);
    let states = |cx: &mut VisualTestContext| {
        app.read_with(cx, |app, _| {
            let states = app
                .files
                .iter()
                .map(|file| (file.status, file.error.is_some()));
            states.collect::<Vec<_>>()
        })
    };
    use FileUploadStatus::{Error, Success, Uploading};
    assert_eq!(
        states(cx),
        [(Success, false), (Error, true), (Uploading, false)]
    );
    // Past the dropzone and the first row: tried again, now that the file is back.
    fs::write(&paths[1], [0; 4]).unwrap();
    keys("tab tab tab enter", cx);
    assert_eq!(states(cx)[1], (Uploading, false));
    frames(cx, 40);
    assert_eq!(states(cx)[1], (Success, false));
    // The last one is cancelled halfway.
    keys("tab enter", cx);
    frames(cx, 40);
    assert_eq!(states(cx), [(Success, false); 2]);
}

fn reads_out(words: &str, cx: &mut VisualTestContext) -> bool {
    cx.simulate_accessibility_activation();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let tree = cx.update(|window, _| window.debug_a11y_tree_json());
    tree.unwrap().contains(words)
}

#[gpui::test]
fn a_picture_that_cannot_be_shown_can_be_closed(cx: &mut TestAppContext) {
    let cx = stage(Attachments, Log::default(), cx);
    drop_files(&files("broken", &[("broken.png", 1)])[..1], cx);
    frames(cx, 130);
    assert!(!reads_out("Close image preview", cx));
    // Past the dropzone. The dialog has the focus then, on its close button.
    keys("tab tab enter", cx);
    frames(cx, 5);
    assert!(reads_out("Preview of broken.png", cx));
    keys("enter", cx);
    frames(cx, 60);
    assert!(!reads_out("Preview of broken.png", cx));
    // Back on the thumbnail.
    keys("tab enter", cx);
    frames(cx, 40);
    assert_eq!(events(cx), ["added [Image]", "remove broken.png"]);
}

/// A queue as long as `names`, in a page that scrolls.
struct Long(Vec<FileUploadItem>, gpui::ScrollHandle);

impl Render for Long {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.weak_entity();
        let upload =
            FileUpload::new("queue")
                .value(self.0.clone())
                .on_change(move |items, _, cx| {
                    let items = items.to_vec();
                    this.update(cx, |this, _| this.0 = items).unwrap();
                });
        let page = div().id("page").size_full().overflow_y_scroll();
        let page = page.track_scroll(&self.1).child(upload);
        crate::interaction::browser_focus(div().size_full().child(page), window, cx)
    }
}

#[gpui::test]
fn of_a_thousand_files_only_those_near_the_view_are_built(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let file = |n: usize| {
        FileUploadItem::new(n.to_string(), format!("{n}."), 1).status(match n % 2 {
            0 => FileUploadStatus::Uploading,
            _ => FileUploadStatus::Error,
        })
    };
    let (page, cx) = cx.add_window_view(|_, _| {
        let scroll = gpui::ScrollHandle::new();
        Long((0..1000).map(file).collect(), scroll)
    });
    cx.simulate_resize(size(px(600.), px(600.)));
    frames(cx, 30);
    let built = |cx: &mut VisualTestContext| {
        BUILT.take();
        cx.update(|window, _| window.refresh());
        frames(cx, 1);
        let rows: std::collections::BTreeSet<usize> = BUILT.take().into_iter().collect();
        rows.into_iter().collect::<Vec<_>>()
    };
    let rows = built(cx);
    assert!(rows.starts_with(&[0, 1, 2]) && rows.len() < 20, "{rows:?}");
    // The page is as long as with all of them, and they are there as it gets to them.
    let scroll = page.read_with(cx, |page, _| page.1.clone());
    let all = 98. + 12. + 500. * (82. + 70.) + 999. * 8.;
    assert_eq!(scroll.max_offset().y, px(all - 600.));
    scroll.scroll_to_bottom();
    cx.update(|window, _| window.refresh());
    frames(cx, 1);
    let rows = built(cx);
    assert!(rows.ends_with(&[998, 999]) && rows.len() < 20, "{rows:?}");
    // The keyboard reaches each: from the dropzone past one button in half of them and two in the
    // others, to the hundredth.
    scroll.set_offset(point(px(0.), px(0.)));
    for _ in 0..152 {
        cx.simulate_keystrokes("tab");
        frames(cx, 1);
    }
    keys("enter", cx);
    let gone = |page: &Long| !page.0.iter().any(|file| file.id == "100");
    assert!(page.read_with(cx, |page, _| page.0.len() == 999 && gone(page)));
}

#[gpui::test]
fn a_screen_reader_finds_every_file(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let files = (0..100).map(|n| FileUploadItem::new(n.to_string(), format!("{n}."), 1));
    let files: Vec<_> = files.collect();
    let (_, cx) = cx.add_window_view(|_, _| Long(files, gpui::ScrollHandle::new()));
    cx.simulate_resize(size(px(600.), px(600.)));
    frames(cx, 30);
    let tree = crate::aria::testing::tree(cx);
    assert_eq!(tree.matches("Remove ").count(), 100);
}

thread_local! {
    /// The rows that were built, by their id.
    pub(super) static BUILT: std::cell::RefCell<Vec<usize>> = const { std::cell::RefCell::new(Vec::new()) };
}
