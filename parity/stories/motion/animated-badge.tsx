// The preview, and under it the states it doesn't show.
import { Heart } from "lucide-react";
import { AnimatedBadge } from "@/components/motion/animated-badge";
import { AnimatedBadgePreview } from "@/components/previews/motion/animated-badge.preview";

export default function Story() {
  return (
    <>
      <AnimatedBadgePreview />
      <div className="fixed flex gap-2" style={{ left: 8, top: 236 }}>
        <AnimatedBadge icon={<Heart className="h-3.5 w-3.5" />}>Liked</AnimatedBadge>
        <AnimatedBadge status="success" showIcon={false}>
          Without an icon
        </AnimatedBadge>
        <AnimatedBadge status="warning" />
        <AnimatedBadge status="info" pulse>
          Breathing
        </AnimatedBadge>
      </div>
    </>
  );
}
