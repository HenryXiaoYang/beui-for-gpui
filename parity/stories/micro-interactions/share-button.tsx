// The preview, and beside it what the preview doesn't show.
import { Bell, Bookmark, Heart, Send, Star } from "lucide-react";
import { ShareButton } from "@/components/motion/share-button";
import { ShareButtonPreview } from "@/components/previews/micro-interactions/share-button.preview";

const ACTIONS = [
  { id: "save", label: "Save", doneLabel: "Saved", icon: <Bookmark className="size-4" /> },
  { id: "like", label: "Like", icon: <Heart className="size-4" /> },
  { id: "star", label: "Star it for later", icon: <Star className="size-4" /> },
  { id: "send", label: "Send", icon: <Send className="size-4" /> },
  { id: "bell", label: "Remind me", icon: <Bell className="size-4" /> },
];

export default function Story() {
  return (
    <>
      <ShareButtonPreview />
      <div className="fixed" style={{ left: 120, top: 130 }}>
        <ShareButton actions={ACTIONS} onAction={(id) => (id === "send" ? Promise.reject() : undefined)} />
      </div>
    </>
  );
}
