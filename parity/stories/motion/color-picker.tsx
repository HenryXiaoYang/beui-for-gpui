// beUI leaves the eye dropper out where the browser has none, which is what GPUI is compared with.
import { ColorPickerPreview } from "@/components/previews/motion/color-picker.preview";

Reflect.deleteProperty(window, "EyeDropper");

export default ColorPickerPreview;
