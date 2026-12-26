import { Check, Copy } from "lucide-react";
import { ActionSwapButton, type ActionSwapItem } from "@/components/motion/action-swap";
import { ActionSwapCascadePreview } from "@/components/previews/motion/action-swap-cascade.preview";

const ITEMS: ActionSwapItem[] = [
  { id: "copy", label: "Copy link", icon: <Copy className="h-4 w-4" /> },
  { id: "copied", label: "Copied!", icon: <Check className="h-4 w-4" /> },
];

// The preview, and the variants and sizes it doesn't show.
export default function ActionSwapStory() {
  return (
    <>
      <ActionSwapCascadePreview />
      <div className="fixed bottom-4 left-4 flex items-center gap-3">
        <ActionSwapButton items={ITEMS} variant="ghost" size="sm" animation="cascade" />
        <ActionSwapButton items={ITEMS} variant="outline" size="lg" animation="roll" />
        <ActionSwapButton items={ITEMS} size="icon" />
        <ActionSwapButton items={ITEMS} disabled />
      </div>
    </>
  );
}
