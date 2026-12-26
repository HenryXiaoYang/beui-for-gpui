// The preview, and a menu that opens downwards and has a disabled action.
import { LiquidActionMenu } from "@/components/motion/liquid-action-menu";
import { LiquidActionMenuPreview } from "@/components/previews/blocks/liquid-action-menu.preview";

export default function Story() {
  return (
    <div className="relative w-full">
      <LiquidActionMenuPreview />
      <div className="absolute left-4" style={{ top: 64 }}>
        <LiquidActionMenu
          side="bottom"
          align="start"
          gap={14}
          items={[
            { id: "copy", label: "Copy" },
            { id: "move", label: "Move to folder", disabled: true },
          ]}
        />
      </div>
    </div>
  );
}
