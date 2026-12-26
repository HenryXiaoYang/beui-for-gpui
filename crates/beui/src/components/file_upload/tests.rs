use super::*;
use crate::prelude::*;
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
}

impl Global for Log {}

fn log(cx: &mut App, event: String) {
    cx.global_mut::<Log>().events.push(event);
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
            .on_value_change(move |items, _, cx| {
                cx.global_mut::<Log>().queue = items.to_vec();
                log(cx, format!("change {}", names(items)));
            })
            .on_files_added(move |items, _, cx| {
                assert!(items.iter().all(|item| {
                    item.path.is_some() && item.status == FileUploadStatus::Uploading
                }));
                log(cx, format!("added {}", names(items)));
            })
            .on_retry(|item, _, cx| log(cx, format!("retry {} {}", item.name, item.progress)))
            .on_remove(|item, _, cx| log(cx, format!("remove {}", item.name)));
        crate::interaction::browser_focus(div().size_full().child(upload), window, cx)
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
            .on_files_rejected(|paths, reason, _, cx| {
                log(cx, format!("rejected {} {reason:?}", paths.len()));
            })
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

fn frames(cx: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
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
    drop_files(&files("drop", &[("a.png", 1), ("b.txt", 2), ("c", 3)]), cx);
    let expected = ["change old a.png b.txt", "added a.png b.txt"];
    assert_eq!(events(cx), expected);
    let added = cx.update(|_, cx| cx.global::<Log>().queue[1].clone());
    assert_eq!((added.size, added.mime.as_deref()), (1, Some("image/png")));
    // It is full.
    drop_files(&files("drop", &[("d", 1)]), cx);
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
    assert_eq!(events(cx), ["change b.png", "added b.png"]);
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
    // Past the dropzone. The button goes as the file is tried again.
    keys("tab tab enter", cx);
    frames(cx, 20);
    assert_eq!(events(cx), ["change a b", "retry a 0"]);
    // The focus went with it.
    keys("tab tab enter", cx);
    assert_eq!(events(cx), ["change b", "remove a"]);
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
        "rejected 1 TooLarge",
        "rejected 2 MaxFiles",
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
    assert_eq!(events(cx), ["rejected 1 MaxFiles", "added [File]"]);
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

    drop_files(&files("gone", &[("b.txt", 1)]), cx);
    frames(cx, 130);
    events(cx);
    keys("tab tab enter", cx);
    cx.update(|window, cx| {
        cx.global_mut::<Log>().gone = true;
        window.refresh();
    });
    frames(cx, 60);
    assert!(events(cx).is_empty());
}
