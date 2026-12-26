// The preview, and a stack of its own that stays open: tints, icons, both buttons and texts that don't fit.
import { Bell } from "lucide-react";
import { AnimatedToastStack } from "@/components/motion/animated-toast-stack";
import { AnimatedToastStackPreview } from "@/components/previews/motion/animated-toast-stack.preview";

const long = "A sentence that goes on and on and on until it has nothing left to say about anything at all";

export default function Story() {
  return (
    <div className="relative w-full">
      <AnimatedToastStackPreview />
      <div className="absolute left-0" style={{ top: -88 }}>
        <AnimatedToastStack
          expand
          richColors
          duration={0}
          position="top-left"
          hotkey={[]}
          onDismiss={() => {}}
          maxVisible={4}
          toasts={[
            { id: "warning", status: "warning", title: long, description: `${long}. ${long}`, closeButton: true },
            { id: "info", status: "info", title: "Update ready" },
            { id: "success", status: "success", title: "Synced", icon: <Bell className="size-4" /> },
            {
              id: "neutral",
              title: long,
              cancel: { label: "Later", onClick: () => {} },
              action: { label: "Restart", onClick: () => {} },
            },
          ]}
        />
      </div>
    </div>
  );
}
