# beUI for GPUI: handoff

Goal: port the beUI web library (github.com/starc007/ui-components, pinned at `0820a358`, MIT) to a
production-ready GPUI library that looks, moves and behaves the same as Chromium's render of that commit.
Nothing of the library is built yet. `spike/` is a throwaway experiment, not library code.

## Proposed, waiting for the owner's OK

- GPUI 0.3.0 through gpui-kit 1.1.0, with GPUI patched through `[patch.crates-io]`. **The patch itself is not approved yet.**
- All 247 open-source items. Not beUI Pro or React Native.
- macOS first, then Linux, then Windows (GPUI has no headless screenshots there).
- Distributed as a Git dependency, because a crates.io package cannot carry the GPUI patch.
- Behaviour (focus, menus, inputs, dialogs) built on `gpui-base`.

## Tested on Linux with a software GPU

- One primitive, a nested scene drawn to a texture and composited, covers transform, 3D, blur, backdrop
  blur, mask and group opacity. Numbers: run `spike/run.sh`, or see `spike/result.png`
  (Chromium on top, GPUI in the middle, difference below).
- Text: line widths equal Chromium's. Placement needs rounded ascent and descent, floored half-leading
  and unsnapped x origins. Letter-spacing works through `Window::paint_glyph`.
- GPUI shadows take sigma, so a CSS blur of 12px is `blur_radius(px(6.))`.
- GPUI's spring formula equals `motion`'s for stiffness/damping/mass presets. `SPRING_MORPH`
  (duration/bounce) needs `motion`'s own solver ported.
- gpui-kit 1.1.0 type-checks against the layer patch (checked before the text rounding tweak was added).

## Not done or not tested

- The layer primitive exists only in the wgpu renderer. macOS (Metal) and Windows (D3D11) need their own.
- Real GPU speed, click areas on transformed elements, cached views and deferred draws inside a layer.
- Radial, conic and multi-stop gradients; shader backgrounds; voice orb; sounds (`web-audio-api` crate).
- Moving realtime-tex-desktop from gpui-kit 0.9.0 to 1.1.0.
- Take backdrop blur references from Chrome on a real GPU: headless Chromium's software renderer blurs
  unevenly near the bottom and right edges.

## Next step on the Mac

1. Get the owner's answer on the GPUI patch.
2. Run `spike/run.sh`. It has only been run on Linux.
3. Write the layer primitive for Metal, then compare it with Chrome on the same Mac.
