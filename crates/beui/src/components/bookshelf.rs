//! A shelf of books that turn to show their covers.

mod scene;
mod sounds;

use crate::{
    interaction::{DragEvent, DragPhase, draggable, focus_visible},
    prelude::*,
};
use gpui::{ClickEvent, CursorStyle, Entity, FocusHandle, ImageSource, MouseMoveEvent, Rgba, Role};
use scene::{Dimensions, Finish, Frame, Planes, Pose};
use std::rc::Rc;

/// A book of a [`Bookshelf`].
#[derive(Clone)]
pub struct BookshelfBook {
    id: SharedString,
    title: SharedString,
    author: Option<SharedString>,
    color: Hsla,
    text_color: Option<Hsla>,
    cover_image: Option<ImageSource>,
    thickness: f32,
}

impl BookshelfBook {
    /// `id` is the book's name in [`Bookshelf::value`], and must be unique on its shelf. `color` is
    /// that of the cloth.
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        color: impl Into<Hsla>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            author: None,
            color: color.into(),
            text_color: None,
            cover_image: None,
            thickness: 40.,
        }
    }

    /// Printed on the spine and cover, and part of the book's accessible name.
    pub fn author(mut self, author: impl Into<SharedString>) -> Self {
        self.author = Some(author.into());
        self
    }

    /// The color of the print. Black or white by default, whichever reads better on the cloth.
    pub fn text_color(mut self, color: impl Into<Hsla>) -> Self {
        self.text_color = Some(color.into());
        self
    }

    /// The front cover. Without one, the title and author are printed on it.
    pub fn cover_image(mut self, image: impl Into<ImageSource>) -> Self {
        self.cover_image = Some(image.into());
        self
    }

    /// Width of the spine in pixels. 40 by default.
    pub fn thickness(mut self, thickness: impl Into<Pixels>) -> Self {
        self.thickness = f32::from(thickness.into());
        self
    }
}

type OnChange = Rc<dyn Fn(Option<&SharedString>, &mut Window, &mut App)>;
type BookName = fn(&str, Option<&str>) -> SharedString;

/// A shelf of book spines. Pressing one pulls the book out and turns it to show its cover, while
/// the others make room.
///
/// Arrow keys, Home and End move along the shelf, and take the open book along; Escape puts it
/// back. The shelf gets smaller to fit its width, and one with an open book that still doesn't fit
/// can be dragged or scrolled sideways.
///
/// ```
/// # use beui::{bookshelf::{Bookshelf, BookshelfBook}, prelude::*};
/// Bookshelf::new("shelf")
///     .default_value("walden")
///     .book(BookshelfBook::new("walden", "Walden", rgb(0x5b6248)).author("Henry David Thoreau"))
///     .book(BookshelfBook::new("the-prince", "The Prince", rgb(0xd9a93f)).thickness(30.));
/// ```
#[derive(IntoElement)]
pub struct Bookshelf {
    id: ElementId,
    books: Vec<BookshelfBook>,
    value: Option<Option<SharedString>>,
    default_value: Option<SharedString>,
    on_change: Option<OnChange>,
    height: f32,
    cover_ratio: f32,
    gap: f32,
    open_gap: f32,
    tilt: bool,
    sound: bool,
    aria_label: SharedString,
    book_name: BookName,
    style: StyleRefinement,
}

impl Bookshelf {
    /// Starts empty. `id` must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            books: Vec::new(),
            value: None,
            default_value: None,
            on_change: None,
            height: 300.,
            cover_ratio: 0.68,
            gap: 3.,
            open_gap: 16.,
            tilt: true,
            sound: false,
            aria_label: "Bookshelf".into(),
            book_name: |title, author| match author {
                Some(author) => format!("{title} by {author}").into(),
                None => SharedString::from(title.to_string()),
            },
            style: StyleRefinement::default(),
        }
    }

    /// Adds a book at the right end of the shelf.
    pub fn book(mut self, book: BookshelfBook) -> Self {
        self.books.push(book);
        self
    }

    /// Adds books at the right end of the shelf, from left to right.
    pub fn books(mut self, books: impl IntoIterator<Item = BookshelfBook>) -> Self {
        self.books.extend(books);
        self
    }

    /// The id of the open book, or `None`, for keeping it yourself. Pair it with
    /// [`on_change`](Self::on_change).
    pub fn value(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.value = Some(id.map(Into::into));
        self
    }

    /// The book that is open at first.
    pub fn default_value(mut self, id: impl Into<SharedString>) -> Self {
        self.default_value = Some(id.into());
        self
    }

    /// Called with the id of the book that opened, or `None` when one was put back.
    pub fn on_change(
        mut self,
        handler: impl Fn(Option<&SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Height of the books in pixels. 300 by default.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = f32::from(height.into());
        self
    }

    /// Width of the covers as a fraction of their height. 0.68 by default.
    pub fn cover_ratio(mut self, ratio: f32) -> Self {
        self.cover_ratio = ratio;
        self
    }

    /// Pixels between closed books. 3 by default.
    pub fn gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.gap = f32::from(gap.into());
        self
    }

    /// Pixels on each side of the open book. 16 by default.
    pub fn open_gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.open_gap = f32::from(gap.into());
        self
    }

    /// Whether the open cover leans toward the mouse. It does by default, but not with reduced
    /// motion.
    pub fn tilt(mut self, tilt: bool) -> Self {
        self.tilt = tilt;
        self
    }

    /// Plays a slide as a book comes out or goes back, and a soft tap as the mouse runs along the
    /// spines.
    pub fn sound(mut self, sound: bool) -> Self {
        self.sound = sound;
        self
    }

    /// Names the shelf for assistive technology. "Bookshelf" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = label.into();
        self
    }

    /// Makes a book's accessible name from its title and author. "Walden by Henry David Thoreau"
    /// by default.
    pub fn book_name(mut self, name: BookName) -> Self {
        self.book_name = name;
        self
    }
}

impl Styled for Bookshelf {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

// Opening pulls the book forward first and turns it a beat later. Closing turns it back first and
// pushes it in a beat later, so that the exit mirrors the entry.
const PULL: Transition = Transition::tween(0.42, Ease::OUT);
const TURN: Transition = Transition::tween(TURN_SECONDS, Ease::OUT);
const TURN_SECONDS: f32 = 0.5;
const LAG: f32 = 0.08;
const FADE: Transition = Transition::tween(0.2, Ease::OUT);
/// How far the open book comes toward the viewer, past the spines.
const PULL_DEPTH: f32 = 40.;
/// A hovered book is lifted, brought forward and tipped, as if a finger hooked its top.
const HOVER: [f32; 3] = [-8., 10., -5.];
/// The largest lean of the open cover toward the mouse, in degrees.
const MAX_TILT: f32 = 6.;
/// How dark a face is that is turned side-on to the viewer.
const SIDE_SHADE: f32 = 0.5;
/// A drag starts after this many pixels, so that a tap stays a tap.
const DRAG_SLOP: f32 = 6.;
/// How far a released drag glides: its speed times this.
const FLING: f32 = 0.22;
/// Past either end, the row follows the pointer at this fraction.
const RUBBER: f32 = 0.3;
/// Room above and below the books, for the open one coming forward and its shadow.
const HEADROOM: f32 = 32.;
/// A fast sweep along the spines stays a texture instead of a buzz.
const MIN_TAP_GAP: f64 = 0.045;

/// What to print with on a color.
fn readable_text(color: Hsla) -> Hsla {
    let Rgba { r, g, b, .. } = color.into();
    if 0.2126 * r + 0.7152 * g + 0.0722 * b > 0.55 {
        rgb(0x1c1917).into()
    } else {
        rgb(0xfafaf9).into()
    }
}

/// Where books stand, from the left end of the row.
#[derive(Clone, Debug, PartialEq)]
struct Row {
    slots: Vec<f32>,
    width: f32,
}

impl Row {
    fn new(shelf: &Bookshelf, open: Option<usize>, cover: f32) -> Self {
        let mut slots = Vec::with_capacity(shelf.books.len());
        let mut x = 0.;
        for (i, book) in shelf.books.iter().enumerate() {
            if i > 0 {
                let beside_open = open == Some(i) || open == Some(i - 1);
                x += if beside_open {
                    shelf.open_gap
                } else {
                    shelf.gap
                };
            }
            slots.push(x);
            x += if open == Some(i) {
                cover
            } else {
                book.thickness
            };
        }
        Self { slots, width: x }
    }
}

/// How far a drag has moved the row.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Pan {
    from: f32,
    to: f32,
    since: f64,
}

impl Pan {
    fn at(&self, now: f64) -> f32 {
        let t = Ease::OUT.at((now - self.since) as f32 / TURN_SECONDS);
        self.from + (self.to - self.from) * t
    }

    fn moves(&self, now: f64) -> bool {
        self.from != self.to && now - self.since < f64::from(TURN_SECONDS)
    }

    fn set(&mut self, to: f32) {
        (self.from, self.to) = (to, to);
    }

    fn glide(&mut self, to: f32, now: f64, reduced: bool) {
        self.from = if reduced { to } else { self.at(now) };
        self.to = to;
        self.since = now;
    }
}

/// How far the row can be dragged, and how much it is scaled down.
#[derive(Clone, Copy, Debug, PartialEq)]
struct PanRange {
    min: f32,
    max: f32,
    fit: f32,
}

impl PanRange {
    /// Where a drag to `raw` ends up.
    fn resist(&self, raw: f32) -> f32 {
        let inside = raw.min(self.max).max(self.min);
        inside + (raw - inside) * RUBBER
    }

    fn clamp(&self, pan: f32) -> f32 {
        pan.min(self.max).max(self.min)
    }
}

#[derive(Clone, Copy, Debug)]
struct Drag {
    pan: f32,
    dragging: bool,
    last: (f32, f64),
    velocity: f32,
}

struct Shelf {
    own: Option<SharedString>,
    /// What was open in the last frame.
    open: Option<SharedString>,
    /// Paints above its neighbours until it is back on the shelf.
    closing: Option<SharedString>,
    hovered: Option<SharedString>,
    /// Whether the mouse is anywhere on the shelf.
    pointed: bool,
    /// Whether to look again at what the mouse is over, because something else than it moved.
    stale: bool,
    /// Where the mouse is on the open cover, from -1 to 1.
    lean: [f32; 2],
    pan: Pan,
    drag: Option<Drag>,
    /// A drag that ends on a book must not open it.
    swallow_click: bool,
    tapped: f64,
}

impl Shelf {
    fn drag(&mut self, event: &DragEvent, range: Option<PanRange>, now: f64, reduced: bool) {
        let x = f32::from(event.position.x);
        if event.phase == DragPhase::Start {
            self.swallow_click = false;
        }
        match (event.phase, range, &mut self.drag) {
            (DragPhase::Start, Some(_), _) => {
                let pan = self.pan.at(now);
                self.pan.set(pan);
                self.drag = Some(Drag {
                    pan,
                    dragging: false,
                    last: (x, now),
                    velocity: 0.,
                });
            }
            (DragPhase::Move, Some(range), Some(drag)) => {
                let (dx, dy) = (f32::from(event.offset.x), f32::from(event.offset.y));
                if !drag.dragging && (dx.abs() < DRAG_SLOP || dx.abs() < dy.abs()) {
                    return;
                }
                drag.dragging = true;
                // The drag has the mouse for itself.
                self.hovered = None;
                self.lean = [0.; 2];
                let seconds = (now - drag.last.1) as f32;
                if seconds > 0. {
                    drag.velocity = (x - drag.last.0) / seconds;
                }
                drag.last = (x, now);
                self.pan.set(range.resist(drag.pan + dx / range.fit));
            }
            (DragPhase::End, _, _) => {
                let Some(drag) = self.drag.take().filter(|drag| drag.dragging) else {
                    return;
                };
                self.swallow_click = true;
                self.stale = true;
                if let Some(range) = range {
                    let fling = drag.velocity * FLING / range.fit;
                    let to = range.clamp(self.pan.at(now) + fling);
                    self.pan.glide(to, now, reduced);
                }
            }
            _ => {}
        }
    }
}

/// The part of the frame that stands for a book: its spine, or its cover while it is open.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Footprint {
    index: usize,
    left: f32,
    width: f32,
}

/// The topmost book at `x`, among footprints from back to front.
fn book_at(footprints: &[Footprint], x: f32) -> Option<Footprint> {
    let over = |foot: &&Footprint| (foot.left..foot.left + foot.width).contains(&x);
    footprints.iter().rev().find(over).copied()
}

/// Which book a key goes to from the book at `index`.
fn key_target(key: &str, index: usize, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    Some(match key {
        "right" | "down" => (index + 1).min(last),
        "left" | "up" => index.saturating_sub(1),
        "home" => 0,
        "end" => last,
        _ => return None,
    })
}

/// How the shelf stands in one frame, by which each book is drawn.
struct View {
    open: Option<usize>,
    closing: Option<SharedString>,
    hovered: Option<SharedString>,
    /// Where the pointer is on the open cover, from -1 to 1 both ways.
    lean: [f32; 2],
    row: Row,
    /// Where the row starts from the middle of the shelf, and how far it is panned.
    row_x: f32,
    pan: f32,
    cover: f32,
    frame: Frame,
    reduced: bool,
}

impl RenderOnce for Bookshelf {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        crate::scope::scoped(id, window, |window| self.render_in_scope(window, cx))
    }
}

impl Bookshelf {
    fn render_in_scope(self, window: &mut Window, cx: &mut App) -> gpui::Stateful<gpui::Div> {
        let now = motion::now(cx);
        let reduced = motion::reduced_motion(cx);
        let seed = self.default_value.clone();
        let state = window.use_keyed_state("shelf", cx, |_, _| Shelf {
            own: seed.clone(),
            open: seed,
            closing: None,
            hovered: None,
            pointed: false,
            stale: false,
            lean: [0.; 2],
            pan: Pan::default(),
            drag: None,
            swallow_click: false,
            tapped: f64::NEG_INFINITY,
        });
        let open_id = match &self.value {
            Some(value) => value.clone(),
            None => state.read(cx).own.clone(),
        };
        let open = self
            .books
            .iter()
            .position(|book| Some(&book.id) == open_id.as_ref());

        let height = self.height;
        let cover = (height * self.cover_ratio).round();
        let closed = Row::new(&self, None, cover);
        let row = Row::new(&self, open, cover);

        // The closed shelf is made to fit. An open book that no longer does pans the row.
        let bounds = bounds_tracker("bounds", window, cx);
        let measured = bounds
            .get(cx)
            .map(|bounds| f32::from(bounds.size.width))
            .filter(|width| *width > 0.);
        let fit = measured.map_or(1., |width| (width / closed.width.max(1.)).min(1.));
        let visible = measured.map_or(row.width, |width| width / fit);
        let can_overflow =
            measured.is_some() && closed.width + cover + 2. * self.open_gap > visible;
        let overflowing = open.filter(|_| row.width > visible);
        let (first, last) = (-visible / 2., visible / 2. - row.width);
        let row_x = match overflowing {
            Some(open) => (-row.slots[open] - cover / 2.).max(last).min(first),
            None => -row.width / 2.,
        };
        let range = overflowing.map(|_| PanRange {
            min: last - row_x,
            max: first - row_x,
            fit,
        });
        let frame = Frame {
            width: measured.unwrap_or(row.width),
            height: (height + 2. * HEADROOM) * fit,
            fit,
        };

        let (pan, closing, hovered, lean) = state.update(cx, |shelf, _| {
            if shelf.open != open_id {
                shelf.stale = true;
                shelf.closing = std::mem::replace(&mut shelf.open, open_id.clone());
                shelf.pan.glide(0., now, reduced);
            }
            (
                shelf.pan,
                shelf.closing.clone(),
                shelf.hovered.clone(),
                shelf.lean,
            )
        });
        let handle = |book: &BookshelfBook| {
            window.with_id(book.id.clone(), |window| {
                let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
                focus.read(cx).clone()
            })
        };
        let handles: Rc<[FocusHandle]> = self.books.iter().map(handle).collect();
        if pan.moves(now) {
            window.request_animation_frame();
        }
        let pan = pan.at(now);

        let view = View {
            open,
            closing,
            hovered,
            lean,
            row_x,
            pan,
            row,
            cover,
            frame,
            reduced,
        };
        let mut books: Vec<_> = (0..self.books.len())
            .map(|i| self.draw(i, &view, &state, &handles[i], window, cx))
            .collect();
        books.sort_by_key(|(level, ..)| *level);
        let footprints: Rc<[Footprint]> = books.iter().map(|(_, foot, _)| *foot).collect();
        let find = {
            let (footprints, bounds) = (footprints.clone(), bounds.clone());
            move |position: gpui::Point<Pixels>, cx: &App| -> Option<(usize, [f32; 2])> {
                let at = bounds.local(position, cx)?;
                let (x, y) = (f32::from(at.x), f32::from(at.y) / fit - HEADROOM);
                let foot = book_at(&footprints, x).filter(|_| (0. ..height).contains(&y))?;
                let along = (x - foot.left) / foot.width.max(1.);
                Some((foot.index, [along * 2. - 1., y / height * 2. - 1.]))
            }
        };
        let stale = state.update(cx, |shelf, _| std::mem::take(&mut shelf.stale));
        if stale && state.read(cx).pointed {
            // A book that opens or closes changes what is under a resting mouse. Books that slide
            // there later don't count, and a cover leans only once the mouse moves, as in a browser.
            let over = find(window.mouse_position(), cx);
            state.update(cx, |shelf, _| {
                shelf.hovered = over.map(|(index, _)| self.books[index].id.clone());
                shelf.lean = [0.; 2];
            });
            window.request_animation_frame();
        }
        let faces = books.into_iter().flat_map(|(.., faces)| faces);

        let ids: Rc<[SharedString]> = self.books.iter().map(|book| book.id.clone()).collect();
        let set_open = Rc::new({
            let (state, ids, current) = (state.clone(), ids.clone(), open_id.clone());
            let (controlled, sound) = (self.value.is_some(), self.sound);
            let on_change = self.on_change.clone();
            move |index: Option<usize>, window: &mut Window, cx: &mut App| {
                let next = index.map(|index| ids[index].clone());
                if next == current {
                    return;
                }
                if !controlled {
                    state.update(cx, |shelf, cx| {
                        shelf.own = next.clone();
                        cx.notify();
                    });
                }
                if let Some(on_change) = &on_change {
                    on_change(next.as_ref(), window, cx);
                }
                // A switch plays only the new book's slide.
                if sound {
                    let slide = if next.is_some() {
                        sounds::PULL
                    } else {
                        sounds::PUSH
                    };
                    slide.play(cx);
                }
            }
        });

        // Faces are pictures only. Flat areas over the books take the input.
        let button = |foot: &Footprint| {
            let i = foot.index;
            let book = &self.books[i];
            let name = (self.book_name)(&book.title, book.author.as_deref());
            let (click, press) = (set_open.clone(), set_open.clone());
            let (state, handles) = (state.clone(), handles.clone());
            let find = find.clone();
            let count = ids.len();
            div()
                .id(book.id.clone())
                .absolute()
                .left(px(foot.left))
                .top(px(HEADROOM * fit))
                .w(px(foot.width))
                .h(px(height * fit))
                .cursor(CursorStyle::PointingHand)
                .role(Role::Button)
                .aria_label(name)
                .aria_toggled((open == Some(i)).into())
                .track_focus(&handles[i].clone().tab_stop(true).tab_index(i as isize))
                .on_click(move |event, window, cx| {
                    if let ClickEvent::Mouse(event) = event {
                        if state.update(cx, |shelf, _| std::mem::take(&mut shelf.swallow_click)) {
                            return;
                        }
                        // Books pass over each other as they move.
                        if find(event.up.position, cx).is_none_or(|(top, _)| top != i) {
                            return;
                        }
                    }
                    click((open != Some(i)).then_some(i), window, cx);
                })
                .on_key_down(move |event, window, cx| {
                    let key = event.keystroke.key.as_str();
                    if key == "escape" && open.is_some() {
                        press(None, window, cx);
                    } else if let Some(next) = key_target(key, i, count) {
                        window.focus(&handles[next], cx);
                        // Browsing with a book open keeps one open.
                        if open.is_some() {
                            press(Some(next), window, cx);
                        }
                    } else {
                        return;
                    }
                    cx.stop_propagation();
                })
        };
        let buttons: Vec<_> = footprints.iter().map(button).collect();

        let point_at = {
            let (state, sound) = (state.clone(), self.sound);
            move |event: &MouseMoveEvent, _: &mut Window, cx: &mut App| {
                let over = find(event.position, cx);
                let now = motion::now(cx);
                let tap = state.update(cx, |shelf, cx| {
                    if shelf.drag.is_some_and(|drag| drag.dragging) {
                        return false;
                    }
                    let hovered = over.map(|(index, _)| ids[index].clone());
                    let lean = over.map_or([0.; 2], |(_, lean)| lean);
                    let entered = hovered != shelf.hovered;
                    if entered || lean != shelf.lean {
                        shelf.hovered = hovered;
                        shelf.lean = lean;
                        cx.notify();
                    }
                    let closed = over.is_some_and(|(index, _)| open != Some(index));
                    let tap = sound && entered && closed && now - shelf.tapped >= MIN_TAP_GAP;
                    if tap {
                        shelf.tapped = now;
                    }
                    tap
                });
                if tap {
                    sounds::TAP.play(cx);
                }
            }
        };
        let (leaving, scrolling) = (state.clone(), state.clone());

        let mut picture = effect(div().cover().children(faces));
        if can_overflow {
            picture = picture.mask(scene::faded_ends());
        }
        let mut root = div()
            .id("frame")
            .relative()
            .w_full()
            .h(px(frame.height))
            .overflow_hidden()
            .child(bounds.probe())
            .child(picture)
            .child(
                div()
                    .id("books")
                    .cover()
                    .overflow_hidden()
                    .tab_group()
                    .role(Role::List)
                    .aria_label(self.aria_label.clone())
                    .children(buttons),
            )
            .on_mouse_move(point_at)
            // As in a browser, a key press doesn't end a hover.
            .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
            .on_hover(move |hovered, _, cx| {
                leaving.update(cx, |shelf, cx| {
                    shelf.pointed = *hovered;
                    if !hovered {
                        shelf.hovered = None;
                        shelf.lean = [0.; 2];
                        cx.notify();
                    }
                });
            })
            .when_some(range, |root, range| {
                root.on_scroll(move |event, window, cx| {
                    let delta = event.delta.pixel_delta(window.line_height());
                    if delta.x.abs() <= delta.y.abs() {
                        return;
                    }
                    let now = motion::now(cx);
                    scrolling.update(cx, |shelf, cx| {
                        let pan = shelf.pan.at(now) + f32::from(delta.x) / range.fit;
                        shelf.pan.set(range.clamp(pan));
                        cx.notify();
                    });
                })
            });
        root.style().refine(&self.style);
        draggable("drag", root, window, cx, move |event, _, cx| {
            let now = motion::now(cx);
            state.update(cx, |shelf, cx| {
                shelf.drag(event, range, now, reduced);
                cx.notify();
            });
        })
    }

    /// The faces of the book at `index`, where it takes the input, and how far in front it is.
    fn draw(
        &self,
        index: usize,
        view: &View,
        state: &Entity<Shelf>,
        focus: &FocusHandle,
        window: &mut Window,
        cx: &mut App,
    ) -> (u8, Footprint, Vec<crate::Effect>) {
        let View {
            cover,
            frame,
            reduced,
            ..
        } = *view;
        let (book, height) = (&self.books[index], self.height);
        let is_open = view.open == Some(index);
        let is_closing = view.closing.as_ref() == Some(&book.id);
        let is_hovered = view.hovered.as_ref() == Some(&book.id);
        let turned = is_open && !reduced;
        let lifted = is_hovered && !is_open && !reduced;
        let size = Dimensions {
            thickness: book.thickness,
            cover,
            height,
        };
        // Neighbours make room as the open book turns, so they share its lag.
        let slide = TURN.delay(if view.open.is_some() { LAG } else { 0. });
        let pick = |transition: Transition| {
            if reduced {
                Transition::NONE
            } else {
                transition
            }
        };
        window.with_id(book.id.clone(), |window| {
            let mut moved = |id: &'static str, to: f32, transition: Transition| {
                animated(id, to, pick(transition), window, cx)
            };
            let x = moved("x", view.row_x + view.row.slots[index], slide) + view.pan;
            let pull = PULL.delay(if is_closing && !is_open { LAG } else { 0. });
            let pulled = match (turned, lifted) {
                (true, _) => [0., PULL_DEPTH, 0.],
                (_, true) => HOVER,
                _ => [0.; 3],
            };
            let pull = [
                moved("lift", pulled[0], pull),
                moved("depth", pulled[1], pull),
                moved("tip", pulled[2], pull),
            ];
            if is_closing && !is_open && pull == pulled {
                state.update(cx, |shelf, _| shelf.closing = None);
            }
            let mut moved = |id: &'static str, to: f32, transition: Transition| {
                animated(id, to, pick(transition), window, cx)
            };
            // Keeps the turned cover inside its slot and level with the spines.
            let slot = (cover - book.thickness) / 2.;
            let turn = if turned { [slot, slot, -90.] } else { [0.; 3] };
            let turning = TURN.delay(if is_open { LAG } else { 0. });
            let turn = [
                moved("right", turn[0], turning),
                moved("forward", turn[1], turning),
                moved("angle", turn[2], turning),
            ];
            let leaning = turned && self.tilt && is_hovered;
            let lean = if leaning { view.lean } else { [0.; 2] };
            let tilt = [-lean[1] * MAX_TILT, lean[0] * MAX_TILT];
            let tilt = motion::follow("tilt", tilt, motion::SPRING_MOUSE, window, cx);
            let mut faded = |id: &'static str, to: f32, transition: Transition| {
                let transition = if reduced { FADE } else { transition };
                animated(id, to, transition, window, cx)
            };
            let shadow = faded("shadow", if is_open { 1. } else { 0. }, PULL);
            let spread = if is_open || reduced { 1. } else { 0.6 };
            let spread = faded("spread", spread, PULL);
            let spine = if is_open && reduced { 0. } else { 1. };
            let spine = faded("spine", spine, FADE);
            let front = if reduced && !is_open { 0. } else { 1. };
            let front = faded("front", front, FADE);

            let ring = cx.theme().ring;
            let outline = focus_visible("ring", focus, window, cx);
            let pose = Pose {
                x,
                pull,
                tilt,
                turn,
            };
            let planes = Planes::new(frame, size, pose, spread, reduced);
            let round = (turn[2] / -90.).clamp(0., 1.);
            let finish = |shade: f32, opacity: f32| Finish {
                text: book.text_color.unwrap_or_else(|| readable_text(book.color)),
                shade: if reduced { 0. } else { shade * SIDE_SHADE },
                opacity,
                outline: outline.then_some(ring),
                draft: frame.draft(size),
            };
            let mut faces = Vec::with_capacity(4);
            faces.extend(scene::shadow(size, &planes, shadow, true, frame));
            if planes.spine.faces_viewer() && spine > 0. {
                let finish = finish(round, spine);
                faces.push(scene::spine(book, size, planes.spine, finish, frame));
            }
            if planes.cover.faces_viewer() && front > 0. {
                let finish = finish(1. - round, front);
                faces.push(scene::cover(book, size, planes.cover, finish, frame));
            }
            faces.extend(scene::shadow(size, &planes, shadow, false, frame));
            // While the cover is more than half turned to the viewer, the book is in front of
            // its neighbours, and an opening one in front of a closing one. After that its
            // side runs back into the shelf, and must stay behind the next spine.
            let level = match (reduced, is_open, is_closing) {
                (true, true, _) => 3,
                (true, ..) => 1,
                (_, true, _) if turn[2] < -45. => 3,
                (_, _, true) if turn[2] < -45. => 2,
                _ => 1,
            };
            let width = if is_open { cover } else { book.thickness };
            let footprint = Footprint {
                index,
                left: frame.width / 2. + x * frame.fit,
                width: width * frame.fit,
            };
            (level, footprint, faces)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{
        Context, KeyUpEvent, Keystroke, Modifiers, Render, TestAppContext, VisualTestContext,
    };
    use std::time::Duration;

    fn shelf() -> Bookshelf {
        let book = |id: &'static str, thickness: f32| {
            BookshelfBook::new(id, id, rgb(0x336699)).thickness(thickness)
        };
        Bookshelf::new("shelf").books([book("a", 30.), book("b", 40.), book("c", 50.)])
    }

    #[test]
    fn the_open_book_gets_room_on_both_sides() {
        let closed = Row::new(&shelf(), None, 200.);
        assert_eq!((closed.slots, closed.width), (vec![0., 33., 76.], 126.));
        let open = Row::new(&shelf(), Some(1), 200.);
        assert_eq!((open.slots, open.width), (vec![0., 46., 262.], 312.));
        let first = Row::new(&shelf(), Some(0), 200.);
        assert_eq!(first.slots, [0., 216., 259.]);
    }

    #[test]
    fn print_reads_on_its_cloth() {
        assert_eq!(readable_text(rgb(0xe3d7b8).into()), rgb(0x1c1917).into());
        assert_eq!(readable_text(rgb(0x1f4e79).into()), rgb(0xfafaf9).into());
    }

    #[test]
    fn keys_stop_at_the_ends() {
        assert_eq!(key_target("right", 2, 3), Some(2));
        assert_eq!(key_target("up", 0, 3), Some(0));
        assert_eq!(key_target("end", 0, 3), Some(2));
        assert_eq!(key_target("x", 0, 3), None);
        assert_eq!(key_target("home", 0, 0), None);
    }

    #[test]
    fn the_topmost_book_is_hit() {
        let foot = |index, left, width| Footprint { index, left, width };
        let books = [foot(1, 50., 40.), foot(0, 0., 60.)];
        assert_eq!(book_at(&books, 55.).map(|foot| foot.index), Some(0));
        assert_eq!(book_at(&books, 70.).map(|foot| foot.index), Some(1));
        assert_eq!(book_at(&books, 95.), None);
    }

    #[test]
    fn a_drag_past_the_end_resists() {
        let range = PanRange {
            min: -100.,
            max: 20.,
            fit: 1.,
        };
        assert_eq!(range.resist(10.), 10.);
        assert_eq!(range.resist(40.), 26.);
        assert_eq!(range.resist(-200.), -130.);
        assert_eq!(range.clamp(-200.), -100.);
    }

    #[test]
    fn a_pan_glides_from_where_it_is() {
        let mut pan = Pan::default();
        pan.set(100.);
        assert!(!pan.moves(5.));
        pan.glide(0., 5., false);
        assert_eq!(pan.at(5.), 100.);
        assert!(pan.moves(5.2) && pan.at(5.2) < 50.);
        assert_eq!(pan.at(5.5), 0.);
        pan.set(30.);
        pan.glide(0., 6., true);
        assert_eq!(pan.at(6.), 0.);
    }

    fn frames(cx: &mut VisualTestContext, count: usize) {
        for _ in 0..count {
            cx.executor().advance_clock(Duration::from_millis(16));
            cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        }
    }

    struct Stage {
        books: Vec<BookshelfBook>,
        /// The app's own value, if it keeps one, and whether it takes changes.
        value: Option<(Option<SharedString>, bool)>,
        changes: Vec<Option<SharedString>>,
    }

    impl Render for Stage {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let stage = cx.weak_entity();
            let mut shelf = Bookshelf::new("shelf").books(self.books.clone());
            if let Some((value, _)) = &self.value {
                shelf = shelf.value(value.clone());
            }
            let shelf = shelf.on_change(move |id, _, cx| {
                stage
                    .update(cx, |stage, cx| {
                        stage.changes.push(id.cloned());
                        if let Some((value, true)) = &mut stage.value {
                            *value = id.cloned();
                        }
                        cx.notify();
                    })
                    .unwrap();
            });
            crate::interaction::browser_focus(div().size_full().child(shelf), window, cx)
        }
    }

    fn stage(
        value: Option<(Option<SharedString>, bool)>,
        cx: &mut TestAppContext,
    ) -> (gpui::Entity<Stage>, &mut VisualTestContext) {
        cx.update(crate::init);
        let (stage, cx) = cx.add_window_view(|_, _| Stage {
            books: shelf().books,
            value,
            changes: Vec::new(),
        });
        cx.simulate_resize(gpui::size(px(600.), px(400.)));
        cx.update(|window, _| window.activate_window());
        frames(cx, 2);
        (stage, cx)
    }

    fn changes(stage: &gpui::Entity<Stage>, cx: &mut VisualTestContext) -> Vec<Option<String>> {
        let changes = stage.update(cx, |stage, _| std::mem::take(&mut stage.changes));
        changes
            .into_iter()
            .map(|id| id.map(|id| id.to_string()))
            .collect()
    }

    fn some(id: &str) -> Option<String> {
        Some(id.into())
    }

    #[gpui::test]
    fn keys_browse_and_the_open_book_can_vanish(cx: &mut TestAppContext) {
        let (stage, cx) = stage(None, cx);
        // They move along without opening anything while the shelf is closed.
        cx.simulate_keystrokes("tab right right right escape home");
        assert_eq!(changes(&stage, cx), []);
        cx.simulate_keystrokes("enter");
        let keystroke = Keystroke::parse("enter").expect("a key");
        cx.simulate_event(KeyUpEvent { keystroke });
        frames(cx, 3);
        cx.simulate_keystrokes("right");
        frames(cx, 3);
        cx.simulate_keystrokes("end");
        assert_eq!(changes(&stage, cx), [some("a"), some("b"), some("c")]);
        frames(cx, 3);
        for left in [2, 0] {
            stage.update(cx, |stage, cx| {
                stage.books.truncate(left);
                cx.notify();
            });
            frames(cx, 60);
        }
        assert_eq!(changes(&stage, cx), []);
    }

    #[gpui::test]
    fn the_app_decides_when_it_keeps_the_value(cx: &mut TestAppContext) {
        let (stage, cx) = stage(Some((None, false)), cx);
        // The spine of "b", which is in the middle of 126 pixels.
        let spine = gpui::point(px(300.), px(180.));
        cx.simulate_click(spine, Modifiers::default());
        frames(cx, 5);
        cx.simulate_click(spine, Modifiers::default());
        assert_eq!(changes(&stage, cx), [some("b"), some("b")]);
        stage.update(cx, |stage, _| stage.value = Some((None, true)));
        frames(cx, 1);
        cx.simulate_click(spine, Modifiers::default());
        frames(cx, 60);
        // Now its cover is there.
        cx.simulate_click(gpui::point(px(380.), px(180.)), Modifiers::default());
        assert_eq!(changes(&stage, cx), [some("b"), None]);
    }
}
