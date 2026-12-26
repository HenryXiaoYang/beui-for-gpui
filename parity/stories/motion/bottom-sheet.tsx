import { useState } from "react";
import { BottomSheet } from "@/components/motion/bottom-sheet";
import { BottomSheetPreview } from "@/components/previews/motion/bottom-sheet.preview";

// The preview, and a sheet as tall as its content that has no title.
export default function BottomSheetStory() {
  const [open, setOpen] = useState(false);
  return (
    <>
      <BottomSheetPreview />
      <button
        type="button"
        onClick={() => setOpen(true)}
        className="fixed left-4 top-4 inline-flex h-10 items-center rounded-full border border-border bg-card px-5 text-sm font-medium text-foreground press hover:border-(--color-border-strong)"
      >
        Open auto
      </button>
      <BottomSheet open={open} onOpenChange={setOpen} snapPoints={["auto"]}>
        <p className="text-sm text-foreground">As tall as its content.</p>
        <button
          type="button"
          onClick={() => setOpen(false)}
          className="mt-4 inline-flex h-10 items-center rounded-full border border-border bg-card px-5 text-sm font-medium text-foreground press hover:border-(--color-border-strong)"
        >
          Done
        </button>
      </BottomSheet>
    </>
  );
}
