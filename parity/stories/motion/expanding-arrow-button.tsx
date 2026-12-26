// The preview, with a disabled button of each kind that can be.
import { ExpandingArrowButton } from "@/components/motion/expanding-arrow-button";
import { HoldActionButton } from "@/components/motion/hold-action-button";
import { ExpandingArrowButtonPreview } from "@/components/previews/motion/expanding-arrow-button.preview";

export default function Story() {
  return (
    <div className="flex flex-col gap-4">
      <ExpandingArrowButtonPreview />
      <ExpandingArrowButton disabled>Not yet</ExpandingArrowButton>
      <HoldActionButton disabled type="horizontal">
        Not yet
      </HoldActionButton>
    </div>
  );
}
