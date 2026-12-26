// The preview, and under it the variants it doesn't show.
import { LockToggle } from "@/components/motion/lock-toggle";
import { LockTogglePreview } from "@/components/previews/micro-interactions/lock-toggle.preview";

export default function Story() {
  return (
    <>
      <LockTogglePreview />
      <div className="fixed left-2 flex gap-2" style={{ top: 160 }}>
        <LockToggle showLabel={false} />
        <LockToggle disabled defaultLocked={false} />
      </div>
    </>
  );
}
