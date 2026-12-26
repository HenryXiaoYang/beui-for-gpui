import { useState } from "react";
import { MorphingModal } from "@/components/motion/morphing-modal";
import { MorphingModalPreview } from "@/components/previews/motion/morphing-modal.preview";

// The preview, and the placement it doesn't show.
export default function MorphingModalStory() {
  const [view, setView] = useState<string | null>(null);
  return (
    <>
      <MorphingModalPreview />
      <button type="button" onClick={() => setView("note")} className="fixed left-4 top-4 h-10 rounded-full bg-muted px-5 text-sm">
        Center
      </button>
      <MorphingModal viewId={view} onClose={() => setView(null)} placement="center">
        <h2 className="text-base font-medium">In the middle</h2>
        <p className="mt-2 text-sm text-muted-foreground">Nothing in here takes the focus.</p>
      </MorphingModal>
    </>
  );
}
