# Porting a beUI component

The goal is a Rust component library for GPUI whose components look, move and behave exactly like beUI's (https://beui.dev). beUI's own source, pinned in `parity/upstream`, is the specification. Chrome's rendering of it is the baseline. You port one or more units from `docs/catalog.json`.

## What you own

For each unit `<slug>` (module name is the slug with underscores):

- `crates/beui/src/components/<module>.rs`. Turn it into `<module>.rs` plus a `<module>/` folder of submodules if it passes about 800 lines. A large beUI component with variants (`examples` in the catalog) keeps one module with one type per variant.
- `crates/gallery/src/stories/<story>.rs` for each of its stories: the same content as beUI's preview file.
- `parity/scenarios/<category>/<story>.json`, and `parity/stories/<category>/<story>.tsx` only when the preview can't reach a state worth checking (style it with classes beUI already uses, or inline).

Do not edit anything else. Not the core modules in `crates/beui/src/*.rs`, not `crates/enhance`, not the generated files (`components.rs`, `stories.rs`, Cargo features), not `parity/*.mjs|sh|py`, not another unit. Other agents work in this same tree at the same time. If the core lacks something or has a bug, write the smallest workaround inside your own module, and report the gap with evidence. Do not run git commands that change anything (no add, commit, stash, checkout, restore). Do not start `cargo` without your lane.

## Your lane

Your brief gives you a lane number. Use it for every cargo command, or you will block others and overwrite their binary:

```sh
export CARGO_TARGET_DIR=$PWD/target/lanes/<n>
parity/check.sh <slug> <category>/<story>     # build, play in Chrome and GPUI, compare
```

The scratchpad is shared by all agents too. Keep your helper files in a folder of your own there, `lane<n>`, and delete nothing outside it.

The build turns on only your unit's feature and what it depends on, so another unit's broken file can't break you.

## Read first

1. `crates/beui/src/components/button.rs` and `input.rs` with their stories and scenarios: the model to follow.
2. The doc comments of the core modules you need:
   - `motion.rs`: `animated`, `animated_from`, `presence`, `presence_list`, `keyframes`, `elapsed`, `follow` (`useSpring` on something the user moves), `follow_moving` (`useSpring` on another moving value), `Transition`, `Ease`, beUI's springs.
   - `text.rs`: `text(..)`, `rich_text`, `.tracking(em)`, `.truncate()`, `.tabular()`. Glyphs the font lacks, such as ⌘ or ✕, and emoji come out as in Chrome, so don't set fonts for them. Every string goes through it. Never pass a bare string as a child. beUI's stylesheet gives every `h1`, `h2`, `h3` and `.font-display` the display font: use `.font_family(font::DISPLAY)` there, and `text(..)` adds the wider spaces that go with it.
   - `style.rs`: `type_sm()` and friends set size and line height as Tailwind does. `medium()`, `semibold()`, `mono()`, `cover()`.
   - `theme.rs`: `cx.theme()`. `palette.rs`: Tailwind's colors. `color.rs`: `alpha(color, 0.6)` is Tailwind's `/60`, `mix`, `oklch`.
   - `shadow.rs`: `box_shadow`, `ring`. `icon.rs`: `lucide::NAME` (Lucide renamed some icons, such as Home to `HOUSE`; `parity/upstream/node_modules/lucide-react/dist/esm/lucide-react.mjs` says which file an old name exports), `Icon::paths` for animating strokes.
   - `vector.rs`: SVG paths, strokes, dashes, `pathLength` (`Stroke::trim`), `drawing`.
   - `interaction.rs`: `pointer` (hover and press), `bounds_tracker`, `draggable`. `overlay.rs`: `overlay`, `place`. `field.rs`: editable text.
   - `sound.rs` and `components/sounds.rs`. `env.rs`: `random` and `now` replace `Math.random()` and `new Date()`.
   - `beui_enhance` (re-exported): `effect(child)` for transform, group opacity, `blur`, `filter`, `backdrop`, `mask`, `clip` (rounded overflow), `blend`; `shader(wgsl)` for anything drawn per pixel, such as radial and conic gradients, noise and WebGL.
3. All of the unit's upstream files, its preview, and any hook or helper it imports from `lib/`.

## API rules

- `#[derive(IntoElement)] pub struct Name` with `Name::new(id)` and builder methods. Prop names become snake_case methods, booleans default to off. Take `impl Into<SharedString>` and `impl IntoElement`. Implement `ParentElement` for children and `Styled` where beUI takes `className`, applied to the same element.
- Port every prop that means something here. Skip `className` maps, refs, `asChild` and SSR props.
- State lives in element state (`window.use_keyed_state` inside `window.with_id(id, ..)`), so a component works without the caller keeping anything. Where beUI is controllable, `.value(v)` makes it controlled, `.default_value(v)` seeds it, and `.on_change(|value, window, cx| ..)` reports in both cases.
- Copy beUI's exact numbers for sizes, colors, durations, springs and delays, and its sound choices (`.sound(true)` turns them on).
- Accessibility is part of the component: `role`, `aria_*`, keyboard operation, `focusable`, focus rings where beUI has them. With `motion::reduced_motion(cx)` do what beUI does there. `.aria_disabled(bool)` says that something can't be used. What else GPUI has no `aria_*` method for goes through `.aria(|node| node.set_busy())` (also `set_invalid`, `set_required`, `set_aria_current`, `set_has_popup`); only the last of these calls counts, `aria_disabled` included. Text that stands on its own needs an id to be read at all: `text("..").id("description")`, and `.live()` has it announced when it changes. An element that is one message takes `.announce(words, Live::Polite)`, and words that nobody sees are `aria::announcement(id, words)`. The roles `Status` and `Alert` alone announce nothing on macOS, nor does an `aria_label`. A text field that drives a list is `field(..).combobox(open)`, and the list says which row is active with an `announcement`. An element with `Role::Label` has its words in `aria_value`. A button isn't named by the text in it: give it an `aria_label`. Labels inside a button, tab or row that has its own name need none.
- `///` docs on every public item, short, about behaviour. One runnable example on the main type. No comments that narrate the code; only a why the code can't show.
- No `unsafe`, no new dependencies, no `unwrap` on anything input can reach, no `todo!`, no silent omissions. Something you can't match is reported, not hidden.
- Reuse other beUI components through `crate::<module>` where beUI does.

One thing has one name and one kind of argument in the whole library. These rules win over beUI's prop names:

- The main value is `.value`, `.default_value`, `.on_change`. A box that is on or off has `.checked` and `.default_checked` with `.on_change`. Any other state has three names of its own that go together: `.open`, `.default_open`, `.on_open_change`. The marked item is `.active`, `.default_active`, `.on_active_change`.
- Handlers get `bool`, numbers and small `Copy` types as they are, the rest by reference, and "maybe nothing" as `Option<&T>`. A controlled id that can be missing is `Option<impl Into<SharedString>>`.
- What turns something on takes a `bool`: `.sound(true)`. Only the words for text take nothing, as in GPUI: `.tabular()`, `.nowrap()`. It is `.disabled`, never `.enabled`. Times are a `Duration`, lengths in pixels `impl Into<Pixels>`, and `.<part>_style(|part| ..)` styles a part.
- `.label` is text that is shown. `.aria_label` is a name that nobody sees. Words for translation are a `<Name>Labels` struct with a `Default`.
- A builder that adds one thing has a plural that adds many, and the other way round: `.item(..)`, `.items([..])`. If there are default ones, the first call replaces them. Lists are `impl IntoIterator`, or `impl Into<Rc<[T]>>` if they are kept as they are.
- A handler that takes time returns `Task<Result<(), E>>` with `E: Debug + 'static`, and goes through `crate::work`. If the component doesn't show that it failed, log the error. One that is asked for a value, such as `get_result`, returns `Task<gpui::Result<T>>`.
- What opens over the page has `.trigger(..)`, `.content(..)` and `.default_open(..)` with a handle, so that the app needs no state for it.
- What stands alone takes its id first. Data that an app builds has `new` with what it can't do without, and builders for the rest.
- Never make an element's id from words alone, or two with the same words share it. Use a fixed id, a number, or `scope::Names`.

Previews with `useAutoplay` use `crate::autoplay::autoplay` of the gallery.

## Things that differ between Chrome and GPUI

- `motion` defaults: with `transition={{ duration }}` and no `ease` it is `Ease::CSS_OUT`. With no transition at all it is `spring(500, 25, 1)` for x/y/rotate, `spring(550, 30, 1)` for scale, `tween(0.3, Ease(0.25, 0.1, 0.35, 1.))` for opacity and colors, and 0.8s keyframes for more than two values. `{ type: "spring", duration, bounce }` is `Transition::spring_for`; `visualDuration` is `spring_visual`.
- Keyframes of three or more values: `motion` gives `opacity`, `filter`, `clipPath`, `backgroundColor` and a whole `transform` to the browser, which applies the ease once to the whole timeline: `keyframes(frames, times, Ease::LINEAR, ease.at(t))`. Everything else (`x`, `y`, `scale`, `rotate`, SVG attributes) is eased from step to step: `keyframes(frames, times, ease, t)`.
- Tailwind `transition-*` is `Transition::CSS` (150ms). `transition-* duration-200` is `Transition::css(0.2, Ease::TAILWIND)`. Use `css` for everything CSS moves and `tween` for what `motion` moves: only CSS shortens a transition that is reversed halfway. `ease-out` in Tailwind here is `Ease::OUT` only if `globals.css` redefines it; look it up.
- GPUI flex children shrink like CSS ones. Text in a row usually needs `.flex_none()` or `.nowrap()`.
- `border` in CSS with `box-sizing: border-box` is what GPUI does too. Absolute children are placed inside the border.
- GPUI's `overflow_hidden` is a square clip. For rounded overflow use `effect(..).rounded(r).clip()`.
- Each `effect` and `shader` costs a render pass. One around a whole list beats one per item. An effect with nothing to do costs nothing.
- `transform` is visual only, also for hit testing. Move things that take clicks far away with `left`/`top` instead.
- GPUI paints in tree order, so `z-index` means changing the order, or `gpui::deferred`.
- Layout animations (`layout`, `layoutId`): measure with `bounds_tracker` and animate position and size with `animated` over `[f32; 4]`.
- `cx.notify()` inside a focus or blur listener is lost, because GPUI is drawing then. Wrap the body in `cx.defer_in(window, ..)`.
- `.tab_index(0)` does nothing together with `.track_focus(&handle)`. Pass `&handle.tab_stop(true)`.
- Focus rings that are `focus-visible` in CSS use `interaction::focus_visible`.
- Popups that beUI places with Floating UI use `overlay::place`.
- `BoundsTracker::probe` covers the padding box. In an element with a border, wrap it in `div().absolute().inset(px(-1.))` to get the border box.
- `beui_enhance::glyph_mask` gives a glyph's coverage as numbers, for effects that sample text.
- `motion::follow` is `useSpring`: use it for springs that chase the pointer or another moving target. `animated` is `animate`.
- `crate::glide::glide` is a `layoutId` pill that moves between items. `crate::modal` has `trap_focus`, `cycle_focus` and `inert` for dialogs and for panels on their way out. `interaction::in_view` is `useInView`.
- `pointer(..).pressed` also covers a held Enter key, as `whileTap` does. Draw `shadow::browser_ring` where beUI leaves the focus ring to the browser.
- `effect(..).shader(..)` runs a shader over its child, and `beui_enhance::snapshot` keeps a picture of the window. An ancestor's `overflow_hidden` cuts content before a blur inside it; use `effect(ancestor).clip()` there.
- GPUI paints an element's border over its children. If a child has to cover it, draw the border as a first child.
- `.on_hover` reports the end of a hover on any key press unless `.hover_listener_mode(HoverListenerMode::InputModalityIndependent)` is set. `pointer` does that.
- `field(..)` takes `.tracking(em)`. Add `.snug()` when beUI's `<input>` is as high as its line, not counting padding (`py-*` rather than `h-*`): Chromium puts the text half a pixel higher there.
- `height: "auto"` animations use `crate::reveal::reveal`, which opens a box to the measured height of its content without a first-frame jump.
- `layout` and `layoutId` animations with `SPRING_LAYOUT` use `motion::SPRING_LAYOUT_FROM_REST`, because `motion` drops the velocity there.
- `window.with_id` while rendering keeps keyed state apart, not the ids of elements. Two components side by side whose roots both have `.id("button")` would share clicks and hover, and stop a debug build once a screen reader runs. Build a component's root, and every repeated part, in `crate::scope::scoped(id, window, |window| ..)`. `parity/audit.sh <unit>` finds clashes.
- Ids must be unique among siblings. `animated` only moves when asked again next frame, which it does by itself; the component must call it on every render, also while closed.

## Scenarios

`parity/scenarios/<category>/<story>.json`: `size` in CSS pixels (big enough that nothing touches the edge), `themes` (both by default), `reducedMotion`, `frameLimit` (`true` for view transitions, which hang while Chrome draws as fast as it can), and `steps`: `wait` ms (rounded up to 16ms frames), `shot` name, `move` [x, y], `down` true or "right", `up`, `click` [x, y], `drag` {to, ms} (after `down`), `scroll` [x, y], `key` ("ArrowDown", "Shift+Tab"), `type` text. Cover the resting state, hover, press, every variant the preview can show, each open or selected state, and at least two frames in the middle of every distinct animation. Six to fifteen shots is usual.

Images and diffs land in `parity/out/<category>/<story>/<theme>/`. Look at them with the Read tool; numbers alone hide things. `parity/zoom.py <path without .chrome.png> x y w h` enlarges a region, `parity/edges.py <path> row|col <position>` prints where edges are.

Both players start at the same clock time with the same random seed, and step 16ms frames, so any frame may be compared. The first render of a story is at time zero.

A page's smooth scrolls (`scrollTo` and the like) run on Chrome's own clock, so `parity/chrome.mjs` steps them itself along the curve it measured in Chrome. Scrolls by key and wheel are still Chrome's, at least as far along as the clock says. One difference is left: a key pressed in the middle of a smooth scroll goes on from where that is, in Chrome from where it was heading.

Previews that load pictures from the web work in both players: `gpui::img("https://..")` with the URL beUI uses gives the same file Chrome gets, from `parity/photos` (filled on first use, not committed), and it is there in the first frame. Photos measure a `mean` around 1 where they are scaled or centred, because the two resample differently. Look at the image instead of the number there.

If beUI itself has a bug, meaning it does something its own code or comments say it shouldn't, port what was meant and report the difference with the shots it affects. Confirm it in plain Chrome with a real clock first, because it may come from our player. Anything that only looks odd is part of the design: copy it.

`parity/all.sh <features>` checks every story of the named components and prints the worst image of each.

## Done means

- Every shot matches when you look at it: same elements, same place to within half a pixel, same colors, same moment of the animation. As a guide, `over 64` stays under about 8 where there is only text and small shapes, and under 30 on dense scenes. Input averages 0.02 and Tooltip 0.08, so a much higher `mean` means something is off by half a pixel or a frame. A `box` that covers something other than text and curve edges is a mismatch to fix. If a number stays high for a reason you can prove, report the reason.
- `cargo clippy -p beui --no-default-features --features <slug> -- -D warnings` and the same for `-p beui-gallery` are clean, and `rustfmt --edition 2024 <your files>` has run.
- Logic that isn't drawing (parsing, layout maths, state machines, formatting) has a small unit test. What a screen reader gets is one line: `aria::testing::read(cx, || Checkbox::new("a").label("A"))` gives `CheckBox "A" off`. `cargo test -p beui --no-default-features --features <slug>` passes, including the doc example.
- You have tried to break it: empty and long content, rapid clicks, reversing an animation halfway, keyboard only.

Never change a scenario, threshold or story to make a mismatch disappear. A state you removed because it didn't match is a failure to report.

## Report

Reply in this shape, and nothing else:

    <slug>: PASS | ISSUES | BLOCKED
    worst shot: <name> mean / over 24 / over 64, and why
    not matched or not ported: ...
    core gaps: <file, what is missing or wrong, evidence> ...
