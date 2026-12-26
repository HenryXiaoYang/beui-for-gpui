//! Two of every component side by side, as an app would write them. Pressing one, or using it with
//! the keyboard, must leave the other as it was, and a screen reader must be able to read both.
//!
//! They fail that when parts of a component have the same id in both, which `scope::scoped` cures.
#![cfg(feature = "all")]

use beui::{field::Field, prelude::*, *};
use gpui::{
    Context, Div, Entity, Keystroke, Modifiers, MouseButton, Render, Role, ScrollHandle, Task,
    TestAppContext, TestDispatcher, VisualTestContext, WindowHandle,
};
use jiff::civil::{Date, date};
use std::{
    collections::{BTreeMap, BTreeSet},
    time::Duration,
};

const ID: [&str; 2] = ["first", "second"];
const NAME: [&str; 2] = ["Alpha", "Beta"];
/// The size of one half of the page.
const HALF: [f32; 2] = [800., 900.];

type Build = fn(usize, &mut Window, &mut App) -> AnyElement;

struct Page(Build);

impl Render for Page {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let half = |i: usize, window: &mut Window, cx: &mut App| {
            div()
                .absolute()
                .top_0()
                .left(px(HALF[0] * i as f32))
                .w(px(HALF[0]))
                .h(px(HALF[1]))
                .p(px(100.))
                .flex()
                .flex_col()
                // As high as the component, which is in its middle.
                .child(
                    div()
                        .debug_selector(|| ID[i].into())
                        .flex()
                        .flex_col()
                        .items_center()
                        .child((self.0)(i, window, cx)),
                )
        };
        let root = div()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .font_family(font::SANS)
            .type_base()
            .child(half(0, window, cx))
            // Tells the halves apart in the accessibility tree.
            .child(div().id("between").role(Role::Splitter).size_0())
            .child(half(1, window, cx))
            .child(confetti::confetti_layer());
        interaction::browser_focus(root, window, cx)
    }
}

/// What the page looks like and what a screen reader finds on it.
struct Shot {
    /// The boxes and lines drawn wholly inside each half.
    paint: [BTreeSet<String>; 2],
    /// By id, with the half it is in. Popups come last and count as the second half's.
    nodes: BTreeMap<String, (usize, serde_json::Value)>,
    focus: Option<String>,
    /// Controls that a screen reader has no name for.
    nameless: BTreeSet<String>,
}

fn children(node: &serde_json::Value) -> Vec<String> {
    let names = node["children"].as_array().into_iter().flatten();
    names
        .filter_map(|name| Some(name.as_str()?.into()))
        .collect()
}

fn is_control(node: &serde_json::Value) -> bool {
    let actions = node["aria"]["on_action"].as_array();
    actions.is_some_and(|all| all.iter().any(|it| it == "Focus" || it == "Click"))
}

/// Its own name, or text or a picture in it, from which AccessKit makes the name of a control.
fn has_name(node: &serde_json::Value, all: &serde_json::Value) -> bool {
    let own = ["label", "value", "placeholder"].iter();
    own.into_iter().any(|key| node["aria"][key].is_string())
        || children(node).iter().any(|name| has_name(&all[name], all))
}

impl Shot {
    fn half(&self, half: usize) -> impl Iterator<Item = &serde_json::Value> {
        let nodes = self.nodes.values();
        nodes.filter_map(move |(at, node)| (*at == half).then_some(node))
    }

    fn take(cx: &mut VisualTestContext) -> Self {
        cx.update(|window, _| {
            let mut paint = [BTreeSet::new(), BTreeSet::new()];
            let mut add = |bounds: gpui::Bounds<gpui::ScaledPixels>, look: String| {
                let (left, right) = (bounds.left().0, bounds.right().0);
                let half = usize::from(left >= HALF[0]);
                if left >= 0. && right <= HALF[0] * (half + 1) as f32 {
                    paint[half].insert(format!("{bounds:?} {look}"));
                }
            };
            for it in window.painted_quads() {
                let look = (
                    it.background,
                    it.border_color,
                    it.border_widths,
                    it.corner_radii,
                );
                add(it.bounds, format!("{look:?}"));
            }
            for it in window.painted_underlines() {
                add(it.bounds, format!("{:?}", it.color));
            }

            let tree = window.debug_a11y_tree_json().unwrap_or_default();
            let tree: serde_json::Value = serde_json::from_str(&tree).expect("the tree is JSON");
            let mut nodes = BTreeMap::new();
            let mut nameless = BTreeSet::new();
            let mut half = 0;
            let root = tree["root"].as_str().unwrap_or_default();
            for top in children(&tree["nodes"][root]) {
                if tree["nodes"][&top]["aria"]["role"] == "Splitter"
                    && tree["nodes"][&top]["element_id"] == "Name(\"between\")"
                {
                    half = 1;
                    continue;
                }
                let mut left = vec![top];
                while let Some(name) = left.pop() {
                    let node = &tree["nodes"][&name];
                    left.extend(children(node));
                    if is_control(node) && !has_name(node, &tree["nodes"]) {
                        nameless.insert(format!("{} {}", node["source_location"], node["aria"]));
                    }
                    let id = node["accesskit_id"].as_str().unwrap_or_default();
                    let mut known = node.clone();
                    known.as_object_mut().map(|node| node.remove("children"));
                    nodes.insert(id.to_string(), (half, known));
                }
            }
            let focus = tree["gpui_focus"].as_str();
            let focus = focus.and_then(|name| tree["nodes"][name]["accesskit_id"].as_str());
            Self {
                paint,
                nodes,
                nameless,
                focus: focus.map(Into::into),
            }
        })
    }
}

fn frames(count: usize, ms: u64, cx: &mut VisualTestContext) {
    for _ in 0..count {
        cx.background_executor
            .advance_clock(Duration::from_millis(ms));
        while cx.background_executor.tick() {}
        cx.update(|window, cx| window.simulate_next_frame(cx));
        while cx.background_executor.tick() {}
    }
}

fn key(name: &'static str, cx: &mut VisualTestContext) {
    let keystroke = Keystroke::parse(name).expect("a key");
    cx.update(|window, cx| window.dispatch_keystroke(keystroke.clone(), cx));
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
}

/// The page while the components in these halves are used, one after the other. `None` lets the same
/// time pass without touching anything.
fn play(build: Build, used: &[Option<usize>]) -> Vec<(&'static str, Shot)> {
    let text = beui_enhance::headless_text();
    let mut cx = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, text);
    cx.update(|cx| {
        init(cx);
        Theme::light().set(cx);
        let start = date(2026, 12, 25).at(9, 41, 0, 0).in_tz("UTC");
        env::pin(1, start.expect("a valid time"), cx);
        let sound = sound::SoundSettings {
            enabled: false,
            volume: 1.,
        };
        sound.set(cx);
    });
    let page = size(px(HALF[0] * 2.), px(HALF[1]));
    let window: WindowHandle<Page> = cx.open_window(page, |_, _| Page(build));
    let cx = &mut VisualTestContext::from_window(window.into(), &cx);
    cx.simulate_scale_factor_change(1.);
    cx.simulate_accessibility_activation();
    cx.update(|window, _| window.activate_window());
    frames(4, 16, cx);
    frames(20, 100, cx);

    let mut shots = vec![("at rest", Shot::take(cx))];
    let none = Modifiers::default();
    for used in used {
        let bounds = used.and_then(|half| cx.debug_bounds(ID[half]));
        let middle = bounds.map(|it| it.center());
        let top = bounds.map(|it| point(it.center().x, it.top() + px(16.)));
        for at in [middle, top] {
            if let Some(at) = at {
                cx.simulate_mouse_move(at, None, none);
            }
            frames(3, 50, cx);
            shots.push(("under the pointer", Shot::take(cx)));
            if let Some(at) = at {
                cx.simulate_mouse_down(at, MouseButton::Left, none);
            }
            frames(3, 50, cx);
            shots.push(("pressed", Shot::take(cx)));
            if let Some(at) = at {
                cx.simulate_mouse_up(at, MouseButton::Left, none);
            }
            frames(2, 16, cx);
            frames(8, 100, cx);
            shots.push(("clicked", Shot::take(cx)));
        }
    }
    for used in used {
        if let Some(half) = *used {
            key("escape", cx);
            let away = point(px(HALF[0] * half as f32 + 4.), px(HALF[1] - 4.));
            cx.simulate_mouse_move(away, None, none);
        }
        frames(10, 100, cx);
        shots.push(("left", Shot::take(cx)));
        if let Some(half) = *used {
            // From the end nearest to the half, so that focus doesn't pass through the other one.
            cx.update(|window, cx| window.blur(cx));
            key(["tab", "shift-tab"][half], cx);
        }
        frames(4, 50, cx);
        shots.push((FOCUSED, Shot::take(cx)));
        if used.is_some() {
            key("enter", cx);
        }
        frames(4, 50, cx);
        frames(8, 100, cx);
        shots.push(("used by keyboard", Shot::take(cx)));
        if used.is_some() {
            key("escape", cx);
        }
        frames(10, 100, cx);
        shots.push(("closed", Shot::take(cx)));
    }
    shots
}

const FOCUSED: &str = "focused by keyboard";

/// How far a component reaches when it is used.
#[derive(PartialEq)]
enum Reach {
    /// It draws only near where it is.
    Itself,
    /// It opens something over the window, or changes all of it.
    Window,
}

fn check(reach: Reach, build: Build) {
    // Stops here if two elements have the same id while both are in use.
    play(build, &[Some(0), Some(1)]);
    let idle = play(build, &[None]);
    let mut wrong = Vec::new();
    for half in [0, 1] {
        if !idle[0]
            .1
            .half(half)
            .any(|node| has_name(node, &serde_json::Value::Null))
        {
            wrong.push(format!(
                "a screen reader finds nothing named in the {} one",
                ID[half]
            ));
        }
    }
    let mut nameless = idle[0].1.nameless.clone();
    for used in [0, 1] {
        let other = 1 - used;
        let played = play(build, &[Some(used)]);
        let mut changed = false;
        for ((when, shot), (_, idle)) in played.iter().zip(&idle) {
            nameless.extend(shot.nameless.clone());
            let mut note = |what: String| {
                wrong.push(format!("the {} one {when}: the other {what}", ID[used]));
            };
            for (id, (half, node)) in &idle.nodes {
                let now = shot.nodes.get(id).map(|(_, node)| node);
                if now != Some(node) && *half == used {
                    changed = true;
                } else if now != Some(node) && *half == other && reach == Reach::Itself {
                    let now = now.map(|node| node["aria"].to_string());
                    note(format!("went from {} to {now:?}", node["aria"]));
                }
            }
            changed |= shot.paint[used] != idle.paint[used] || shot.nodes.len() != idle.nodes.len();
            if reach == Reach::Itself && shot.paint[other] != idle.paint[other] {
                let new = shot.paint[other].difference(&idle.paint[other]).next();
                let old = idle.paint[other].difference(&shot.paint[other]).next();
                note(format!("is drawn differently: {new:?} for {old:?}"));
            }
        }
        if idle[0].1.half(used).any(is_control) {
            if !changed {
                wrong.push(format!("nothing happens to the {} one", ID[used]));
            }
            let focused = played.iter().find(|(when, _)| *when == FOCUSED);
            let (_, shot) = focused.expect("it was focused");
            let strays = |id| {
                idle[0]
                    .1
                    .nodes
                    .get(id)
                    .is_some_and(|(half, _)| *half != used)
            };
            if shot.focus.as_ref().is_none_or(strays) {
                let focus = shot.focus.as_ref().map(|id| &shot.nodes[id].1);
                wrong.push(format!(
                    "Tab doesn't reach the {} one but {focus:?}",
                    ID[used]
                ));
            }
        }
    }
    wrong.extend(
        nameless
            .iter()
            .map(|it| format!("a control without a name: {it}")),
    );
    let shown = wrong
        .iter()
        .take(8)
        .map(|it| it.chars().take(600).collect::<String>());
    assert!(
        wrong.is_empty(),
        "\n{}\n",
        shown.collect::<Vec<_>>().join("\n")
    );
}

/// `name: |half, window, cx| component`, and `name (window): ..` for one that opens something over
/// the window or changes all of it.
macro_rules! pairs {
    ($($name:ident $(($reach:ident))?: $build:expr;)*) => {$(
        #[test]
        fn $name() {
            #[allow(unused)]
            let mut reach = Reach::Itself;
            $(reach = pairs!(@$reach);)?
            check(reach, $build);
        }
    )*};
    (@window) => { Reach::Window };
}

/// Shorter than `into_any_element` in every line below.
fn any(element: impl IntoElement) -> AnyElement {
    element.into_any_element()
}

/// A button that opens what `build` makes, for what has no trigger of its own.
fn opened<E: IntoElement>(
    i: usize,
    window: &mut Window,
    cx: &mut App,
    build: impl FnOnce(bool, Entity<bool>) -> E,
) -> AnyElement {
    let open = window.use_keyed_state(ID[i], cx, |_, _| false);
    let panel = build(*open.read(cx), open.clone());
    let opener = button::Button::new((ID[i], 0usize)).label(NAME[i]);
    any(div()
        .child(opener.on_click(move |_, _, cx| open.write(cx, true)))
        .child(panel))
}

fn typed(i: usize, window: &mut Window, cx: &mut App) -> Entity<Field> {
    window.use_keyed_state(ID[i], cx, |window, cx| {
        Field::new(window, cx).placeholder(NAME[i])
    })
}

fn scroll(i: usize, window: &mut Window, cx: &mut App) -> ScrollHandle {
    let handle = window.use_keyed_state(ID[i], cx, |_, _| ScrollHandle::new());
    handle.read(cx).clone()
}

/// Something of the app's own in a component.
fn button(id: &'static str, label: &'static str) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .tab_index(0)
        .hover(|this| this.bg(gpui::red()))
        .child(text(label))
}

fn day(day: i8) -> Date {
    date(2026, 12, day)
}

pairs! {
    bookshelf: |i, _, _| any(bookshelf::Bookshelf::new(ID[i])
        .book(bookshelf::BookshelfBook::new("a", NAME[i], rgb(0x5b6248)))
        .book(bookshelf::BookshelfBook::new("b", "Walden", rgb(0xd9a93f))));
    dropdown_menu: |i, _, _| any(dropdown_menu::DropdownMenu::new(ID[i])
        .trigger(|menu, _, _| menu.attach(button("open", "File")))
        .entry(dropdown_menu::MenuItem::new("new").label(NAME[i]))
        .entry(dropdown_menu::MenuItem::new("open").label("Open")));
    before_after_slider: |i, _, _| any(before_after_slider::BeforeAfterSlider::new(ID[i])
        .before(div().size_full().bg(rgb(0x5b6248)))
        .after(div().size_full().bg(rgb(0xd9a93f)))
        .w(px(400.)));
    timeline: |i, _, _| any(timeline::Timeline::new(ID[i])
        .event(timeline::TimelineEvent::new("a", day(1), NAME[i]))
        .event(timeline::TimelineEvent::new("b", day(9), "Launch")));
    alert: |i, _, _| any(alert::Alert::new(ID[i]).title(NAME[i]).closable());
    collapsible: |i, _, _| any(collapsible::Collapsible::new(ID[i])
        .trigger(collapsible::CollapsibleTrigger::new().label(NAME[i]).indicator())
        .content(collapsible::CollapsibleContent::new().child(text("Hidden").id("text"))));
    aspect_ratio: |i, _, _| any(aspect_ratio::AspectRatio::new(ID[i])
        .image(aspect_ratio::AspectRatioImage::new("cabin.jpg", 1000., 667.).alt(NAME[i])));
    arc_picker: |i, _, _| any(arc_picker::ArcPicker::new(ID[i])
        .options([NAME[i], "Noon", "Dusk"].map(|it| arc_picker::ArcPickerOption::new(it, it))));
    sortable_stack: |i, _, _| any(sortable_stack::SortableList::new(ID[i], |it: &&str| *it, |it| *it)
        .default_items([NAME[i], "Noon", "Dusk"]));
    sortable_stack_of_parts: |i, _, _| any(sortable_stack::SortableList::new(ID[i], |it: &&str| *it, |it| *it)
        .default_items([NAME[i], "Noon", "Dusk"])
        .content(|list, _, _| {
            let rows = list.items().iter().map(|name| {
                list.item(*name).child(text(*name)).child(list.handle(*name))
            });
            div().child(list.group().items(rows)).child(list.undo_button())
        }));
    image_viewer (window): |i, _, _| any(image_viewer::ImageViewer::new(ID[i], ["coast", "forest"].map(
        |name| image_viewer::LightboxImage::new(name, "cabin.jpg", name, 160., 120.),
    )).label(NAME[i]));
    date_range_picker: |i, _, _| any(date_range_picker::DateRangePicker::new(ID[i])
        .default_value(date_range_picker::DateRange::new(day(2 + i as i8), day(9))));
    date_range_picker_dropdown: |i, _, _| any(date_range_picker::DateRangePicker::dropdown(ID[i])
        .label(NAME[i]));
    date_range_picker_of_parts: |i, _, _| any(date_range_picker::DateRangePicker::new(ID[i])
        .label(NAME[i])
        .content(|picker, _, _| date_range_picker::DateRangePickerCalendar::new(picker)
            .child(date_range_picker::DateRangePickerHeader::new(picker))
            .child(date_range_picker::DateRangePickerGrid::new(picker))
            .child(date_range_picker::DateRangePickerFooter::new(picker)
                .child(date_range_picker::DateRangePickerPreset::new(
                    picker,
                    "A week",
                    date_range_picker::DateRange::new(day(1), day(7)),
                ))
                .child(date_range_picker::DateRangePickerClear::new(picker)))));
    card: |i, _, _| any(card::Card::new(ID[i])
        .interactive()
        .child(card::CardHeader::new().title(NAME[i]).description("Check the details."))
        .child(card::CardFooter::new().child(card::above_card_target(button("ok", "OK")))));
    color_picker: |i, _, _| any(color_picker::ColorPicker::new(ID[i])
        .aria_label(NAME[i])
        .trigger(color_picker::ColorPickerTrigger::new)
        .child(|picker| color_picker::ColorPickerContent::new(picker)
            .area(color_picker::ColorPickerArea::new(picker))
            .child(color_picker::ColorPickerHexInput::new(picker))
            .child(color_picker::ColorPickerChannels::new(picker))
            .child(color_picker::ColorPickerPresets::new(picker)
                .child(color_picker::ColorPickerPreset::new(picker, "#3478f6")))));
    color_selector: |i, _, _| any(color_selector::ColorSelector::new(ID[i])
        .label(NAME[i])
        .item(color_selector::ColorSelectorItem::new("blue", rgb(0x3478f6), "Blue"))
        .item(color_selector::ColorSelectorItem::new("pink", rgb(0xe66aa4), "Pink")));
    pagination: |i, _, _| any(pagination::Pagination::new(ID[i], 20 + i));
    avatar: |i, _, _| any(avatar_group::Avatar::new(ID[i], NAME[i]));
    avatar_group: |i, _, _| any(avatar_group::AvatarGroup::new(
        ID[i],
        [NAME[i], "Leo Hart"].map(|name| avatar_group::AvatarGroupMember::new(name, name)),
    ));
    breadcrumb: |i, _, _| any(breadcrumb::Breadcrumb::new(ID[i])
        .item(breadcrumb::BreadcrumbItem::link("home", NAME[i], |_, _| {}))
        .item(breadcrumb::BreadcrumbItem::page("intro", "Introduction")));
    tilt_card: |i, _, _| any(tilt_card::TiltCard::new(ID[i]).p_8().child(text(NAME[i]).id("text")));
    button_: |i, _, _| any(button::Button::new(ID[i]).label(NAME[i]));
    button_link: |i, _, _| any(button::ButtonLink::new(ID[i], "https://beui.dev").label(NAME[i]));
    stateful_button: |i, _, _| any(button::StatefulButton::new(ID[i]).label(NAME[i]));
    metallic_button: |i, _, _| any(button::MetallicButton::new(ID[i]).label(NAME[i]));
    magnetic_button: |i, _, _| any(button::MagneticButton::new(ID[i]).label(NAME[i]));
    expanding_arrow_button: |i, _, _| any(
        expanding_arrow_button::ExpandingArrowButton::new(ID[i]).label(NAME[i])
    );
    hold_action_button: |i, _, _| any(
        expanding_arrow_button::HoldActionButton::new(ID[i]).label(NAME[i])
    );
    slide_action_button: |i, _, _| any(
        expanding_arrow_button::SlideActionButton::new(ID[i]).label(NAME[i])
    );
    expandable_button: |i, _, _| any(expandable_control::ExpandableButton::new(ID[i])
        .icon(lucide::BELL)
        .label(NAME[i]));
    expandable_chip: |i, _, _| any(expandable_control::ExpandableChip::new(ID[i])
        .label(NAME[i])
        .action(lucide::X.size_3p5(), "Remove"));
    adaptive_stepper: |i, _, _| any(adaptive_stepper::AdaptiveStepper::new(ID[i]).aria_label(NAME[i]));
    marquee: |i, _, _| any(marquee::Marquee::new(ID[i])
        .items(3, move |n, _, _| text([NAME[i], "Kyoto", "Lima"][n]).id("city").nowrap()));
    tabs: |i, _, _| any(tabs::Tabs::new(ID[i])
        .tab(tabs::Tab::new("a", NAME[i]))
        .tab(tabs::Tab::new("b", "Activity"))
        .content("a", text("High-level summary.").id("text"))
        .content("b", text("Recent events.").id("text")));
    switch: |i, _, _| any(switch::Switch::new(ID[i]).label(NAME[i]));
    input: |i, _, _| any(input::Input::new(ID[i]).label(NAME[i]));
    select: |i, _, _| any(select::Select::new(ID[i])
        .placeholder(NAME[i])
        .item(select::SelectItem::new("next").label("Next.js"))
        .item(select::SelectItem::new("astro").label("Astro")));
    morph_select: |i, _, _| any(select::MorphSelect::new(ID[i])
        .placeholder(NAME[i])
        .item(select::SelectItem::new("next").label("Next.js"))
        .item(select::SelectItem::new("astro").label("Astro")));
    combobox: |i, _, _| any(combobox::Combobox::new(ID[i])
        .placeholder(NAME[i])
        .entry(combobox::ComboboxItem::new("next").label("Next.js"))
        .entry(combobox::ComboboxItem::new("astro").label("Astro")));
    multi_select: |i, _, _| any(multi_select::MultiSelect::new(ID[i])
        .placeholder(NAME[i])
        .entry(multi_select::MultiSelectItem::new("design").label("Design"))
        .entry(multi_select::MultiSelectItem::new("research").label("Research")));
    checkbox: |i, _, _| any(checkbox::Checkbox::new(ID[i]).label(NAME[i]));
    radio: |i, _, _| any(radio::RadioGroup::new(ID[i])
        .item(radio::RadioGroupItem::new("starter").label(NAME[i]))
        .item(radio::RadioGroupItem::new("pro").label("Pro")));
    bottom_sheet (window): |i, window, cx| opened(i, window, cx, |open, state| {
        bottom_sheet::BottomSheet::new(ID[i])
            .title(NAME[i])
            .open(open)
            .on_open_change(move |open, _, cx| state.write(cx, open))
            .child(button("share", "Share"))
    });
    pull_to_refresh: |i, _, _| any(pull_to_refresh::PullToRefresh::new(ID[i])
        .aria_label(NAME[i])
        .h(px(480.))
        .on_refresh(|_, _| Task::ready(()))
        .child(text("Nothing new").id("text")));
    shared_layout_bg: |i, _, _| any(shared_layout_bg::SharedLayoutBg::new(ID[i])
        .child(button("a", NAME[i]))
        .child(button("b", "Drafts")));
    bounce_sidebar: |i, _, _| any(bounce_sidebar::BounceSidebar::new(ID[i])
        .item(bounce_sidebar::BounceSidebarItem::new("a", NAME[i]))
        .item(bounce_sidebar::BounceSidebarItem::new("b", "Motion"))
        .w(px(208.)));
    animated_sidebar: |i, _, _| any(div().w(px(600.)).h(px(400.)).child(
        animated_sidebar::AnimatedSidebarProvider::new(ID[i])
            .child(animated_sidebar::AnimatedSidebar::new().child(
                animated_sidebar::AnimatedSidebarContent::new().child(
                    animated_sidebar::AnimatedSidebarMenu::new("pages").child(
                        animated_sidebar::AnimatedSidebarMenuItem::new("inbox").child(
                            animated_sidebar::AnimatedSidebarMenuButton::new("inbox", NAME[i])
                                .icon(lucide::INBOX),
                        ).child(animated_sidebar::AnimatedSidebarMenuSub::new().child(
                            animated_sidebar::AnimatedSidebarMenuSubButton::new("spam", "Spam"),
                        )),
                    ),
                ),
            ))
            .child(animated_sidebar::AnimatedSidebarInset::new().child(
                animated_sidebar::AnimatedSidebarTrigger::new("toggle").child(lucide::PANEL_LEFT),
            ))
    ));
    file_tree: |i, _, _| any(file_tree::FileTree::new(ID[i])
        .child(file_tree::FileTreeFolder::new("src", "src")
            .child(file_tree::FileTreeFile::new("main", "main.rs")))
        .child(file_tree::FileTreeFile::new("readme", NAME[i])));
    preview_rail: |i, _, _| any(preview_rail::PreviewRail::new(ID[i])
        .item(preview_rail::PreviewRailItem::new("a", NAME[i]))
        .item(preview_rail::PreviewRailItem::new("b", "Usage")));
    dock: |i, _, _| any(dock::Dock::new(ID[i])
        .item(dock::DockItem::new("home").aria_label(NAME[i]).on_click(|_, _, _| {})
            .child(lucide::HOUSE.size_5()))
        .child(dock::DockSeparator::new())
        .item(dock::DockItem::new("settings").aria_label("Settings").on_click(|_, _, _| {})
            .child(lucide::SETTINGS.size_5())));
    tooltip: |i, _, _| any(tooltip::Tooltip::new(ID[i]).label("Copy").child(button("copy", NAME[i])));
    context_menu: |i, _, _| any(context_menu::ContextMenu::new(ID[i])
        .trigger(|menu, _, _| menu.attach(button("file", "notes.txt")))
        .entry(dropdown_menu::MenuItem::new("open").label(NAME[i])));
    popover: |i, _, _| any(popover::Popover::new(ID[i])
        .trigger(move |popover, _, _| popover.attach(button("open", NAME[i])))
        .content(|_, _, _| button("done", "Done")));
    morph_popover: |i, _, _| any(popover::MorphPopover::new(ID[i])
        .trigger(move |popover, _, _| popover.attach(button("open", NAME[i])))
        .content(|_, _, _| button("done", "Done")));
    morphing_modal (window): |i, window, cx| opened(i, window, cx, |open, state| {
        morphing_modal::MorphingModal::new(ID[i], move |_, _, _| any(button("done", NAME[i])))
            .view_id(open.then_some("options"))
            .on_close(move |_, cx| state.write(cx, false))
    });
    center_morph_modal (window): |i, _, _| any(center_morph_modal::CenterMorphModal::new(ID[i])
        .aria_label(NAME[i])
        .trigger(move |modal, _, _| {
            let modal = modal.clone();
            button("open", NAME[i]).on_click(move |_, window, cx| modal.toggle(window, cx))
        })
        .content(|_, _, _| button("done", "Done")));
    text_shimmer: |i, _, _| any(text_animation::TextShimmer::new(ID[i], NAME[i]));
    text_cascade: |i, _, _| any(text_animation::TextCascade::new(ID[i], NAME[i]));
    text_scramble: |i, _, _| any(text_animation::TextScramble::new(ID[i], NAME[i]));
    text_reveal: |i, _, _| any(text_animation::TextReveal::new(ID[i], NAME[i]));
    chromatic_text_reveal: |i, _, _| any(
        text_animation::ChromaticTextReveal::new(ID[i], NAME[i], ["natural.", "alive."])
    );
    number_ticker: |i, _, _| any(number::NumberTicker::new(ID[i], 12. + i as f64));
    animated_number: |i, _, _| any(number::AnimatedNumber::new(ID[i], 12. + i as f64));
    digit_swap: |i, _, _| any(number::DigitSwap::new(ID[i], ["4242", "0806"][i]));
    animated_badge: |i, _, _| any(animated_badge::AnimatedBadge::new(ID[i]).label(NAME[i]));
    action_swap_text: |i, _, _| any(action_swap::ActionSwapText::new(ID[i], NAME[i], NAME[i]));
    action_swap_icon: |i, _, _| any(div().child(action_swap::ActionSwapIcon::new(ID[i], "copy", lucide::COPY))
        .child(text(NAME[i]).id(ID[i])));
    action_swap_button: |i, _, _| any(action_swap::ActionSwapButton::new(ID[i])
        .item(action_swap::ActionSwapItem::new("copy", NAME[i]).icon(lucide::COPY))
        .item(action_swap::ActionSwapItem::new("copied", "Copied").icon(lucide::CHECK)));
    toaster (window): |i, _, _| any(div()
        .child(button(ID[i], NAME[i]).on_click(move |_, _, cx| {
            animated_toast_stack::Toast::success(NAME[i]).show(cx);
        }))
        .child(animated_toast_stack::Toaster::new((ID[i], 1usize))));
    animated_toast_stack: |i, window, cx| {
        let toasts = window.use_keyed_state(ID[i], cx, |_, cx| {
            let mut toasts = animated_toast_stack::ToastList::new();
            toasts.show(animated_toast_stack::Toast::success(NAME[i]), cx);
            toasts
        });
        any(animated_toast_stack::AnimatedToastStack::new(ID[i])
            .toasts(toasts.read(cx).toasts().to_vec())
            .on_dismiss(move |id, _, cx| toasts.update(cx, |toasts, cx| {
                toasts.dismiss(id);
                cx.notify();
            })))
    };
    theme_toggle (window): |i, _, _| any(theme_toggle::ThemeToggle::new(ID[i]).p_2p5());
    wave_reveal: |i, _, _| any(wave_reveal::WaveReveal::new(ID[i])
        .revealed(i == 0)
        .child(text("Upgrade to Pro").id("text"))
        .revealed_content(text("You're now on Pro").id("text")));
    animated_qr_code: |i, _, _| any(qr_code::AnimatedQrCode::new(ID[i], NAME[i]).shown(true));
    split_flap: |i, _, _| any(split_flap::SplitFlap::new(ID[i], NAME[i]));
    particle_morph: |i, _, _| any(particle_morph::ParticleMorph::new(ID[i], NAME[i]).h(px(208.)));
    bouncy_accordion: |i, _, _| any(bouncy_accordion::BouncyAccordion::new(ID[i])
        .item(bouncy_accordion::BouncyAccordionItem::new("a", NAME[i]).description(text("Nothing.")))
        .item(bouncy_accordion::BouncyAccordionItem::new("b", "Where?").description(text("Here."))));
    drawer (window): |i, window, cx| opened(i, window, cx, |open, state| {
        drawer::Drawer::new(ID[i])
            .aria_label(NAME[i])
            .open(open)
            .on_open_change(move |open, _, cx| state.write(cx, open))
            .child(button("share", "Share"))
    });
    parallax: |i, window, cx| {
        let scroll = scroll(i, window, cx);
        any(div().id(ID[i]).size(px(200.)).overflow_y_scroll().track_scroll(&scroll).child(
            scroll_animation::Parallax::new(ID[i]).container(&scroll).child(text(NAME[i]).id("text")),
        ))
    };
    scroll_progress: |i, window, cx| {
        let scroll = scroll(i, window, cx);
        any(div().relative().size(px(200.))
            .child(div().id(ID[i]).size_full().overflow_y_scroll().track_scroll(&scroll)
                .child(button("tall", NAME[i]).h(px(600.))))
            .child(scroll_animation::ScrollProgress::bar(ID[i]).container(&scroll)))
    };
    smooth_scroll: |i, _, _| any(scroll_animation::SmoothScroll::new(ID[i])
        .h(px(200.))
        .child(scroll_animation::ScrollTo::new("to").to("end").child(text(NAME[i]).id("label")))
        .child(div().h(px(400.)).bg(gpui::red()))
        .child(scroll_animation::scroll_target("end", text("The end").id("end"))));
    scroll_reveal: |i, window, cx| {
        let scroll = scroll(i, window, cx);
        any(div().id(ID[i]).size(px(200.)).overflow_y_scroll().track_scroll(&scroll).child(
            scroll_animation::ScrollReveal::new(ID[i]).container(&scroll).child(text(NAME[i]).id("text")),
        ))
    };
    range_slider: |i, _, _| any(range_slider::RangeSlider::new(ID[i]).aria_label(NAME[i]));
    ruler_slider: |i, _, _| any(range_slider::RulerSlider::new(ID[i]).aria_label(NAME[i]));
    wave_slider: |i, _, _| any(range_slider::WaveSlider::new(ID[i]).aria_label(NAME[i]));
    fluid_slider: |i, _, _| any(range_slider::FluidSlider::new(ID[i]).label(NAME[i]));
    inline_slider: |i, _, _| any(range_slider::InlineSlider::new(ID[i]).label(NAME[i]));
    bubble_slider: |i, _, _| any(range_slider::BubbleSlider::new(ID[i]).aria_label(NAME[i]));
    wheel_picker: |i, _, _| any(wheel_picker::WheelPicker::new(ID[i], [NAME[i], "Medium", "Large"]));
    table: |i, _, _| any(table::Table::new(ID[i], [NAME[i], "Leo"].into())
        .column(table::TableColumn::new("name", "Name").text(|name: &&str| *name).sortable())
        .row_id(|name, _| *name)
        .selectable());
    shader_background: |i, _, _| any(div().relative().size(px(200.))
        .child(shader_background::ShaderBackground::new(ID[i], shader_background::MeshGradient::new()))
        .child(text(NAME[i]).id(ID[i])));
    cylinder_carousel: |i, _, _| any(cylinder_carousel::CylinderCarousel::new(ID[i])
        .child(button("a", NAME[i]).size_full())
        .child(button("b", "Mars").size_full()));
    loader: |i, _, _| any(loader::Loader::new(ID[i]).label(NAME[i]));
}

pairs! {
    dot_histogram: |i, _, _| any(dot_histogram::DotHistogram::new(ID[i], vec![
        dot_histogram::DotHistogramPoint::new(0.4, date(2024, 3, 1)),
        dot_histogram::DotHistogramPoint::new(-1.2, date(2025, 8, 9)),
    ]).title(NAME[i]));
    line_chart: |i, _, _| any(line_chart::LineChart::new(
        ID[i],
        [line_chart::LineChartSeries::new("a", NAME[i], rgb(0x2563eb), [12., 30., 24.])],
        ["Mon", "Tue", "Wed"],
    ));
    bar_chart: |i, _, _| any(bar_chart::BarChart::new(
        ID[i],
        [bar_chart::BarChartSeries::new("a", NAME[i], rgb(0x2563eb), [12., 30., 24.])],
        ["Europe", "Asia", "Africa"],
    ));
    sparkline: |i, _, _| any(sparkline::Sparkline::new(ID[i], NAME[i], [12., 14., 11., 18., 21.]));
    sankey_chart: |i, _, _| any(sankey_chart::SankeyChart::new(
        ID[i],
        [
            sankey_chart::SankeyNode::new("ads", NAME[i]),
            sankey_chart::SankeyNode::new("landing", "Landing page"),
            sankey_chart::SankeyNode::new("left", "Left"),
        ],
        [
            sankey_chart::SankeyLink::new("ads", "landing", 640.),
            sankey_chart::SankeyLink::new("landing", "left", 210.),
        ],
    ));
    treemap: |i, _, _| any(treemap::Treemap::new(ID[i], [
        treemap::TreemapNode::leaf("photos", NAME[i], 48.),
        treemap::TreemapNode::leaf("apps", "Apps", 31.),
    ]));
    candlestick_chart: |i, _, _| any(candlestick_chart::CandlestickChart::new(
        ID[i],
        [("a", 9., 12.), ("b", 12., 10.), ("c", 10., 14.)].map(|(id, open, close)| {
            candlestick_chart::Candle {
                id: id.into(),
                label: NAME[i].into(),
                open,
                high: 15.,
                low: 8.,
                close,
                volume: 100.,
            }
        }),
    ));
    donut_chart: |i, _, _| any(donut_chart::DonutChart::new(ID[i], [
        donut_chart::DonutSegment::new("team", NAME[i], rgb(0x2563eb), 42_900.),
        donut_chart::DonutSegment::new("starter", "Starter", rgb(0xfbbf24), 18_400.),
    ]));
    volume_profile: |i, _, _| any(volume_profile::VolumeProfile::new(ID[i], [
        volume_profile::VolumeProfileBin::new("a", 100., 101., 12.),
        volume_profile::VolumeProfileBin::new("b", 101., 102., 40.),
    ]).label(NAME[i]));
    status_bar: |i, _, _| any(status_bar::StatusBar::new(ID[i], [
        status_bar::StatusBarDatum::new("a", NAME[i], "operational"),
        status_bar::StatusBarDatum::new("b", "Oct 7", "outage"),
    ]));
    composition_chart: |i, _, _| any(composition_chart::CompositionChart::new(
        ID[i],
        [
            composition_chart::CompositionSeries::new("a", NAME[i], rgb(0x38bdf8), [24., 31.]),
            composition_chart::CompositionSeries::new("b", "Email", rgb(0xf472b6), [5., 8.]),
        ],
        ["Aug 1", "Aug 2"],
    ));
    funnel_chart: |i, _, _| any(funnel_chart::FunnelChart::new(ID[i], [
        funnel_chart::FunnelStage::new("a", NAME[i], 24_000.),
        funnel_chart::FunnelStage::new("b", "Signed up", 15_600.),
    ]));
    liquidity_heatmap: |i, _, _| any(liquidity_heatmap::LiquidityHeatmap::new(ID[i], [
        liquidity_heatmap::LiquiditySnapshot::new("1", NAME[i], [(246., 120.), (245.5, 800.)]),
        liquidity_heatmap::LiquiditySnapshot::new("2", "14:02", [(246., 340.), (245.5, 610.)]),
    ]));
    bump_chart: |i, _, _| any(bump_chart::BumpChart::new(
        ID[i],
        [
            bump_chart::BumpChartSeries::new("a", NAME[i], [2, 1, 1]),
            bump_chart::BumpChartSeries::new("b", "Canvas", [1, 2, 2]),
        ],
        ["Apr", "May", "Jun"],
    ));
    order_book: |i, _, _| any(order_book::OrderBook::new(
        ID[i],
        [(245.7, 194.), (245.55, 543.)],
        [(246., 284.), (246.15, 574.)],
    ).base_symbol(NAME[i]));
    heat_calendar: |i, _, _| any(heat_calendar::HeatCalendar::new(
        ID[i],
        [vec![0.2, 0.9, 0.], vec![0.5, 1., 0.4]],
    ).unit(NAME[i]));
    returns_calendar: |i, _, _| any(returns_calendar::ReturnsCalendar::new(ID[i], [
        (2025 - i as i32, vec![1.2, -0.4, 3.1, 0.8]),
        (2026, vec![-3.2, 5.1, 0.6]),
    ]));
    price_target_fan: |i, _, _| any(price_target_fan::PriceTargetFan::new(ID[i], 178.52, [
        price_target_fan::PriceTarget::new(NAME[i], 232., 9),
        price_target_fan::PriceTarget::new("Mean", 205., 34),
        price_target_fan::PriceTarget::new("Low", 168., 6),
    ]).history([(day(1), 180.5), (day(9), 177.3)]));
    crash: |i, _, _| any(crash::Crash::new(ID[i]));
    mines: |i, _, _| any(mines::Mines::new(ID[i]));
    plinko: |i, _, _| any(plinko::Plinko::new(ID[i]));
    slide_game: |i, _, _| any(slide_game::SlideGame::new(ID[i]));
    like_button: |i, _, _| any(like_button::LikeButton::new(ID[i]).count(128));
    bookmark_button: |i, _, _| any(bookmark_button::BookmarkButton::new(ID[i]).name(NAME[i]));
    upvote_button: |i, _, _| any(upvote_button::UpvoteButton::new(ID[i], 482));
    copy_button: |i, _, _| any(copy_button::CopyButton::new(ID[i], NAME[i]).show_label());
    text_morph: |i, _, _| any(text_morph::TextMorph::new(ID[i], NAME[i]));
    follow_button: |i, _, _| any(follow_button::FollowButton::new(ID[i]).name(NAME[i]));
    star_rating: |i, _, _| any(star_rating::StarRating::new(ID[i]));
    add_to_cart: |i, _, _| any(add_to_cart::AddToCart::new(ID[i]));
    delete_button: |i, _, _| any(delete_button::DeleteButton::new(ID[i])
        .on_delete(|_, _| Task::ready(Ok(()))));
    download_button: |i, _, _| any(download_button::DownloadButton::new(ID[i])
        .on_download(|_, _, _| Task::ready(Ok(()))));
    send_button: |i, _, _| any(send_button::SendButton::new(ID[i])
        .on_send(|_, _| Task::ready(Ok(()))));
    refresh_button: |i, _, _| any(refresh_button::RefreshButton::new(ID[i])
        .on_refresh(|_, _| Task::ready(Ok(()))));
    message_status: |i, _, _| any(message_status::MessageStatus::new(
        ID[i],
        message_status::MessageStatusValue::Delivered,
    ));
    notification_bell: |i, _, _| any(notification_bell::NotificationBell::new(ID[i]).count(3 + i));
    reaction_picker: |i, _, _| any(reaction_picker::ReactionPicker::new(ID[i]).count(24));
    share_button: |i, _, _| any(share_button::ShareButton::new(ID[i])
        .on_action(|_, _, _| Task::ready(Ok(()))));
    mute_toggle: |i, _, _| any(mute_toggle::MuteToggle::new(ID[i]));
    lock_toggle: |i, _, _| any(lock_toggle::LockToggle::new(ID[i]));
    poll_vote: |i, _, _| any(poll_vote::PollVote::new(ID[i]).options([
        poll_vote::PollOption::new("a", NAME[i], 42),
        poll_vote::PollOption::new("b", "Easing curves", 27),
    ]));
    status_icon: |i, _, _| any(status_icon::StatusIcon::new(ID[i], status_icon::Status::Syncing));
    confetti_ (window): |i, _, _| any(button(ID[i], NAME[i]).on_click(|_, window, cx| {
        confetti::Confetti::new().throw(window, cx).detach();
    }));
    click_burst: |i, _, _| any(click_burst::ClickBurst::new(ID[i]).child(button("save", NAME[i])));
    clap_button: |i, _, _| any(clap_button::ClapButton::new(ID[i]));
    password_reveal: |i, window, cx| any(password_reveal::PasswordReveal::new(&typed(i, window, cx)));
    task_check: |i, _, _| any(task_check::TaskCheck::new(ID[i]).label(NAME[i]));
    resend_button: |i, _, _| any(resend_button::ResendButton::new(ID[i]).seconds(60));
    pin_button: |i, _, _| any(pin_button::PinButton::new(ID[i]).name(NAME[i]));
    back_to_top: |i, window, cx| {
        let scroll = scroll(i, window, cx);
        any(div().relative().size(px(200.))
            .child(div().id(ID[i]).size_full().overflow_y_scroll().track_scroll(&scroll)
                .child(button("tall", NAME[i]).h(px(600.))))
            .child(back_to_top::BackToTop::new(ID[i], &scroll).absolute().right_3().bottom_3()))
    };
    voice_orb: |i, _, _| any(voice_orb::VoiceOrb::new(ID[i]).aria_label(NAME[i]));
    voice_note: |i, _, _| any(voice_note::VoiceNote::new(ID[i]));
    context_meter: |i, _, _| any(context_meter::ContextMeter::new(ID[i], 200_000)
        .segment(context_meter::ContextSegment::new("a", NAME[i], 6_200)));
    message_bubble: |i, _, _| any(message_bubble::MessageBubble::new(ID[i])
        .child(text(NAME[i]).id("text")));
    message_bubble_group: |i, _, _| any(message_bubble::MessageBubbleGroup::new()
        .bubble(message_bubble::MessageBubble::new((ID[i], 1usize)).child(text(NAME[i]).id("text")))
        .bubble(message_bubble::MessageBubble::new((ID[i], 2usize)).child(text("More?").id("text"))));
    message_bubble_collapsible: |i, _, _| any(div().w(px(200.)).child(
        message_bubble::MessageBubbleCollapsible::new(ID[i])
            .collapsed_lines(1)
            .paragraph(text(NAME[i]))
            .paragraph(text("Before publishing, run the accessibility suite once more.")),
    ));
    message: |i, _, _| any(message::Message::new(ID[i], message::MessageFrom::User)
        .child(message::MessageContent::new().child(
            message_bubble::MessageBubble::new("bubble").child(text(NAME[i]).id("text")),
        )));
    message_group: |i, _, _| any(message::MessageGroup::new().message(
        message::Message::new(ID[i], message::MessageFrom::User).child(text(NAME[i]).id("text")),
    ));
    message_avatar: |i, _, _| any(div()
        .child(message::MessageAvatar::new().child(lucide::BOT.size_3p5()))
        .child(text(NAME[i]).id(ID[i])));
    message_typing: |i, _, _| any(message::MessageTyping::new(ID[i]));
    message_scroller: |i, _, _| any(message_scroller::MessageScroller::new(ID[i])
        .messages([NAME[i], "More?"], move |index, _, _| {
            button("message", [NAME[i], "More?"][index]).w_full()
        })
        .h(px(300.)));
    prompt_input: |i, _, _| any(prompt_input::PromptInput::new(ID[i]).models([
        prompt_input::PromptModel::new("fast", NAME[i]),
        prompt_input::PromptModel::new("smart", "Smart"),
    ]));
    todo_list: |i, _, _| any(todo_list::TodoList::new(ID[i]).title(NAME[i]).items([
        todo_list::TodoItem::new("read", "Read the code"),
        todo_list::TodoItem::new("test", "Run the tests"),
    ]));
    code_block: |i, _, _| any(code_block::CodeBlock::new(ID[i], "let total = items.len();")
        .filename(NAME[i]));
    approval_card: |i, _, _| any(approval_card::ApprovalCard::new(ID[i]).title(NAME[i]));
    file_diff: |i, _, _| any(file_diff::FileDiff::new(ID[i], NAME[i]).lines([
        file_diff::FileDiffLine::removed("1", "return execute(task);").old_line(19),
        file_diff::FileDiffLine::added("2", "return await execute(task);").new_line(19),
    ]));
    tool_result: |i, _, _| any(tool_result::ToolResult::new(ID[i], "terminal.run", NAME[i])
        .child(tool_result::ToolResultOutput::new("output", "$ cargo test")));
    streaming_response: |i, _, _| any(streaming_response::StreamingResponse::new(ID[i])
        .paragraph(NAME[i])
        .code_block("let done = true;"));
    image_generation: |i, _, _| any(image_generation::ImageGeneration::new(ID[i]).prompt(NAME[i]));
    tool_approval: |i, _, _| any(tool_approval::ToolApproval::new(ID[i], NAME[i])
        .parameter(tool_approval::ToolParameter::new("command", "Command").value(text("bun test")))
        .on_approve(|_, _| {})
        .on_deny(|_, _| {}));
    citations: |i, _, _| any(div()
        .child(citations::CitedText::new((ID[i], 0usize))
            .text("Springs carry their speed along ")
            .citation(citations::Citation::new(ID[i], 1).source(NAME[i], "motion")))
        .child(citations::Citations::new(ID[i])
            .id_prefix(NAME[i])
            .citation(citations::CitationItem::new("motion", "Motion docs").url("https://motion.dev"))));
    citation_list: |i, _, _| any(citations::CitationList::new(ID[i])
        .id_prefix(NAME[i])
        .citations([citations::CitationItem::new("handbook", NAME[i]).url("https://motion.dev")]));
    agent_activity: |i, _, _| any(agent_activity::AgentActivity::new(ID[i])
        .item(agent_activity::AgentActivityStep::new("brief", NAME[i]))
        .item(agent_activity::AgentActivityTool::new("edit", "edit", "plan.ts").additions(42)));
    thinking_shimmer: |i, _, _| any(loading_states::ThinkingShimmer::new(ID[i]));
    agent_progress: |i, _, _| any(loading_states::AgentProgress::new(ID[i]).label(NAME[i]));
    reasoning_text: |i, _, _| any(loading_states::ReasoningText::new(ID[i])
        .phrases([NAME[i], "Reading", "Composing"]));
    ai_sidebar: |i, _, _| any(ai_sidebar::AiSidebar::new(ID[i]).default_items([
        ai_sidebar::SidebarResource::project("site", NAME[i])
            .children([ai_sidebar::SidebarResource::file("brief", "Launch brief")]),
        ai_sidebar::SidebarResource::bookmark("docs", "Platform docs"),
    ]));
    chat_app: |i, _, _| any(chat_app::ChatApp::new(ID[i])
        .h(px(400.))
        .child(animated_sidebar::AnimatedSidebar::new().child(
            animated_sidebar::AnimatedSidebarContent::new().child(button("chats", NAME[i])),
        ))
        .child(animated_sidebar::AnimatedSidebarInset::new()
            .child(button("new", "New chat").w_full())
            .child(animated_sidebar::AnimatedSidebarTrigger::new("toggle").child(lucide::PANEL_LEFT))
            .child(prompt_input::PromptInput::new("prompt"))));
    infinite_masonry: |i, _, _| any(infinite_masonry::InfiniteMasonry::new(ID[i], 6, move |n, _, _| {
        any(text(NAME[i]).id(("text", n)))
    }).h(px(300.)));
    notification_stack: |i, _, _| any(notification_stack::NotificationStack::new(ID[i], [
        notification_stack::NotificationStackItem::new("import", NAME[i]),
        notification_stack::NotificationStackItem::new("sync", "Product sync fixed"),
    ]));
    project_folder (window): |i, _, _| any(project_folder::ProjectFolder::new(ID[i], NAME[i]).previews(
        ["Logo", "Colors"].map(|name| {
            project_folder::ProjectFolderPreview::new(name, move |_, _| div().child(text(name)))
        }),
    ));
    card_folder: |i, _, _| any(card_folder::CardFolder::new(ID[i], NAME[i])
        .card_number("4242 4242 4242 0806")
        .cvv("123")
        .card(div().size_full().bg(rgb(0x202120))));
    knockout_bracket: |i, _, _| any(knockout_bracket::KnockoutBracket::new(ID[i]).rounds(cup(i)));
    knockout_wheel: |i, _, _| any(knockout_bracket::KnockoutWheel::new(ID[i]).rounds(cup(i)));
    availability_scheduler: |i, _, _| any(
        availability_scheduler::AvailabilityScheduler::new(ID[i])
    );
    flight_seat_map: |i, _, _| any(flight_seat_map::FlightSeatMap::new(
        ID[i],
        flight_seat_map::SeatMapLayout::new(["A", "B", "", "C", "D"])
            .section(flight_seat_map::SeatSection::new(1, 4)),
    ).passengers([flight_seat_map::SeatPassenger::new("p1", NAME[i])]));
    swap: |i, _, _| any(swap::MultiChainSwap::new(ID[i])
        .chains([swap::Chain::new("eth", "Ethereum", "Ξ")])
        .tokens([
            swap::Token::new("eth", "ETH", "Ether", "eth").balance(1.245).usd(3142.),
            swap::Token::new("usdc", "USDC", "USD Coin", "eth").balance(4521.).usd(1.),
        ])
        .default_from("eth")
        .default_to("usdc"));
    dynamic_island: |i, _, _| any(dynamic_island::DynamicIsland::new(ID[i])
        .view(Some("call".into()))
        .compact(text("9:41").id("time"))
        .child(dynamic_island::DynamicIslandView::new("call").child(text(NAME[i]).id("title"))));
    command_palette (window): |i, window, cx| opened(i, window, cx, |open, state| {
        command_palette::CommandPalette::new(ID[i])
            .items([
                command_palette::CommandItem::new("home", NAME[i]),
                command_palette::CommandItem::new("new", "Create document"),
            ])
            .open(open)
            .on_open_change(move |open, _, cx| state.write(cx, open))
    });
    morphing_search: |i, _, _| any(morphing_search::MorphingSearch::new(ID[i])
        .items([morphing_search::MorphingSearchItem::new("tokens", NAME[i])]));
    morphing_search_chips: |i, _, _| any(morphing_search::MorphingSearchChips::new(ID[i])
        .suggestions([NAME[i], "dark mode"]));
    expandable_action_bar: |i, _, _| any(expandable_action_bar::ExpandableActionBar::new(ID[i])
        .item(expandable_action_bar::ExpandableActionBarItem::new("a", NAME[i]).icon(lucide::COPY))
        .item(expandable_action_bar::ExpandableActionBarItem::new("b", "Alerts").icon(lucide::BELL)));
    overflow_actions: |i, _, _| any(overflow_actions::OverflowActions::new(ID[i])
        .primary_action(overflow_actions::OverflowActionItem::new("pin", NAME[i]).icon(lucide::PIN))
        .overflow_action(overflow_actions::OverflowActionItem::new("b", "Branch")
            .icon(lucide::GIT_BRANCH)));
    expandable_tabs: |i, _, _| any(expandable_tabs::ExpandableTabs::new(ID[i]).item(
        expandable_tabs::ExpandableTabsItem::new("inbox", NAME[i])
            .icon(lucide::INBOX)
            .content(|_, _| div().w(px(240.)).child(text("Nothing new.").id("text"))),
    ));
    morphing_tabs: |i, _, _| any(morphing_tabs::MorphingTabs::new(ID[i])
        .tab(morphing_tabs::MorphingTab::new("a", NAME[i]).content(|_, _| text("One").id("text")))
        .tab(morphing_tabs::MorphingTab::new("b", "Archive").content(|_, _| text("Two").id("text"))));
    swipe_deck: |i, _, _| any(swipe_deck::SwipeDeck::new(ID[i]).cards([NAME[i], "Loft"].map(|name| {
        swipe_deck::SwipeCard::new(name, name, move |_, _| any(div().p_4().child(text(name))))
    })));
    swipeable_list: |i, _, _| any(swipeable_list::SwipeableList::new(ID[i]).item(
        swipeable_list::SwipeItem::new("brief").title(NAME[i]).right_actions([
            swipeable_list::SwipeAction::new("trash", "Trash", lucide::TRASH_2),
        ]),
    ));
    attachment_upload: |i, _, _| any(file_upload::AttachmentUpload::new(ID[i]).default_value([
        file_upload::AttachmentUploadItem::new("a", NAME[i], file_upload::AttachmentKind::File),
    ]));
    file_upload_: |i, _, _| any(file_upload::FileUpload::new(ID[i]).title(NAME[i]));
    prediction_market: |i, _, _| any(prediction_market::PredictionMarket::new(ID[i]).outcomes([
        prediction_market::PredictionMarketOutcome::new("yes", NAME[i], 0.167),
        prediction_market::PredictionMarketOutcome::new("no", "No", 0.834),
    ]));
    prediction_market_card: |i, _, _| any(
        prediction_market::PredictionMarketCard::new(ID[i], NAME[i])
            .outcome(prediction_market::MarketOutcome::new("a", "Celtics", 0.51))
            .outcome(prediction_market::MarketOutcome::new("b", "Lakers", 0.49))
    );
    wallet_card: |i, _, _| any(wallet_card::WalletCard::new(ID[i], 1204.5).accounts([
        wallet_card::WalletAccount::new("a", NAME[i], "0x8f3Cb1a29e4D7c6F1B2a3E9d0C4b5A6f7D8e9C0b"),
        wallet_card::WalletAccount::new("b", "Cold", "0x9F8e7D6c5B4a3E2d1C0b9A8f7E6d5C4b3A2e1F0d"),
    ]));
    otp_input: |i, _, _| any(otp_input::OtpInput::new(ID[i]).label(NAME[i]));
    signup_form: |i, _, _| any(signup_form::SignUpForm::new(ID[i]));
    card_dealer: |i, _, _| any(card_dealer::CardDealer::new(ID[i])
        .cards([
            card_dealer::DealerCard::new("A", card_dealer::DealerZone::Hand, NAME[i]),
            card_dealer::DealerCard::new("K", card_dealer::DealerZone::Deck, "King of spades"),
        ])
        .face(|card, _, _| div().size_full().child(text(card.id.clone()))));
    bloom_menu: |i, _, _| any(bloom_menu::BloomMenu::new(ID[i]).items([
        bloom_menu::BloomItem::new(NAME[i], lucide::FILE_TEXT),
        bloom_menu::BloomItem::new("Table", lucide::TABLE),
    ]));
    liquid_action_menu: |i, _, _| any(liquid_action_menu::LiquidActionMenu::new(ID[i]).items([
        liquid_action_menu::LiquidAction::new("a", NAME[i]).icon(lucide::UPLOAD),
        liquid_action_menu::LiquidAction::new("b", "New note").icon(lucide::SQUARE_PEN),
    ]));
    feedback_widget: |i, _, _| any(div().relative().size(px(500.))
        .child(feedback_widget::FeedbackWidget::new(ID[i])));
    not_found_glitch: |i, _, _| any(not_found::NotFoundGlitch::new(ID[i]).on_home(|_, _, _| {}));
    not_found_magnetic: |i, _, _| any(not_found::NotFoundMagnetic::new(ID[i]).on_home(|_, _, _| {}));
    not_found_spotlight: |i, _, _| any(
        not_found::NotFoundSpotlight::new(ID[i]).on_home(|_, _, _| {})
    );
    not_found_stacked: |i, _, _| any(not_found::NotFoundStacked::new(ID[i]).caption(NAME[i]));
    not_found_terminal: |i, _, _| any(not_found::NotFoundTerminal::new(ID[i]).error(NAME[i]));
}

fn cup(i: usize) -> [knockout_bracket::Round; 2] {
    use knockout_bracket::{Match, MatchSide, Round, Team, Winner};
    let side = |name, score| MatchSide::new(Team::new(name)).score(score);
    [
        Round::new(
            NAME[i],
            [
                Match::new("sf-1", side("Cloud9", 2), side("T1", 1)).winner(Winner::Home),
                Match::new("sf-2", side("G2", 0), side("Fnatic", 2)).winner(Winner::Away),
            ],
        ),
        Round::new(
            "Final",
            [Match::new("f", MatchSide::tbd(), MatchSide::tbd())],
        ),
    ]
}

/// A new component belongs in this file. Its parts, which start with its name, come with it.
#[test]
fn every_component_is_here() {
    let here = include_str!("pairs.rs");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let catalog = std::fs::read_to_string(root.join("../../docs/catalog.json"));
    let catalog: serde_json::Value = serde_json::from_str(&catalog.unwrap()).unwrap();
    let mut missing = Vec::new();
    for unit in catalog["units"].as_array().unwrap() {
        let module = unit["module"].as_str().unwrap();
        // It has no element.
        if module != "sounds" && !here.contains(&format!("{module}::")) {
            missing.push(module.to_string());
        }
        let folder = root.join("src/components").join(module);
        let files = std::fs::read_dir(&folder).into_iter().flatten();
        let files = files.map(|file| file.unwrap().path());
        for file in files
            .chain([folder.with_extension("rs")])
            .filter(|it| it.is_file())
        {
            let source = std::fs::read_to_string(file).unwrap();
            for (derive, line) in source.lines().zip(source.lines().skip(1)) {
                let name = line.strip_prefix("pub struct ").unwrap_or_default();
                let name = name.split(|it: char| !it.is_alphanumeric()).next().unwrap();
                if !derive.starts_with("#[derive(IntoElement") || name.is_empty() {
                    continue;
                }
                let words = here.split(|it: char| !it.is_alphanumeric());
                let known = |word: &str| word.len() > 3 && name.starts_with(word);
                if !words.into_iter().any(known) {
                    missing.push(name.to_string());
                }
            }
        }
    }
    assert!(missing.is_empty(), "not in pairs.rs: {missing:?}");
}

/// These show nothing until they open, and one can still be leaving as another comes.
#[test]
fn panels_that_are_open_together() {
    let panels: [Build; 4] = [
        |i, _, _| {
            any(bottom_sheet::BottomSheet::new(ID[i])
                .title(NAME[i])
                .open(true))
        },
        |i, _, _| any(drawer::Drawer::new(ID[i]).aria_label(NAME[i]).open(true)),
        |i, _, _| {
            let modal =
                morphing_modal::MorphingModal::new(ID[i], |_, _, _| any(button("ok", "OK")));
            any(modal.view_id(Some("options")))
        },
        |i, _, _| {
            let home = command_palette::CommandItem::new("home", NAME[i]);
            let palette = command_palette::CommandPalette::new(ID[i]);
            any(palette.items([home]).open(true))
        },
    ];
    for panel in panels {
        play(panel, &[None]);
    }
}
