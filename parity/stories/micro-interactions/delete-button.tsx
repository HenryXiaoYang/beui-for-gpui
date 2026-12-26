// The preview, and beside it what the preview doesn't show.
import { DeleteButton } from "@/components/motion/delete-button";
import { DeleteButtonPreview } from "@/components/previews/micro-interactions/delete-button.preview";

export default function Story() {
  return (
    <>
      <DeleteButtonPreview />
      <div className="fixed left-2" style={{ top: 76 }}>
        <DeleteButton disabled />
      </div>
    </>
  );
}
