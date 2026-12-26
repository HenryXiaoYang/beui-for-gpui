// The preview, and under it the variants it doesn't show.
import { CopyButton } from "@/components/motion/copy-button";
import { CopyButtonPreview } from "@/components/previews/micro-interactions/copy-button.preview";

export default function Story() {
  return (
    <>
      <CopyButtonPreview />
      <div className="fixed left-2 flex gap-2" style={{ top: 84 }}>
        <CopyButton value="beui" timeout={400} />
        <CopyButton value="beui" showLabel disabled />
      </div>
    </>
  );
}
