// The preview, and a small bar that starts expanded in too little room, with a disabled action.
import { Clipboard, Copy, Scissors, Trash } from "lucide-react";
import { ExpandableActionBar } from "@/components/motion/expandable-action-bar";
import { ExpandableActionBarPreview } from "@/components/previews/blocks/expandable-action-bar.preview";

export default function Story() {
  return (
    <div className="flex w-full flex-col items-center gap-6">
      <ExpandableActionBarPreview />
      <div style={{ width: 280 }}>
        <ExpandableActionBar
          size="sm"
          defaultExpanded
          expandOnHover={false}
          items={[
            { id: "cut", label: "Cut", icon: <Scissors className="h-3.5 w-3.5" />, shortcut: "X" },
            { id: "copy", label: "Copy", icon: <Copy className="h-3.5 w-3.5" />, disabled: true },
            { id: "paste", label: "Paste", icon: <Clipboard className="h-3.5 w-3.5" />, badge: "12" },
            { id: "delete", label: "Delete forever", icon: <Trash className="h-3.5 w-3.5" /> },
          ]}
        />
      </div>
    </div>
  );
}
