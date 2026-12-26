import { WheelPicker } from "@/components/motion/wheel-picker";
import { WheelPickerPreview } from "@/components/previews/motion/wheel-picker.preview";
export default function Story() {
  return (
    <div style={{ display: "grid", gridTemplateColumns: "420px 120px 120px", alignItems: "center", justifyItems: "center" }}>
      <WheelPickerPreview />
      <WheelPicker className="w-24" options={["Small", { label: "Medium", value: "m" }, "Large"]} defaultValue="m" />
      <WheelPicker className="w-24" options={["Small", "Medium", "Large"]} visibleCount={3} itemHeight={30} disabled />
    </div>
  );
}
