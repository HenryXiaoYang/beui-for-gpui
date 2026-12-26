// The preview, and beside it what the preview doesn't show.
import { MuteToggle } from "@/components/motion/mute-toggle";
import { MuteTogglePreview } from "@/components/previews/micro-interactions/mute-toggle.preview";

export default function Story() {
  return (
    <>
      <MuteTogglePreview />
      <div className="fixed left-2" style={{ top: 72 }}>
        <MuteToggle defaultMuted disabled />
      </div>
    </>
  );
}
