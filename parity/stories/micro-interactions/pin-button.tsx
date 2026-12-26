// The preview, and under it the variants it doesn't show.
import { PinButton } from "@/components/motion/pin-button";
import { PinButtonPreview } from "@/components/previews/micro-interactions/pin-button.preview";

export default function Story() {
  return (
    <>
      <PinButtonPreview />
      <div className="fixed left-2 flex gap-2" style={{ top: 262 }}>
        <PinButton />
        <PinButton defaultPinned disabled />
        <PinButton defaultPinned showLabel={false} />
      </div>
    </>
  );
}
