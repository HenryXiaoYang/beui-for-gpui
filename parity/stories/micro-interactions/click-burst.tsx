// The preview, and beside it what the preview doesn't show.
import { ClickBurst } from "@/components/motion/click-burst";
import { ClickBurstPreview } from "@/components/previews/micro-interactions/click-burst.preview";

export default function Story() {
  return (
    <>
      <ClickBurstPreview />
      <div className="fixed left-2 flex" style={{ top: 160 }}>
        <ClickBurst>
          <button type="button" aria-label="Plain" className="h-10 w-16 rounded-lg bg-muted outline-none" />
        </ClickBurst>
      </div>
    </>
  );
}
