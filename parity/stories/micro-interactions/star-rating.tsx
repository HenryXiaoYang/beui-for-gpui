// The preview, and above it ratings that can't be changed.
import { StarRating } from "@/components/motion/star-rating";
import { StarRatingPreview } from "@/components/previews/micro-interactions/star-rating.preview";

export default function Story() {
  return (
    <>
      <div style={{ position: "fixed", top: 8, left: 8, display: "flex", gap: 24 }}>
        <StarRating value={3} readOnly />
        <StarRating value={2} disabled />
      </div>
      <StarRatingPreview />
    </>
  );
}
