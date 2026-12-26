// beUI leaves the eye dropper out where the browser has none, which is what GPUI is compared with.
import {
  ColorPicker,
  ColorPickerAlpha,
  ColorPickerArea,
  ColorPickerChannels,
  ColorPickerHexInput,
  ColorPickerHue,
  ColorPickerPreset,
  ColorPickerPresets,
  ColorPickerSwatch,
} from "@/components/motion/color-picker";
import { ColorPickerPreview } from "@/components/previews/motion/color-picker.preview";

Reflect.deleteProperty(window, "EyeDropper");

export default function Story() {
  return (
    <div style={{ display: "grid", gridTemplateColumns: "480px 320px", alignItems: "center", width: 800 }}>
      <ColorPickerPreview />
      <div className="flex flex-col gap-6">
        <ColorPicker defaultValue="#e5b63c" alpha={false}>
          <ColorPickerArea />
          <ColorPickerHue />
          <ColorPickerAlpha />
          <ColorPickerHexInput />
          <ColorPickerPresets>
            <ColorPickerPreset value="#3478f6" />
            <ColorPickerPreset value="#65a65a" />
          </ColorPickerPresets>
        </ColorPicker>
        <ColorPicker defaultValue="#169d8380" disabled>
          <ColorPickerAlpha />
          <div className="flex gap-1.5">
            <ColorPickerChannels />
            <ColorPickerSwatch />
          </div>
          <ColorPickerPresets>
            <ColorPickerPreset value="#3478f6" />
          </ColorPickerPresets>
        </ColorPicker>
      </div>
    </div>
  );
}
