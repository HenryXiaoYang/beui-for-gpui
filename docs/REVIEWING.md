# Reviewing a ported component

You look at a component someone else ported, with fresh eyes, and leave it finished. The goal is a library whose components look, move and behave exactly like beUI's and that is ready for production in its owner's apps.

Read [PORTING.md](PORTING.md) first: its rules on ownership, building, comparing with Chrome and API shape hold here too. `docs/decisions.tsv` says what was decided and why; rows marked `difference` are bugs of beUI that were left out on purpose. You own the files of your units and may change anything in them, public API included, as long as you update their users.

Don't trust the port, its comments or its report. Work from beUI's source and from what you can measure.

## What to check, in this order

1. **Completeness.** List every prop, variant, callback, keyboard step and state in beUI's source for the unit. Each is in the port, or its type's documentation says why not. Things the web needs and an app doesn't (class names, `href`, form fields) may be missing.
2. **Looks.** Run `parity/all.sh <unit>` and enlarge the worst three shots of each story with `parity/zoom.py`. The guide values are in PORTING.md. Text or a curve half a device pixel off is fine when GPUI's rounding causes it. A wrong color, size, weight, or a frame that is early or late is not.
3. **Coverage.** The scenario must reach every state a user can: rest, hover, press, focus by keyboard, open, middle of the way in and out, interrupted halfway, disabled, both themes. Add what is missing. Play it once with `"reducedMotion": true` too, compare, and restore the file.
4. **Behaviour that images don't show.** Write tests for what could break: empty and very long content, one item and thousands, controlled and uncontrolled use, a value changed by the app in the middle of an animation or drag, the element removed while something runs, rapid repeated input, the pointer leaving the window.
5. **Accessibility.** Role, name, state and keyboard as in beUI. `parity/audit.sh <unit>` plays the stories with a screen reader connected and must print nothing. Disabled, busy, invalid and required are set with `.aria(..)`, text that stands on its own has an id, and what beUI announces with `aria-live` is `.live()` (see PORTING.md; notes that GPUI can't do these are out of date). Focus is never lost: it returns to where it came from when something closes.
6. **Cost.** The player prints `never comes to rest` when a story keeps drawing after everything has settled. Only endless animations may. Look for work done in every frame that could be done on change, for lists that build every row, and for state that grows without end.
7. **Use.** Write the shortest code an app would need for the most common case. If it takes more than one expression, needs types a reader can't guess, or can be called in a way that does nothing, improve the API. The type's example shows that code and compiles.
8. **Code.** Replace private copies of what the core now has (`motion::follow`, `glide`, `modal`, `reveal`, `interaction::in_view`, `focus_visible`, `shadow::browser_ring`). Delete workarounds for problems that no longer exist: remove them, compare, and keep the removal if nothing gets worse. Delete unused code and comments that only retell it.

Fix what you find. If the cause is in the core, prove it and report it instead of working around it.

## Report

Under 60 lines, for each unit:

    <slug>: PASS | ISSUES | BLOCKED
    fixed: <what was wrong, one line each>
    worst shot: <image> <mean> / <over 24> / <over 64>, <why>
    left: <what still differs from beUI, or can't be checked, and why>
    core: <gaps in shared modules, with evidence>
