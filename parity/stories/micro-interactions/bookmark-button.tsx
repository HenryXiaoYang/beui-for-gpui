// The preview, and under it the variants it doesn't show.
import { BookmarkButton } from "@/components/motion/bookmark-button";
import { BookmarkButtonPreview } from "@/components/previews/micro-interactions/bookmark-button.preview";

export default function Story() {
  return (
    <>
      <BookmarkButtonPreview />
      <div className="fixed left-2 flex gap-2" style={{ top: 84 }}>
        <BookmarkButton showLabel={false} />
        <BookmarkButton defaultSaved disabled />
        <BookmarkButton defaultSaved showLabel={false} />
      </div>
    </>
  );
}
