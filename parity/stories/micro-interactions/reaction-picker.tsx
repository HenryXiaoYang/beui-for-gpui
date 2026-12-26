import { ReactionPicker } from "@/components/motion/reaction-picker";
import { ReactionPickerPreview } from "@/components/previews/micro-interactions/reaction-picker.preview";
const emoji = (icon: string) => <span className="text-xl leading-none">{icon}</span>;
export default function Story() {
  return (
    <div style={{ display: "grid", gridTemplateColumns: "240px 160px", alignItems: "end", justifyItems: "start" }}>
      <ReactionPickerPreview />
      <ReactionPicker
        defaultValue="up"
        reactions={[
          { id: "up", label: "Thumbs up", icon: emoji("👍") },
          { id: "rocket", label: "Rocket", icon: emoji("🚀") },
        ]}
      />
    </div>
  );
}
