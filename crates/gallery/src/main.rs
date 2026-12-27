//! Every beUI component on show, and the player that compares them with Chrome.
//!
//! ```sh
//! cargo run -p beui-gallery                       # browse
//! cargo run -p beui-gallery -- play <story>       # play its scenario to parity/out
//! cargo run -p beui-gallery -- compare <story>    # compare with Chrome's images there
//! cargo run -p beui-gallery -- audit <story>      # play it with a screen reader connected
//! cargo run --release -p beui-gallery -- measure [<story>..]   # what its frames cost
//! ```

#[allow(dead_code)] // Only some stories play by themselves.
mod autoplay;
mod browser;
#[cfg(any(
    feature = "message",
    feature = "message-bubble",
    feature = "message-scroller"
))]
mod chat_preview;
mod compare;
mod photos;
mod player;
#[allow(dead_code)] // Only some stories can be played again.
mod replay;
mod stories;

use gpui::{AnyElement, App, IntoElement as _, ParentElement as _, Window, div};
use std::path::PathBuf;

/// One of beUI's previews.
pub struct Story {
    /// beUI's own key for it, such as `motion/button-base`.
    pub key: &'static str,
    /// The component it belongs to, which is also its Cargo feature.
    pub unit: &'static str,
    pub category: &'static str,
    pub name: &'static str,
    pub render: fn(&mut Window, &mut App) -> AnyElement,
}

/// What a story that nobody has ported shows.
pub fn not_ported(key: &'static str) -> AnyElement {
    div()
        .child(format!("{key} is not ported"))
        .into_any_element()
}

fn story(key: &str) -> anyhow::Result<&'static Story> {
    stories::STORIES
        .iter()
        .find(|story| story.key == key)
        .ok_or_else(|| anyhow::anyhow!("no story {key}; is its component's feature on?"))
}

/// The folder with scenarios and images.
/// Where scenarios, images and pictures from the web are. parity/film.mjs has its own.
fn parity() -> PathBuf {
    std::env::var_os("PARITY_ROOT").map_or_else(
        || PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity")),
        PathBuf::from,
    )
}

/// Counts allocations for `measure`.
pub static ALLOCATED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
struct Counting;
// SAFETY: Hands everything to the system's allocator.
unsafe impl std::alloc::GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        ALLOCATED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        unsafe { std::alloc::System.alloc(layout) }
    }
    unsafe fn dealloc(&self, at: *mut u8, layout: std::alloc::Layout) {
        unsafe { std::alloc::System.dealloc(at, layout) }
    }
}
#[global_allocator]
static COUNTING: Counting = Counting;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => browser::open(None),
        ["play", key] => player::play(story(key)?)?,
        ["measure", ref keys @ ..] => {
            println!("{}", player::MEASURED);
            for story in stories::STORIES
                .iter()
                .filter(|story| keys.is_empty() || keys.contains(&story.key))
            {
                if let Err(error) = player::measure(story) {
                    println!("{}\tFAILED {error:#}", story.key);
                }
            }
        }
        ["compare", key] => compare::compare(key)?,
        ["audit", key] => player::audit(story(key)?)?,
        [key] => browser::open(Some(story(key)?)),
        _ => anyhow::bail!(
            "usage: beui-gallery [<story> | play <story> | compare <story> | audit <story>]"
        ),
    }
    Ok(())
}
