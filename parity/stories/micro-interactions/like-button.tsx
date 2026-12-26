// The preview, and under it the states it doesn't show.
import { LikeButton } from "@/components/motion/like-button";
import { LikeButtonPreview } from "@/components/previews/micro-interactions/like-button.preview";

export default function Story() {
  return (
    <>
      <LikeButtonPreview />
      <div className="fixed flex gap-2" style={{ left: 8, top: 156 }}>
        <LikeButton count={3} disabled />
        <LikeButton defaultLiked disabled />
      </div>
    </>
  );
}
