// The preview, and a small rail that starts expanded and has a disabled action.
import { OverflowActions } from "@/components/motion/overflow-actions";
import { OverflowActionsPreview } from "@/components/previews/blocks/overflow-actions.preview";

export default function Story() {
  return (
    <div className="flex w-full flex-col items-center gap-6">
      <OverflowActionsPreview />
      <OverflowActions
        size="sm"
        defaultExpanded
        collapseOnAction
        primaryActions={[
          { id: "copy", label: "Copy" },
          { id: "move", label: "Move", disabled: true },
        ]}
        overflowActions={[{ id: "archive", label: "Archive" }]}
      />
    </div>
  );
}
