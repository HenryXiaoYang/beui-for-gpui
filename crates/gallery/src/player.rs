//! Plays a scenario against a story without a window. parity/chrome/player.mjs plays the same file
//! against beUI, step for step.

use crate::{Story, parity};
use anyhow::{Context as _, Result};
use beui::{ActiveTheme as _, TailwindExt as _, Theme};
use gpui::{
    AnyWindowHandle, App, Context, HeadlessAppContext, IntoElement, KeyUpEvent, Keystroke,
    Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _,
    Pixels, PlatformInput, Point, Render, ScrollDelta, ScrollEvent, Styled as _, TestAppContext,
    TestDispatcher, VisualTestContext, Window, div, point, prelude::*, px, size,
};
use serde::Deserialize;
use std::{fs, sync::Arc, time::Duration};

const STEP: u64 = 16;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Scenario {
    #[serde(default = "default_size")]
    size: [f32; 2],
    #[serde(default = "default_themes")]
    themes: Vec<String>,
    /// What the clock on the wall says as it starts.
    #[serde(default = "default_time")]
    time: jiff::Timestamp,
    #[serde(default)]
    reduced_motion: bool,
    steps: Vec<Step>,
}

fn default_size() -> [f32; 2] {
    [640., 480.]
}

fn default_time() -> jiff::Timestamp {
    jiff::Timestamp::constant(1_798_191_660, 0)
}

fn default_themes() -> Vec<String> {
    vec!["light".into(), "dark".into()]
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Step {
    /// Milliseconds.
    Wait(u64),
    Shot(String),
    Move([f32; 2]),
    Down(Button),
    Up(Button),
    Click([f32; 2]),
    Drag {
        to: [f32; 2],
        #[serde(default = "default_drag")]
        ms: u64,
    },
    /// As a browser's wheel event: positive scrolls down.
    Scroll([f32; 2]),
    Key(String),
    Type(String),
}

fn default_drag() -> u64 {
    160
}

/// `true` for the left button, or its name.
#[derive(Deserialize)]
#[serde(untagged)]
enum Button {
    Left(#[expect(dead_code)] bool),
    Named(String),
}

impl Button {
    fn button(&self) -> MouseButton {
        match self {
            Self::Named(name) if name == "right" => MouseButton::Right,
            _ => MouseButton::Left,
        }
    }
}

pub struct Stage(pub &'static Story);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let story = (self.0.render)(window, cx);
        let root = div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            // Chrome puts a height that falls between two device pixels on the farther one, GPUI's
            // layout on the nearer. This decides only such ties. Widths come from text, which is
            // rounded already.
            .pt(gpui::relative(0.0001))
            .bg(theme.background)
            .text_color(theme.foreground)
            .font_family(beui::font::SANS)
            .type_base()
            .child(story);
        beui::interaction::browser_focus(root, window, cx)
    }
}

fn scenario(story: &Story) -> Result<Scenario> {
    let file = parity().join(format!("scenarios/{}.json", story.key));
    let text = fs::read_to_string(&file).with_context(|| format!("reading {}", file.display()))?;
    serde_json::from_str(&text).with_context(|| format!("parsing {}", file.display()))
}

thread_local! {
    /// What a screen reader saw in the last frame.
    static LAST_TREE: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// Plays the scenario with a screen reader connected. GPUI then stops the app if two elements that
/// it reads share an id, which also mixes up their clicks and hover.
pub fn audit(story: &'static Story) -> Result<()> {
    let scenario = scenario(story)?;
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|info| {
        let message = info.payload_as_str().unwrap_or_default().to_string();
        let id = message.split(['#', '.']).nth(1).unwrap_or_default();
        let tree = LAST_TREE.take();
        let tree: serde_json::Value = serde_json::from_str(&tree).unwrap_or_default();
        let node = tree["nodes"].as_object().into_iter().flatten();
        let node = node
            .map(|(_, node)| node)
            .find(|node| node["accesskit_id"] == id);
        eprintln!("{message}\n{}", node.cloned().unwrap_or_default());
    }));
    let played = std::panic::catch_unwind(|| {
        Player::new(story, &scenario, &scenario.themes[0], true)?.run(story, &scenario, "")
    });
    std::panic::set_hook(hook);
    played.unwrap_or_else(|_| anyhow::bail!("{} does not work with a screen reader", story.key))
}

pub fn play(story: &'static Story) -> Result<()> {
    let scenario = scenario(story)?;
    for theme in &scenario.themes {
        Player::new(story, &scenario, theme, false)?.run(story, &scenario, theme)?;
    }
    Ok(())
}

pub const MEASURED: &str = "story\tframes asked of 125\tof those unchanged\tframe us\tslow frame us\tallocations per frame\tfirst picture ms\tlater picture ms\tgraphics MB\tplayed frame us\tslow played frame us\tslowest played frame us\tslow played picture ms\tslowest played picture ms";

/// Leaves the story alone, then draws it again and again. Prints what [`MEASURED`] names: how often it
/// asks for a frame while nothing happens, how many of those frames change nothing, and what one costs.
/// Then plays its scenario and prints what the frames cost in which something is clicked, dragged, typed
/// or moving.
pub fn measure(story: &'static Story) -> Result<()> {
    const DRAWS: usize = 60;
    let scenario = scenario(story)?;
    let mut player = Player::new(story, &scenario, &scenario.themes[0], false)?;
    let picture = |player: &mut Player| -> Result<(Vec<u8>, f64)> {
        let Screen::Picture(cx) = &mut player.cx else {
            unreachable!()
        };
        let start = std::time::Instant::now();
        let image = cx.capture_screenshot(player.window)?;
        Ok((image.into_raw(), start.elapsed().as_secs_f64() * 1e3))
    };
    let (_, first) = picture(&mut player)?;
    let mut again = (0..5)
        .map(|_| Ok(picture(&mut player)?.1))
        .collect::<Result<Vec<_>>>()?;
    again.sort_by(f64::total_cmp);
    player.wait(6000)?;
    let (mut idle, mut wasted) = (0, 0);
    let mut shown = picture(&mut player)?.0;
    for _ in 0..125 {
        player.cx.advance_clock(Duration::from_millis(STEP));
        if player.settle()? > 0 {
            idle += 1;
            let now = picture(&mut player)?.0;
            wasted += u32::from(now == shown);
            shown = now;
        }
    }
    let mut times = Vec::new();
    let mut allocations = 0;
    for _ in 0..DRAWS {
        player.cx.advance_clock(Duration::from_millis(STEP));
        let before = crate::ALLOCATED.load(std::sync::atomic::Ordering::Relaxed);
        let start = std::time::Instant::now();
        player
            .cx
            .update_window(player.window, |window, _| window.refresh())?;
        player.settle()?;
        times.push(start.elapsed().as_secs_f64() * 1e6);
        allocations += crate::ALLOCATED.load(std::sync::atomic::Ordering::Relaxed) - before;
        // A window shows each frame, which frees what its effects took.
        picture(&mut player)?;
    }
    allocations /= DRAWS;
    times.sort_by(f64::total_cmp);
    // The clock above is not the real one, by which unused textures are released. Waiting
    // slows the processor down, so this comes after the timing.
    std::thread::sleep(Duration::from_millis(2100));
    let graphics = beui_enhance::graphics_memory().unwrap_or(0) as f64 / 1e6;
    drop(player);
    let mut player = Player::new(story, &scenario, &scenario.themes[0], false)?;
    player.costs = Some(Vec::new());
    player.steps(&scenario, |_, _| Ok(()))?;
    let costs = player.costs.take().unwrap_or_default();
    let (mut played, mut shown): (Vec<_>, Vec<_>) = costs.into_iter().unzip();
    let share = |costs: &mut Vec<f64>, share: f64| {
        costs.sort_by(f64::total_cmp);
        let last = costs.len().saturating_sub(1) as f64;
        costs.get((last * share) as usize).copied().unwrap_or(0.)
    };
    println!(
        "{}\t{idle}\t{wasted}\t{:.0}\t{:.0}\t{allocations}\t{first:.1}\t{:.1}\t{graphics:.1}\t{:.0}\t{:.0}\t{:.0}\t{:.1}\t{:.1}",
        story.key,
        times[DRAWS / 2],
        times[DRAWS * 9 / 10],
        again[2],
        share(&mut played, 0.5),
        share(&mut played, 0.95),
        share(&mut played, 1.),
        share(&mut shown, 0.95),
        share(&mut shown, 1.),
    );
    Ok(())
}

/// What the player plays in: one that takes pictures, or one that a screen reader looks at.
enum Screen {
    Picture(HeadlessAppContext),
    Reader(VisualTestContext),
}

impl Screen {
    fn update_window<R>(
        &mut self,
        window: AnyWindowHandle,
        update: impl FnOnce(&mut Window, &mut App) -> R,
    ) -> Result<R> {
        match self {
            Self::Picture(cx) => cx.update_window(window, |_, window, cx| update(window, cx)),
            Self::Reader(cx) => Ok(cx.update(update)),
        }
    }

    fn advance_clock(&mut self, by: Duration) {
        match self {
            Self::Picture(cx) => cx.advance_clock(by),
            Self::Reader(cx) => cx.background_executor.advance_clock(by),
        }
    }

    fn finish_tasks(&self) {
        let executor = match self {
            Self::Picture(cx) => cx.background_executor(),
            Self::Reader(cx) => &cx.background_executor,
        };
        while executor.tick() {}
    }
}

struct Player {
    cx: Screen,
    window: AnyWindowHandle,
    pointer: Point<Pixels>,
    pressed: Option<MouseButton>,
    /// The last press, for counting double clicks as a browser does.
    last_press: Option<(Duration, Point<Pixels>, usize)>,
    clock: Duration,
    /// While they are counted: what each frame took, with the input before it, in microseconds, and
    /// its picture in milliseconds.
    costs: Option<Vec<(f64, f64)>>,
}

impl Player {
    fn new(story: &'static Story, scenario: &Scenario, theme: &str, read: bool) -> Result<Self> {
        let set_up = |cx: &mut App| {
            cx.set_http_client(Arc::new(crate::photos::Photos));
            beui::init(cx);
            beui::env::pin(1, scenario.time.to_zoned(jiff::tz::TimeZone::UTC), cx);
            beui::field::set_caret_visible(false);
            let sound = beui::sound::SoundSettings {
                enabled: false,
                volume: 1.,
            };
            sound.set(cx);
            let theme = if theme == "dark" {
                Theme::dark()
            } else {
                Theme::light()
            };
            theme.set(cx);
            cx.set_reduce_motion(scenario.reduced_motion);
        };
        let [width, height] = scenario.size;
        let size = size(px(width), px(height));
        let (mut cx, window) = if read {
            let text = beui_enhance::headless_text();
            let mut cx = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, text);
            cx.update(set_up);
            let window: AnyWindowHandle = cx.open_window(size, |_, _| Stage(story)).into();
            let mut cx = VisualTestContext::from_window(window, &cx);
            cx.simulate_scale_factor_change(2.);
            cx.simulate_accessibility_activation();
            (Screen::Reader(cx), window)
        } else {
            let mut cx = beui_enhance::headless_app(Arc::new(()));
            cx.update(set_up);
            let window: AnyWindowHandle = cx
                .open_window(size, |_, cx| cx.new(|_| Stage(story)))?
                .into();
            cx.simulate_window_scale_factor_change(window, 2.);
            (Screen::Picture(cx), window)
        };
        cx.update_window(window, |window, _| window.activate_window())?;
        let mut player = Self {
            cx,
            window,
            pointer: point(px(0.), px(0.)),
            pressed: None,
            last_press: None,
            clock: Duration::ZERO,
            costs: None,
        };
        player.settle()?;
        Ok(player)
    }

    fn run(mut self, story: &Story, scenario: &Scenario, theme: &str) -> Result<()> {
        let out = parity().join("out").join(story.key).join(theme);
        self.steps(scenario, |player, name| {
            if let Screen::Picture(cx) = &mut player.cx {
                fs::create_dir_all(&out)?;
                let image = cx.capture_screenshot(player.window)?;
                image.save(out.join(format!("{name}.gpui.png")))?;
            }
            Ok(())
        })?;
        self.wait(4000)?;
        let mut asked = 0;
        for _ in 0..30 {
            asked += u32::from(self.settle()? > 0);
            self.cx.advance_clock(Duration::from_millis(STEP));
        }
        if asked == 30 && theme == scenario.themes[0] {
            println!("{}: never comes to rest", story.key);
        }
        Ok(())
    }

    /// Plays the scenario, and hands over to `shot` where it takes a picture.
    fn steps(
        &mut self,
        scenario: &Scenario,
        mut shot: impl FnMut(&mut Self, &str) -> Result<()>,
    ) -> Result<()> {
        for step in &scenario.steps {
            match step {
                Step::Wait(ms) => self.wait(*ms)?,
                Step::Shot(name) => {
                    // Fresh layout state can take a second frame, as in the browser.
                    self.settle()?;
                    shot(self, name)?;
                }
                Step::Move(to) => self.move_to(*to)?,
                Step::Down(button) => self.press(button.button())?,
                Step::Up(button) => self.release(button.button())?,
                Step::Click(at) => {
                    self.move_to(*at)?;
                    self.press(MouseButton::Left)?;
                    self.release(MouseButton::Left)?;
                }
                Step::Drag { to, ms } => {
                    let from = self.pointer;
                    let count = ms.div_ceil(STEP);
                    for i in 1..=count {
                        let t = i as f32 / count as f32;
                        self.move_to([
                            f32::from(from.x) + (to[0] - f32::from(from.x)) * t,
                            f32::from(from.y) + (to[1] - f32::from(from.y)) * t,
                        ])?;
                        self.wait(STEP)?;
                    }
                }
                Step::Scroll([x, y]) => {
                    self.send(PlatformInput::Scroll(ScrollEvent {
                        position: self.pointer,
                        delta: ScrollDelta::Pixels(point(px(-x), px(-y))),
                        ..Default::default()
                    }))?;
                }
                Step::Key(key) => self.key(key)?,
                Step::Type(text) => {
                    for character in text.chars() {
                        self.key(&character.to_string())?;
                    }
                }
            }
        }
        Ok(())
    }

    fn wait(&mut self, ms: u64) -> Result<()> {
        // Whole frames, as Chrome's fake animation frames only come every 16ms.
        for _ in 0..ms.div_ceil(STEP) {
            self.cx.advance_clock(Duration::from_millis(STEP));
            self.clock += Duration::from_millis(STEP);
            self.settle()?;
        }
        Ok(())
    }

    /// Runs due timers and one animation frame. In tests GPUI draws a window as soon as something
    /// has marked it as changed, and only then, so a component that forgets to ask for its next
    /// frame stands still here as it would in an app. Returns how many callbacks waited for the frame.
    fn settle(&mut self) -> Result<usize> {
        self.settle_since(std::time::Instant::now())
    }

    /// The same for a frame whose work, such as handling input, began at `start`.
    fn settle_since(&mut self, start: std::time::Instant) -> Result<usize> {
        self.cx.finish_tasks();
        let callbacks = self
            .cx
            .update_window(self.window, |window, cx| window.simulate_next_frame(cx))?;
        self.cx.finish_tasks();
        let frame = start.elapsed().as_secs_f64() * 1e6;
        if let (Some(costs), Screen::Picture(cx)) = (&mut self.costs, &mut self.cx) {
            let start = std::time::Instant::now();
            cx.capture_screenshot(self.window)?;
            costs.push((frame, start.elapsed().as_secs_f64() * 1e3));
        }
        if let Screen::Reader(cx) = &mut self.cx {
            LAST_TREE.set(
                cx.update(|window, _| window.debug_a11y_tree_json())
                    .unwrap_or_default(),
            );
        }
        Ok(callbacks)
    }

    fn send(&mut self, event: PlatformInput) -> Result<()> {
        let start = std::time::Instant::now();
        self.cx.update_window(self.window, |window, cx| {
            window.dispatch_event(event, cx);
        })?;
        self.settle_since(start).map(drop)
    }

    fn move_to(&mut self, [x, y]: [f32; 2]) -> Result<()> {
        self.pointer = point(px(x), px(y));
        self.send(PlatformInput::MouseMove(MouseMoveEvent {
            position: self.pointer,
            pressed_button: self.pressed,
            modifiers: Modifiers::default(),
        }))
    }

    fn press(&mut self, button: MouseButton) -> Result<()> {
        let repeat = self.last_press.filter(|(at, position, _)| {
            self.clock - *at < Duration::from_millis(500) && *position == self.pointer
        });
        let click_count = repeat.map_or(1, |(_, _, count)| count + 1);
        self.last_press = Some((self.clock, self.pointer, click_count));
        self.pressed = Some(button);
        self.send(PlatformInput::MouseDown(MouseDownEvent {
            button,
            position: self.pointer,
            modifiers: Modifiers::default(),
            click_count,
            first_mouse: false,
        }))
    }

    fn release(&mut self, button: MouseButton) -> Result<()> {
        self.pressed = None;
        let click_count = self.last_press.map_or(1, |(_, _, count)| count);
        self.send(PlatformInput::MouseUp(MouseUpEvent {
            button,
            position: self.pointer,
            modifiers: Modifiers::default(),
            click_count,
        }))
    }

    /// A key by its name in the DOM, as Playwright takes it: `ArrowDown`, `Shift+Tab`, `a`.
    fn key(&mut self, name: &str) -> Result<()> {
        let mut parts: Vec<&str> = match name {
            "+" => vec!["+"],
            _ => name.split('+').collect(),
        };
        let key = parts.pop().unwrap_or_default();
        let key = match key {
            "ArrowDown" => "down",
            "ArrowUp" => "up",
            "ArrowLeft" => "left",
            "ArrowRight" => "right",
            " " | "Space" => "space",
            other => other,
        };
        let mut modifiers = Modifiers::default();
        for part in parts {
            match part {
                "Shift" => modifiers.shift = true,
                "Control" => modifiers.control = true,
                "Alt" => modifiers.alt = true,
                "Meta" => modifiers.platform = true,
                other => anyhow::bail!("unknown modifier {other} in key {name}"),
            }
        }
        let character = (key.chars().count() == 1).then(|| key.to_string());
        modifiers.shift |= key.chars().all(char::is_uppercase) && character.is_some();
        let types = modifiers.is_subset_of(&Modifiers::shift());
        let keystroke = Keystroke {
            modifiers,
            key: key.to_lowercase(),
            key_char: character
                .or_else(|| (key == "space").then(|| " ".into()))
                .filter(|_| types),
        };
        self.cx.update_window(self.window, |window, cx| {
            window.dispatch_keystroke(keystroke.clone(), cx);
        })?;
        // Enter and Space click a focused element when they come up.
        self.send(PlatformInput::KeyUp(KeyUpEvent { keystroke }))
    }
}
