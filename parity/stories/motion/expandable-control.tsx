import { Bell, X } from "lucide-react";
import { ExpandableButton, ExpandableChip } from "@/components/motion/expandable-control";
import { ExpandableControlPreview } from "@/components/previews/motion/expandable-control.preview";

// The preview, and controls that are disabled or start expanded.
export default function ExpandableControlStory() {
  return (
    <>
      <ExpandableControlPreview />
      <div className="fixed bottom-2 left-2">
        <ExpandableChip
          label="Vue"
          actionIcon={<X className="size-3.5" />}
          actionLabel="Remove Vue"
          defaultExpanded
          disabled
        />
      </div>
      <div className="fixed bottom-2 right-2">
        <ExpandableButton icon={<Bell className="size-4" />} label="Off" defaultExpanded disabled />
      </div>
    </>
  );
}
