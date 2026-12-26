//! Plays a scenario against a story without a window. parity/chrome.mjs plays the same file
//! against beUI, step for step.

use crate::{Story, parity};
use anyhow::{Context as _, Result};
use beui::{ActiveTheme as _, TailwindExt as _, Theme};
use gpui::{
    AnyWindowHandle, Context, HeadlessAppContext, IntoElement, KeyUpEvent, Keystroke, Modifiers,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels,
    PlatformInput, Point, Render, ScrollDelta, ScrollEvent, Styled as _, Window, div, point,
    prelude::*, px, size,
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

pub fn play(story: &'static Story) -> Result<()> {
    let file = parity().join(format!("scenarios/{}.json", story.key));
    let text = fs::read_to_string(&file).with_context(|| format!("reading {}", file.display()))?;
    let scenario: Scenario =
        serde_json::from_str(&text).with_context(|| format!("parsing {}", file.display()))?;
    for theme in &scenario.themes {
        Player::new(story, &scenario, theme)?.run(story, &scenario, theme)?;
    }
    Ok(())
}

struct Player {
    cx: HeadlessAppContext,
    window: AnyWindowHandle,
    pointer: Point<Pixels>,
    pressed: Option<MouseButton>,
    /// The last press, for counting double clicks as a browser does.
    last_press: Option<(Duration, Point<Pixels>, usize)>,
    clock: Duration,
}

impl Player {
    fn new(story: &'static Story, scenario: &Scenario, theme: &str) -> Result<Self> {
        let mut cx = beui_enhance::headless_app(Arc::new(()));
        cx.update(|cx| {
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
        });
        let [width, height] = scenario.size;
        let window: AnyWindowHandle = cx
            .open_window(size(px(width), px(height)), |_, cx| {
                cx.new(|_| Stage(story))
            })?
            .into();
        cx.simulate_window_scale_factor_change(window, 2.);
        cx.update_window(window, |_, window, _| window.activate_window())?;
        let mut player = Self {
            cx,
            window,
            pointer: point(px(0.), px(0.)),
            pressed: None,
            last_press: None,
            clock: Duration::ZERO,
        };
        player.settle()?;
        Ok(player)
    }

    fn run(mut self, story: &Story, scenario: &Scenario, theme: &str) -> Result<()> {
        let out = parity().join("out").join(story.key).join(theme);
        fs::create_dir_all(&out)?;
        for step in &scenario.steps {
            match step {
                Step::Wait(ms) => self.wait(*ms)?,
                Step::Shot(name) => {
                    // Fresh layout state can take a second frame, as in the browser.
                    self.settle()?;
                    let image = self.cx.capture_screenshot(self.window)?;
                    image.save(out.join(format!("{name}.gpui.png")))?;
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
        while self.cx.background_executor().tick() {}
        let callbacks = self
            .cx
            .update_window(self.window, |_, window, cx| window.simulate_next_frame(cx))?;
        while self.cx.background_executor().tick() {}
        Ok(callbacks)
    }

    fn send(&mut self, event: PlatformInput) -> Result<()> {
        self.cx.update_window(self.window, |_, window, cx| {
            window.dispatch_event(event, cx);
        })?;
        self.settle().map(drop)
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
        let keystroke = Keystroke {
            modifiers,
            key: key.to_lowercase(),
            key_char: character.or_else(|| (key == "space").then(|| " ".into())),
        };
        self.cx.update_window(self.window, |_, window, cx| {
            window.dispatch_keystroke(keystroke.clone(), cx);
        })?;
        // Enter and Space click a focused element when they come up.
        self.send(PlatformInput::KeyUp(KeyUpEvent { keystroke }))
    }
}
