//! Chat App.

use crate::{animated_sidebar::*, prelude::*};

/// The frame of a chat with an agent: a rounded box with a sidebar and the conversation beside it,
/// made of the parts of an [`AnimatedSidebarProvider`].
///
/// While the box itself is narrower than 600px the sidebar folds away, and it comes back once there
/// is room. The user can still open or fold it at either size. In a window narrower than 768px the
/// sidebar is a sheet, as [`AnimatedSidebarProvider`] says.
///
/// It is as wide as its parent and as high as its content; give it a height. The sidebar and the
/// page fill it.
///
/// Give the [`MessageScroller`](crate::message_scroller::MessageScroller) another id for each
/// conversation, such as `("messages", conversation)`, so that each opens at its end.
///
/// ```
/// # use beui::{animated_sidebar::*, chat_app::ChatApp, message::*, prelude::*, prompt_input::*};
/// # type Said = (usize, MessageFrom, SharedString);
/// # fn app(messages: std::rc::Rc<Vec<Said>>) -> impl IntoElement {
/// let ids: Vec<_> = messages.iter().map(|(id, ..)| *id).collect();
/// ChatApp::new("chat")
///     .h_full()
///     .child(
///         AnimatedSidebar::new()
///             .collapsible(SidebarCollapsible::Offcanvas)
///             .child(AnimatedSidebarContent::new().child(text("Conversations"))),
///     )
///     .child(
///         AnimatedSidebarInset::new()
///             .child(AnimatedSidebarTrigger::new("toggle").child(lucide::PANEL_LEFT))
///             .child(MessageScroller::new("messages").flex_1().messages(
///                 ids,
///                 move |index, _, _| {
///                     let (_, from, words) = &messages[index];
///                     Message::new("message", *from).child(
///                         MessageContent::new()
///                             .child(MessageBubble::new("bubble").child(text(words.clone()))),
///                     )
///                 },
///             ))
///             .child(PromptInput::new("prompt").on_submit(|prompt, _, _, _| println!("{prompt}"))),
///     )
/// # }
/// ```
#[derive(IntoElement)]
pub struct ChatApp {
    provider: AnimatedSidebarProvider,
    controlled: bool,
    collapse_sidebar_below: Pixels,
    style: StyleRefinement,
}

impl ChatApp {
    /// An empty box with a border, whose children are the parts of an [`AnimatedSidebarProvider`].
    /// Whether the sidebar is open is kept under `id`, so it must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            provider: AnimatedSidebarProvider::new(id)
                .sidebar_width(px(272.))
                .fills(),
            controlled: false,
            collapse_sidebar_below: px(600.),
            style: StyleRefinement::default(),
        }
    }

    fn provide(
        mut self,
        set: impl FnOnce(AnimatedSidebarProvider) -> AnimatedSidebarProvider,
    ) -> Self {
        self.provider = set(self.provider);
        self
    }

    /// The width of the sidebar, 272px by default.
    pub fn sidebar_width(self, width: impl Into<Pixels>) -> Self {
        self.provide(|provider| provider.sidebar_width(width))
    }

    /// The width of the sidebar as a rail of icons, 68px by default.
    pub fn sidebar_icon_width(self, width: impl Into<Pixels>) -> Self {
        self.provide(|provider| provider.sidebar_icon_width(width))
    }

    /// The width of the sheet of a narrow window, 288px by default.
    pub fn sidebar_mobile_width(self, width: impl Into<Pixels>) -> Self {
        self.provide(|provider| provider.sidebar_mobile_width(width))
    }

    /// The box folds the sidebar away while it is narrower than this, 600px by default. It never
    /// does while [`open`](Self::open) is given.
    pub fn collapse_sidebar_below(mut self, width: impl Into<Pixels>) -> Self {
        self.collapse_sidebar_below = width.into();
        self
    }

    /// Whether the sidebar is expanded, for controlled use.
    pub fn open(mut self, open: bool) -> Self {
        self.controlled = true;
        self.provide(|provider| provider.open(open))
    }

    /// Whether the sidebar starts expanded, which it does by default if there is room.
    pub fn default_open(self, open: bool) -> Self {
        self.provide(|provider| provider.default_open(open))
    }

    /// Called with the new state when the user or the width of the box expands or collapses the
    /// sidebar.
    pub fn on_open_change(self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.provide(|provider| provider.on_open_change(handler))
    }

    /// Whether the sheet of a narrow window is open, for controlled use.
    pub fn open_mobile(self, open: bool) -> Self {
        self.provide(|provider| provider.open_mobile(open))
    }

    /// Whether the sheet of a narrow window starts open.
    pub fn default_open_mobile(self, open: bool) -> Self {
        self.provide(|provider| provider.default_open_mobile(open))
    }

    /// Called with the new state when the user opens or closes the sheet of a narrow window.
    pub fn on_open_mobile_change(
        self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.provide(|provider| provider.on_open_mobile_change(handler))
    }

    /// Replaces the names that the parts have for assistive technology.
    pub fn labels(self, labels: AnimatedSidebarLabels) -> Self {
        self.provide(|provider| provider.labels(labels))
    }
}

impl ParentElement for ChatApp {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.provider.extend(elements);
    }
}

impl Styled for ChatApp {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Folds the sidebar when the box gets too narrow for both, and brings it back. Only crossings
/// count, so that what the user does stays until the next one. A box that has room at first leaves
/// the sidebar as it is.
fn fit(below: Pixels) -> impl IntoElement {
    with_animated_sidebar(move |sidebar, window, cx| {
        let sidebar = sidebar.clone();
        let last = window.use_keyed_state("narrow", cx, |_, _| None::<bool>);
        gpui::canvas(
            move |bounds, window, cx| {
                let narrow = bounds.size.width < below;
                let before = last.update(cx, |last, _| last.replace(narrow));
                let crossed = before != Some(narrow) && (narrow || before.is_some());
                if crossed && sidebar.is_open() == narrow {
                    window.defer(cx, move |window, cx| sidebar.set_open(!narrow, window, cx));
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0()
    })
}

impl RenderOnce for ChatApp {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let mut shell = div()
            .w_full()
            .min_h_0()
            .rounded(px(16.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.background);
        shell.style().refine(&self.style);
        let rem = window.rem_size();
        let style = shell.style();
        let border = style.border_widths.top.unwrap_or_default().to_pixels(rem);
        let radii = &style.corner_radii;
        let inside = |radius: Option<gpui::AbsoluteLength>| {
            (radius.unwrap_or_default().to_pixels(rem) - border).max(px(0.))
        };
        let radii = gpui::Corners {
            top_left: inside(radii.top_left),
            top_right: inside(radii.top_right),
            bottom_right: inside(radii.bottom_right),
            bottom_left: inside(radii.bottom_left),
        };
        let provider = self
            .provider
            .relative()
            .size_full()
            .min_h_0()
            .when(!self.controlled, |this| {
                this.child(fit(self.collapse_sidebar_below))
            });
        shell.child(effect(provider).rounded(radii).clip())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        message::{Message, MessageBubble, MessageContent, MessageFrom},
        message_scroller::MessageScroller,
        prompt_input::PromptInput,
        shared::agent::stage::{Blank, change, click, frames, press, stage},
        streaming_response::{StreamingResponse, StreamingResponseStatus},
    };
    use std::{cell::RefCell, rc::Rc};

    #[derive(Clone, Default)]
    struct Page {
        width: f32,
        open: Option<bool>,
        closed_at_first: bool,
        changes: Rc<RefCell<Vec<bool>>>,
    }

    impl gpui::Global for Page {}

    fn page(page: &Page, _: &mut Window, _: &mut App) -> AnyElement {
        let changes = page.changes.clone();
        let chat = ChatApp::new("chat")
            .h(px(300.))
            .default_open(!page.closed_at_first)
            .on_open_change(move |open, _, _| changes.borrow_mut().push(open))
            .child(AnimatedSidebar::new().collapsible(SidebarCollapsible::Offcanvas))
            .child(
                AnimatedSidebarInset::new().child(
                    div()
                        .debug_selector(|| "page".into())
                        .child(AnimatedSidebarTrigger::new("trigger")),
                ),
            );
        let chat = match page.open {
            Some(open) => chat.open(open),
            None => chat,
        };
        div().w(px(page.width)).child(chat).into_any_element()
    }

    /// Where the page starts at a width, once the sidebar has moved.
    fn left(cx: &mut gpui::VisualTestContext, width: f32) -> f32 {
        cx.update(|_, cx| change(cx, |page: &mut Page| page.width = width));
        frames(cx, 90);
        let page = cx.debug_bounds("page");
        page.map_or(-1., |bounds| f32::from(bounds.left()))
    }

    fn start(width: f32) -> Page {
        Page {
            width,
            ..Page::default()
        }
    }

    #[gpui::test]
    fn the_sidebar_folds_while_there_is_no_room(cx: &mut gpui::TestAppContext) {
        let start = start(900.);
        let changes = start.changes.clone();
        let cx = stage(start, page, cx);
        assert_eq!(left(cx, 900.), 273.);
        assert_eq!(left(cx, 602.), 273.);
        assert_eq!(left(cx, 601.), 1.);
        // What the user does then stays until the next crossing.
        click(cx, 20., 20.);
        assert_eq!(left(cx, 500.), 273.);
        assert_eq!(left(cx, 700.), 273.);
        assert_eq!(left(cx, 400.), 1.);
        assert_eq!(left(cx, 900.), 273.);
        assert_eq!(*changes.borrow(), [false, true, false, true]);
    }

    #[gpui::test]
    fn a_box_that_starts_narrow_folds(cx: &mut gpui::TestAppContext) {
        let narrow = start(400.);
        let changes = narrow.changes.clone();
        let cx = stage(narrow, page, cx);
        assert_eq!(left(cx, 400.), 1.);
        assert_eq!(*changes.borrow(), [false]);
    }

    #[gpui::test]
    fn a_box_with_room_leaves_a_folded_sidebar_alone(cx: &mut gpui::TestAppContext) {
        let closed = Page {
            closed_at_first: true,
            ..start(900.)
        };
        let changes = closed.changes.clone();
        let cx = stage(closed, page, cx);
        assert_eq!(left(cx, 900.), 1.);
        assert!(changes.borrow().is_empty());
    }

    #[gpui::test]
    fn it_leaves_a_controlled_sidebar_alone(cx: &mut gpui::TestAppContext) {
        let open = Page {
            open: Some(true),
            ..start(900.)
        };
        let changes = open.changes.clone();
        let cx = stage(open, page, cx);
        assert_eq!(left(cx, 400.), 273.);
        assert!(changes.borrow().is_empty());
    }

    /// An app with two conversations, of which one is shown, in one chat or in several side by side.
    #[derive(Clone)]
    struct Talk {
        shown: usize,
        /// Of each conversation, its messages and how long the last one is.
        said: [(usize, usize); 2],
        status: StreamingResponseStatus,
        chats: usize,
        width: f32,
        sent: Rc<RefCell<Vec<String>>>,
    }

    impl gpui::Global for Talk {}

    const CHATS: [&str; 2] = ["left", "right"];

    fn talk(talk: &Talk, _: &mut Window, _: &mut App) -> AnyElement {
        let chat = |id: &'static str| {
            let (count, words) = talk.said[talk.shown];
            let (shown, status) = (talk.shown, talk.status);
            let streaming = status == StreamingResponseStatus::Streaming;
            let sent = talk.sent.clone();
            let conversation = MessageScroller::new(("conversation", shown))
                .flex_1()
                .busy(streaming)
                .messages(0..count, move |index, _, _| {
                    let last = index + 1 == count;
                    let words = "word ".repeat(if last { words } else { 30 });
                    let mark = format!("{id} {shown} {index}");
                    let answer = StreamingResponse::new("answer")
                        .status(if last {
                            status
                        } else {
                            StreamingResponseStatus::Complete
                        })
                        .child(text(words).id("words"));
                    let bubble = MessageBubble::new("bubble").child(answer);
                    div().debug_selector(|| mark).child(
                        Message::new("message", MessageFrom::Assistant)
                            .child(MessageContent::new().child(bubble)),
                    )
                });
            let prompt = PromptInput::new("prompt")
                .on_submit(move |words, _, _, _| sent.borrow_mut().push(format!("{id}: {words}")));
            let chat = ChatApp::new(id)
                .h(px(500.))
                .child(AnimatedSidebar::new().collapsible(SidebarCollapsible::Offcanvas))
                .child(
                    AnimatedSidebarInset::new()
                        .child(AnimatedSidebarTrigger::new("trigger"))
                        .child(conversation)
                        .child(
                            div()
                                .debug_selector(|| format!("{id} prompt"))
                                .child(prompt),
                        ),
                );
            div().w(px(talk.width)).child(chat)
        };
        let chats = CHATS[..talk.chats].iter().map(|id| chat(id));
        div().flex().children(chats).into_any_element()
    }

    impl Talk {
        fn new() -> Self {
            Self {
                shown: 0,
                said: [(5_000, 1), (40, 1)],
                status: StreamingResponseStatus::Streaming,
                chats: 1,
                width: 900.,
                sent: Rc::default(),
            }
        }
    }

    /// Whether the last message ends where the prompt starts, which is in the chat.
    fn at_end(cx: &mut gpui::VisualTestContext, id: &str) -> bool {
        let (shown, last) = cx.update(|_, cx| {
            let talk = cx.global::<Talk>();
            (talk.shown, talk.said[talk.shown].0 - 1)
        });
        let mark: &'static str = format!("{id} {shown} {last}").leak();
        let prompt: &'static str = format!("{id} prompt").leak();
        let bottom = cx.debug_bounds(mark).map(|message| message.bottom());
        let prompt = cx.debug_bounds(prompt).unwrap();
        bottom == Some(prompt.top()) && prompt.bottom() == px(499.)
    }

    #[gpui::test]
    fn an_answer_stays_in_view_whatever_an_app_does(cx: &mut gpui::TestAppContext) {
        let cx = stage(Talk::new(), talk, cx);
        let set = |cx: &mut gpui::VisualTestContext, edit: fn(&mut Talk)| {
            cx.update(|_, cx| change(cx, edit));
            frames(cx, 1);
        };
        let write = |cx: &mut gpui::VisualTestContext| {
            for _ in 0..40 {
                set(cx, |talk| {
                    talk.said.iter_mut().for_each(|(_, words)| *words += 7);
                });
            }
        };
        write(cx);
        frames(cx, 30);
        assert!(at_end(cx, "left"));
        // To the other conversation and back, while both go on.
        set(cx, |talk| talk.shown = 1);
        assert!(at_end(cx, "left"));
        write(cx);
        set(cx, |talk| talk.shown = 0);
        assert!(at_end(cx, "left"));
        write(cx);
        // A narrower window wraps every line, and folds the sidebar.
        set(cx, |talk| talk.width = 420.);
        write(cx);
        frames(cx, 60);
        assert!(at_end(cx, "left"));
        // The answer breaks off.
        set(cx, |talk| talk.status = StreamingResponseStatus::Error);
        frames(cx, 60);
        assert!(at_end(cx, "left"));
        // Another try, in two chats, one of which is closed in the middle of it.
        set(cx, |talk| {
            talk.status = StreamingResponseStatus::Streaming;
            talk.chats = 2;
        });
        write(cx);
        frames(cx, 60);
        assert!(at_end(cx, "left") && at_end(cx, "right"));
        set(cx, |talk| talk.chats = 1);
        write(cx);
        set(cx, |talk| talk.chats = 0);
        frames(cx, 60);
    }

    #[gpui::test]
    fn each_chat_works_by_keyboard(cx: &mut gpui::TestAppContext) {
        let start = Talk {
            chats: 2,
            said: [(2, 1), (2, 1)],
            status: StreamingResponseStatus::Complete,
            ..Talk::new()
        };
        let sent = start.sent.clone();
        let cx = stage(start, talk, cx);
        for (id, words) in [("left", "one"), ("right", "two")] {
            let prompt: &'static str = format!("{id} prompt").leak();
            let at = cx.debug_bounds(prompt).unwrap().origin;
            click(cx, f32::from(at.x) + 40., f32::from(at.y) + 20.);
            cx.simulate_input(words);
            press(cx, "enter");
        }
        assert_eq!(*sent.borrow(), ["left: one", "right: two"]);
    }

    /// The example of [`ChatApp`], word for word.
    fn documented(messages: Rc<Vec<(usize, MessageFrom, SharedString)>>) -> impl IntoElement {
        let ids: Vec<_> = messages.iter().map(|(id, ..)| *id).collect();
        ChatApp::new("chat")
            .h_full()
            .child(
                AnimatedSidebar::new()
                    .collapsible(SidebarCollapsible::Offcanvas)
                    .child(AnimatedSidebarContent::new().child(text("Conversations"))),
            )
            .child(
                AnimatedSidebarInset::new()
                    .child(AnimatedSidebarTrigger::new("toggle").child(lucide::PANEL_LEFT))
                    .child(MessageScroller::new("messages").flex_1().messages(
                        ids,
                        move |index, _, _| {
                            let (_, from, words) = &messages[index];
                            Message::new("message", *from).child(
                                MessageContent::new()
                                    .child(MessageBubble::new("bubble").child(text(words.clone()))),
                            )
                        },
                    ))
                    .child(
                        PromptInput::new("prompt")
                            .on_submit(|prompt, _, _, _| println!("{prompt}")),
                    ),
            )
    }

    #[gpui::test]
    fn the_example_fits_a_box_smaller_than_the_window(cx: &mut gpui::TestAppContext) {
        let boxed = |_: &Blank, _: &mut Window, _: &mut App| {
            let words = |id: usize| (id, MessageFrom::User, "Hello".into());
            let messages = Rc::new((0..100).map(words).collect::<Vec<_>>());
            let chat = documented(messages);
            div().w(px(700.)).h(px(400.)).child(chat).into_any_element()
        };
        let cx = stage(Blank, boxed, cx);
        // The prompt is at the bottom of the box.
        click(cx, 500., 350.);
        cx.simulate_input("typed");
        frames(cx, 1);
        let tree = crate::aria::testing::tree(cx);
        assert!(tree.contains("typed"), "{tree}");
    }

    #[gpui::test]
    fn the_shortcut_reaches_every_chat(cx: &mut gpui::TestAppContext) {
        let start = start(900.);
        let changes = start.changes.clone();
        let two = |state: &Page, window: &mut Window, cx: &mut App| {
            let chat = |id: &'static str, window: &mut Window, cx: &mut App| {
                window.with_id(id, |window| div().id(id).child(page(state, window, cx)))
            };
            let both = [chat("one", window, cx), chat("other", window, cx)];
            div().children(both).into_any_element()
        };
        let cx = stage(start, two, cx);
        press(cx, "cmd-b");
        assert_eq!(*changes.borrow(), [false, false]);
        press(cx, "cmd-b");
        assert_eq!(*changes.borrow(), [false, false, true, true]);
    }
}
