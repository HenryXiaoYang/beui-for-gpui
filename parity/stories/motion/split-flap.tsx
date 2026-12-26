// The preview, unchanged, with two things the player's page lacks and every browser has.
import { SplitFlapPreview } from "@/components/previews/motion/split-flap.preview";

// The player takes this away to keep `motion` off the browser's timeline, but the flaps move with
// nothing else: without it they would only swap letters.
Element.prototype.animate = function (keyframes, options) {
  const animation = new Animation(new KeyframeEffect(this, keyframes, options), document.timeline);
  animation.play();
  return animation;
};

// Browsers drop fractions of a millisecond. The fake clock keeps them, and each flap adds its own.
const timeout = window.setTimeout;
window.setTimeout = ((run: () => void, ms = 0, ...rest: unknown[]) =>
  timeout(run, Math.trunc(ms), ...rest)) as typeof setTimeout;

export default SplitFlapPreview;
