# Working on a component

The components look, move and behave exactly like [beUI](https://beui.dev)'s. beUI's own source, at the
commit that `parity/setup.sh` fetches into `parity/upstream`, is the specification, and Chrome's rendering
of it is the baseline. [AGENTS.md](../AGENTS.md) has the layout of the repository and the commands.

- [Where things are](#where-things-are)
- [Build and compare](#build-and-compare)
- [The core](#the-core)
- [API rules](#api-rules)
- [Documentation](#documentation)
- [Differences between Chrome and GPUI](#differences-between-chrome-and-gpui)
- [Scenarios](#scenarios)
- [Before you are done](#before-you-are-done)
- [Reviewing](#reviewing)
- [A new version of beUI](#a-new-version-of-beui)

## Where things are

A component `<slug>` of `docs/catalog.json`, whose module is the slug with underscores, consists of:

- `crates/beui/src/components/<module>.rs`, with a folder `<module>/` of submodules once it passes about
  800 lines. A component with variants keeps one module with a type for each.
- `crates/gallery/src/stories/<story>.rs`, for each story: the same content as beUI's preview.
- `parity/scenarios/<category>/<story>.json`, what the comparison does with the story.
  `parity/stories/<category>/<story>.tsx` is a preview of our own where beUI's can't reach a state worth
  checking. It uses only classes that beUI uses, or inline styles.
- `parity/clips/<slug>.json`, the clip for the component's page. `differences` in it lists what differs
  from beUI on purpose, and appears on the page.
- A line in `docs/purposes.json`: what the component is for, in the index.

Look at `button.rs` and `input.rs`, with their stories and scenarios, for the way things are done.

## Build and compare

```sh
parity/setup.sh                               # once: fetches beUI and Playwright
parity/check.sh <slug> <category>/<story>     # builds, plays in Chrome and GPUI, compares
parity/all.sh <slug,slug>                     # every story of these, and the worst picture of each
parity/zoom.py <path without .chrome.png> x y w h
```

The build turns on only that component's feature and what it depends on. Give each terminal or agent that
builds at the same time a `CARGO_TARGET_DIR` of its own. The players open no window.

Pictures and differences land in `parity/out/<category>/<story>/<theme>/`. Look at them: numbers alone
hide things. As a guide, `over 64` stays under about 8 where there is only text and small shapes, and
under 30 on dense scenes. Input averages 0.02 and Tooltip 0.08, so a much higher `mean` says that something
is off by half a pixel or a frame. Text or a curve that is half a device pixel off is fine where GPUI's
rounding causes it. A wrong color, size or weight, or a frame that is early or late, is not.

If beUI itself has a bug, meaning it does something that its own code or comments say it shouldn't, do what
was meant and write the difference into `parity/clips/<slug>.json`. Confirm it in plain Chrome with a real
clock first, because it may come from our player. Anything that only looks odd is part of the design: copy
it.

## The core

Read the documentation of the modules you need in `crates/beui/src` first:

- `motion.rs`: `animated`, `animated_from`, `presence`, `presence_list`, `keyframes`, `elapsed`,
  `elapsed_exact` for loops without an end, `follow`,
  `follow_moving`, `Transition`, `Ease`, beUI's springs.
- `text.rs`: every string goes through `text(..)` or `rich_text(..)`. Glyphs that the font lacks, such as ⌘
  or ✕, and emoji come out as in Chrome, so don't set fonts for them. beUI's stylesheet gives every `h1`,
  `h2`, `h3` and `.font-display` the display font: use `.font_family(font::DISPLAY)` there, and `text(..)`
  adds the wider spaces that go with it.
- `style.rs`: Tailwind's text sizes and weights, `cover()`. `theme.rs`, `palette.rs`, `color.rs`:
  `alpha(color, 0.6)` is Tailwind's `/60`. `shadow.rs`: `box_shadow`, `ring`, `browser_ring`.
- `icon.rs`: `lucide::NAME`. `parity/upstream/node_modules/lucide-react/dist/esm/lucide-react.mjs` says which
  icon an old name exports. `vector.rs`: SVG paths, strokes, dashes, `drawing`.
- `interaction.rs`: `pointer`, `bounds_tracker`, `draggable`, `in_view`, `focus_visible`, `Roving`.
  `overlay.rs`: `overlay`, `place`. `field.rs`: editable text.
- `glide.rs`: a `layoutId` pill that moves between items. `movement.rs`: `placed` items that glide as their
  list changes, and `shifted`, which shows anything away from where the layout puts it. `modal.rs`:
  `trap_focus`, `cycle_focus`, `HeldFocus`, `inert`. `reveal.rs`: opens a box to the height of its content.
  `scope.rs`: keeps ids apart. `work.rs`: handlers that take time.
- `ambient.rs`: a React context. `provide` tells it to everything inside a child.
- `sound.rs` and `components/sounds.rs`. `env.rs`: `random` and `now` replace `Math.random()` and
  `new Date()`.
- `beui_enhance`: `effect(child)` for transform, group opacity, `blur`, `filter`, `backdrop`, `mask`, `clip`
  and `blend`; `shader(wgsl)` for anything drawn per pixel.

## API rules

- `#[derive(IntoElement)] pub struct Name` with `Name::new(id)` and builder methods. Prop names become
  snake_case methods, and booleans default to off. Take `impl Into<SharedString>` and `impl IntoElement`.
  Implement `ParentElement` for children, and `Styled` where beUI takes `className`, applied to the same
  element.
- Port every prop that means something here. Leave out class names, refs, `asChild` and what is only for
  server rendering.
- State lives in element state (`window.use_keyed_state` inside `window.with_id(id, ..)`), so that a
  component works without the caller keeping anything. `.value(v)` makes it controlled, `.default_value(v)`
  seeds it, and `.on_change(|value, window, cx| ..)` reports in both cases.
- Copy beUI's exact numbers for sizes, colors, durations, springs and delays, and its choice of sounds,
  which `.sound(true)` turns on.
- No `unsafe`, no new dependencies, no `unwrap` on anything input can reach, no `todo!`. Reuse other
  components through `crate::<module>` where beUI does.

One thing has one name and one kind of argument in the whole library. These rules win over beUI's prop names:

- The main value is `.value`, `.default_value`, `.on_change`. A box that is on or off has `.checked` and
  `.default_checked` with `.on_change`. Any other state has three names of its own that go together:
  `.open`, `.default_open`, `.on_open_change`. The marked item is `.active`, `.default_active`,
  `.on_active_change`.
- Handlers get `bool`, numbers and small `Copy` types as they are, the rest by reference, and "maybe
  nothing" as `Option<&T>`. A controlled id that can be missing is `Option<impl Into<SharedString>>`.
- What turns something on takes a `bool`: `.sound(true)`. Only the words for text take nothing, as in GPUI:
  `.tabular()`, `.nowrap()`. It is `.disabled`, never `.enabled`. Times are a `Duration`, lengths in pixels
  `impl Into<Pixels>`, and `.<part>_style(|part| ..)` styles a part.
- `.label` is text that is shown. `.aria_label` is a name that nobody sees. Words for translation are a
  `<Name>Labels` struct with a `Default`.
- A builder that adds one thing has a plural that adds many, and the other way round: `.item(..)`,
  `.items([..])`. If there are default ones, the first call replaces them. Lists are `impl IntoIterator`, or
  `impl Into<Rc<[T]>>` if they are kept as they are.
- A handler that takes time returns `Task<Result<(), E>>` with `E: Debug + 'static`, and goes through
  `crate::work`. If the component doesn't show that it failed, log the error. One that is asked for a value,
  such as `get_result`, returns `Task<gpui::Result<T>>`.
- What opens over the page has `.trigger(..)`, `.content(..)` and `.default_open(..)` with a handle, so that
  the app needs no state for it.
- What stands alone takes its id first. Data that an app builds has `new` with what it can't do without, and
  builders for the rest.
- Never make an element's id from words alone, or two with the same words share it. Use a fixed id, a
  number, or `scope::Names`.

Accessibility is part of the component: `role`, `aria_*`, keyboard operation, focus rings where beUI has
them, and beUI's behaviour with `motion::reduced_motion(cx)`.

- What GPUI has no `aria_*` method for goes through `.aria(|node| node.set_busy())` (also `set_invalid`,
  `set_required`, `set_aria_current`, `set_has_popup`). Only the last of these calls counts,
  `aria_disabled` included.
- Text that stands on its own needs an id to be read at all, and `.live()` to be announced when it changes.
  An element that is one message takes `.announce(words, Live::Polite)`, and words that nobody sees are
  `aria::announcement(id, words)`. The roles `Status` and `Alert` alone announce nothing on macOS, nor does
  an `aria_label`.
- A text field that drives a list is `field(..).combobox(open)`, and the list says which row is active with
  an `announcement`.
- An element with `Role::Label` has its words in `aria_value`. A button isn't named by the text in it: give
  it an `aria_label`. Labels inside a button, tab or row that has its own name need none.

## Documentation

Every public item has a `///` comment, and the compiler warns without one. The first paragraph is copied into
"All options" on the component's page, so it has to make sense alone. Say what the reader can't guess from the
name: the default, the unit, what `None` does, what the option needs or excludes. The type itself has the
shortest useful example, which `cargo test` compiles, and the page starts with the first example of the
module.

Other comments say only what the code can't.

## Differences between Chrome and GPUI

Motion:

- `motion` with `transition={{ duration }}` and no `ease` is `Ease::CSS_OUT`. With no transition at all it is
  `spring(500, 25, 1)` for x, y and rotate, `spring(550, 30, 1)` for scale,
  `tween(0.3, Ease(0.25, 0.1, 0.35, 1.))` for opacity and colors, and keyframes of 0.8s for more than two
  values. `{ type: "spring", duration, bounce }` is `Transition::spring_for`; `visualDuration` is
  `spring_visual`.
- Keyframes of three or more values: `motion` gives `opacity`, `filter`, `clipPath`, `backgroundColor` and a
  whole `transform` to the browser, which applies the ease once to the whole timeline:
  `keyframes(frames, times, Ease::LINEAR, ease.at(t))`. Everything else (`x`, `y`, `scale`, `rotate`, SVG
  attributes) is eased from step to step: `keyframes(frames, times, ease, t)`.
- Tailwind's `transition-*` is `Transition::CSS` (150ms), and `transition-* duration-200` is
  `Transition::css(0.2, Ease::TAILWIND)`. Use `css` for everything that CSS moves and `tween` for what
  `motion` moves: only CSS shortens a transition that is reversed halfway. `ease-out` in Tailwind is
  `Ease::OUT` only if beUI's `globals.css` redefines it; look it up.
- `motion::follow` is `useSpring`, for springs that chase the pointer or another moving target.
  `follow_moving` is `useSpring` on another moving value. `animated` is `animate`.
- `layout` and `layoutId`: measure with `bounds_tracker` and animate place and size with `animated` over
  `[f32; 4]`. With `SPRING_LAYOUT` use `motion::SPRING_LAYOUT_FROM_REST`, because `motion` drops the speed
  there.
- `height: "auto"` is `reveal::reveal`, which has no jump in the first frame.
- `animated` only moves when it is asked again in the next frame, so call it on every render, also while
  closed.

Layout and painting:

- GPUI's flex children shrink like those in CSS. Text in a row usually needs `.flex_none()` or `.nowrap()`.
- A `border` with `box-sizing: border-box` is what GPUI does too. Absolute children are placed inside the
  border. `BoundsTracker::probe` covers the padding box: in an element with a border, wrap it in
  `div().absolute().inset(px(-1.))` to get the border box.
- GPUI paints an element's border over its children. If a child has to cover it, draw the border as a first
  child.
- GPUI paints in tree order, so `z-index` means changing the order, or `gpui::deferred`.
- `overflow_hidden` is a square clip. For round corners use `effect(..).rounded(r).clip()`. An ancestor's
  `overflow_hidden` also cuts content before a blur inside it; use `effect(ancestor).clip()` there.
- Each `effect` and `shader` costs a render pass. One around a whole list beats one for each item. An effect
  with nothing to do costs nothing.
- `transform` is only visual, and clicks go to the old place. Move what takes clicks with `left` and `top`
  instead if it goes far.
- `field(..)` takes `.tracking(em)`. Add `.snug()` when beUI's `<input>` is as high as its line, not counting
  padding (`py-*` rather than `h-*`): Chromium puts the text half a pixel higher there.
- Popups that beUI places with Floating UI use `overlay::place`.
- `beui_enhance::glyph_mask` gives a glyph's coverage as numbers, for effects that sample text.
  `effect(..).shader(..)` runs a shader over its child, and `beui_enhance::snapshot` keeps a picture of the
  window.

Input and focus:

- `cx.notify()` inside a focus or blur listener is lost, because GPUI is drawing then. Wrap the body in
  `cx.defer_in(window, ..)`.
- `.tab_index(0)` does nothing together with `.track_focus(&handle)`. Pass `&handle.tab_stop(true)`.
- Focus rings that are `focus-visible` in CSS use `interaction::focus_visible`. Draw `shadow::browser_ring`
  where beUI leaves the ring to the browser.
- `pointer(..).pressed` also covers a held Enter key, as `whileTap` does.
- `.on_hover` reports the end of a hover on any key press unless
  `.hover_listener_mode(HoverListenerMode::InputModalityIndependent)` is set. `pointer` does that.
- `window.with_id` while rendering keeps keyed state apart, not the ids of elements. Two components side by
  side whose roots both have `.id("button")` would share clicks and hover, and stop a debug build once a
  screen reader runs. Build a component's root, and every repeated part, in
  `crate::scope::scoped(id, window, |window| ..)`.

## Scenarios

`parity/scenarios/<category>/<story>.json` has the `size` in CSS pixels, big enough that nothing touches the
edge, `themes` (both by default), `reducedMotion`, `frameLimit` (`true` for view transitions, which hang while
Chrome draws as fast as it can), and `steps`:

| Step | Value |
| --- | --- |
| `wait` | Milliseconds, rounded up to frames of 16 |
| `shot` | The name of the picture that is taken |
| `move`, `click` | `[x, y]` |
| `down` | `true`, or `"right"` for the right button |
| `up` | `true` |
| `drag` | `{ "to": [x, y], "ms": 300 }`, after `down` |
| `scroll` | `[x, y]`, how far |
| `key` | `"ArrowDown"`, `"Shift+Tab"` |
| `type` | Text |

Cover rest, hover, press, focus by keyboard, every variant the preview can show, each open or selected state,
and at least two frames in the middle of every distinct animation. Six to fifteen shots is usual. Previews
with `useAutoplay` use the gallery's `crate::autoplay::autoplay`.

- Both players start at the same clock time with the same random seed and step frames of 16 ms, so any frame
  may be compared. The first render of a story is at time zero.
- A page's smooth scrolls (`scrollTo` and the like) run on Chrome's own clock, so `parity/chrome/player.mjs`
  steps them along the curve it measured in Chrome. Scrolls by key and wheel are still Chrome's, at least as
  far along as the clock says. One difference is left: a key pressed in the middle of a smooth scroll goes on
  from where that is, in Chrome from where it was heading.
- Pictures from the web work in both players: `gpui::img("https://..")` with the URL that beUI uses gives the
  file Chrome gets, from `parity/photos` (filled on first use, not committed), and it is there in the first
  frame. Photos measure a `mean` around 1 where they are scaled or centred, because the two resample
  differently. Look at the picture there.

Never change a scenario, a limit or a story to make a mismatch disappear.

## Before you are done

- Every picture matches when you look at it, or the reason why it can't is written down.
- `scripts/check-alone.sh <slug>` lints the component with only its own feature. Do the same for the gallery:
  `cargo clippy -p beui-gallery --no-default-features --features <slug> -- -D warnings`.
- Logic that isn't drawing has a small unit test. `testing.rs` has the window, the frames, the pointer and the
  keys for one that needs them: `stage`, `frames`, `press`, `key`, `log`, `lines`. What a screen reader gets is one line:
  `aria::testing::read(cx, || Checkbox::new("a").label("A"))` gives `CheckBox "A" off`.
  `cargo test -p beui --no-default-features --features <slug>` passes.
- `parity/audit.sh <slug>` prints nothing. It plays the stories with a screen reader connected and finds ids
  that clash.
- You have tried to break it: empty and very long content, one item and thousands, rapid clicks, an animation
  reversed halfway, a value changed by the app in the middle of one, the element removed while something runs,
  only the keyboard.
- `node parity/pages.mjs` has written the pages again, and `node parity/check-docs.mjs` finds nothing.

## Reviewing

Work from beUI's source and from what you can measure, not from the comments in the port. In this order:

1. **Completeness.** Every prop, variant, callback, key and state of beUI's source is in the port, or its
   type's documentation says why not.
2. **Looks.** `parity/all.sh <slug>`, and enlarge the worst three pictures of each story.
3. **Coverage.** The scenario reaches every state a user can. Play it once with `"reducedMotion": true` too,
   and restore the file.
4. **Behaviour that pictures don't show.** Try to break it, as above, controlled and not.
5. **Accessibility.** Role, name, state and keyboard as in beUI. Focus is never lost: it returns to where it
   came from when something closes.
6. **Cost.** The player prints `never comes to rest` when a story keeps drawing after everything has settled.
   Only endless animations may. Look for work in every frame that could be done on change, for lists that build
   every row, and for state that grows without end.
7. **Use.** Write the shortest code an app needs for the most common case. If it takes types a reader can't
   guess, or can be called in a way that does nothing, improve the API or document the trap.
8. **Code.** Private copies of what the core has, workarounds for problems that no longer exist, and comments
   that retell the code: remove them, compare, and keep the removal if nothing gets worse.

## A new version of beUI

Change the commit in `parity/setup.sh`, delete `parity/upstream`, and run the script again. Then run the
[generators](../AGENTS.md#generated-files) that read it. `scripts/gen-catalog.ts` creates a stub for each
component and story that has no file yet, and never touches one that has. Every component comes from beUI's
registry this way: there is no other list to add one to. `parity/all.sh all` shows which ones have changed.
