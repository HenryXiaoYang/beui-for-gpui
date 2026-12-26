import { ArcPicker } from "@/components/motion/arc-picker";
import { ArcPickerPreview } from "@/components/previews/motion/arc-picker.preview";
const options = [
  { value: "a", label: "Short" },
  { value: "b", label: "Not today", disabled: true },
  { value: "c", label: "A label that is far too long for this" },
  { value: "d", label: "Last" },
];
export default function Story() {
  return (
    <div style={{ display: "grid", gridTemplateColumns: "680px 260px", alignItems: "center", justifyItems: "center", width: 940 }}>
      <ArcPickerPreview />
      <div className="flex w-60 flex-col gap-4">
        <ArcPicker options={options} visibleCount={5} />
        <ArcPicker options={options} side="top" defaultValue="d" disabled />
        <ArcPicker options={[]} visibleCount={3} />
      </div>
    </div>
  );
}
