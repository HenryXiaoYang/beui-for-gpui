use crate::marker::{self, Marker};
use gpui::{Canvas, ContentMask, Styled as _, Window, canvas};
use std::rc::Rc;

/// The pixels of a window at one moment, on the GPU.
pub(crate) struct Picture {
    /// In device pixels.
    pub size: [f32; 2],
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    pub texture: crate::backend::Texture,
}

/// The frame a window last showed, from [`snapshot`]. Clones share one picture, which is freed
/// with the last of them.
#[derive(Clone)]
pub struct Snapshot(Option<Rc<Picture>>);

/// Keeps the frame that `window` shows now, for a transition from it to the next one as with the
/// browser's `document.startViewTransition`.
///
/// Take it before changing what the window shows, and show it on top from the next frame on:
///
/// ```
/// use beui_enhance::{Snapshot, effect, snapshot};
/// use gpui::{IntoElement, Styled as _, Window, black, deferred, div, px, relative};
///
/// fn before_change(window: &Window) -> Snapshot {
///     snapshot(window)
/// }
///
/// /// The old frame, of which the part above `progress` is gone.
/// fn wipe(old: &Snapshot, progress: f32) -> impl IntoElement {
///     let mask = div().absolute().inset_0().top(relative(progress)).bg(black());
///     deferred(effect(old.picture().absolute().top(px(0.)).left(px(0.))).mask(mask))
/// }
/// ```
///
/// This copies the frame on the GPU, which costs as much memory as the window has pixels until
/// the snapshot is dropped. Without the effects renderer the snapshot is empty and shows nothing,
/// so the change happens at once.
pub fn snapshot(window: &Window) -> Snapshot {
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    let picture = crate::backend::last_picture(window)
        .inspect_err(|error| log::error!("taking a snapshot of a window: {error:#}"))
        .ok();
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    let picture = {
        let _ = window;
        None
    };
    Snapshot(picture.map(Rc::new))
}

impl Snapshot {
    /// An element that shows the picture, as large as its parent unless styled otherwise.
    ///
    /// The picture always lines up with the window, pixel for pixel, and the element shows the
    /// part of it that lies in its box. In a window that has been resized since, it shows nothing,
    /// as browsers skip a view transition then.
    pub fn picture(&self) -> Canvas<()> {
        let picture = self.0.as_ref().map(Rc::downgrade);
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let Some(picture) = picture else { return };
                let Some(size) = picture.upgrade().map(|picture| picture.size) else {
                    return;
                };
                let now = window.viewport_size();
                let now = [now.width, now.height].map(|v| f32::from(v) * window.scale_factor());
                // Backends round fractional sizes differently.
                if (0..2).any(|axis| (now[axis] - size[axis]).abs() > 1.) {
                    return;
                }
                let mask = Some(ContentMask { bounds });
                window.with_content_mask(mask, |window| {
                    marker::paint(window, Marker::Picture(picture));
                });
            },
        )
        .size_full()
    }
}
