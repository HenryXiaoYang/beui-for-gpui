// The preview itself, once its font is there. The button measures its label as it mounts, and
// the font's arrival a moment later doesn't make it measure again.
import { ButtonStatefulPreview } from "@/components/previews/motion/button-stateful.preview";

await document.fonts.load('500 14px "Inter Variable"', "Save changes");
export default ButtonStatefulPreview;
