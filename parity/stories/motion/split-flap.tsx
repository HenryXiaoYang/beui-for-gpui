// The preview, unchanged, with two things browsers do and the player's page doesn't.
import { SplitFlapPreview } from "@/components/previews/motion/split-flap.preview";

// An animation stands at its start in the first frame that shows it. The player times it from the
// call. `motion` sets the start itself, but the flaps leave it to the browser.
const animate = Element.prototype.animate;
Element.prototype.animate = function (...options) {
  const animation = animate.apply(this, options);
  animation.startTime = Math.ceil(performance.now() / 16) * 16;
  return animation;
};

// Timers drop fractions of a millisecond. The player's clock keeps them, and as each flap waits for
// the one before, tiles would end up a frame late.
const timeout = window.setTimeout;
window.setTimeout = ((run: () => void, ms = 0, ...rest: unknown[]) =>
  timeout(run, Math.trunc(ms), ...rest)) as typeof setTimeout;

export default SplitFlapPreview;
