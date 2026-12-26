// The preview, and under it the states it doesn't show.
import { NotificationBell } from "@/components/motion/notification-bell";
import { NotificationBellPreview } from "@/components/previews/micro-interactions/notification-bell.preview";

export default function Story() {
  return (
    <>
      <NotificationBellPreview />
      <div className="fixed flex gap-2" style={{ left: 8, top: 152 }}>
        <NotificationBell defaultCount={12} disabled />
        <NotificationBell defaultCount={120} max={99} disabled />
      </div>
    </>
  );
}
