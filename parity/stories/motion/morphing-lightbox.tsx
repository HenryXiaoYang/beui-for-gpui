import { useState } from "react";
import { ImageViewer, ImageViewerContent } from "@/components/motion/morphing-lightbox";
import { MorphingLightboxPreview } from "@/components/previews/motion/morphing-lightbox.preview";

const MISSING = [{ id: "missing", src: "data:image/png;base64,AAAA", alt: "Nothing", width: 4, height: 3 }];

// The preview, and an image that can't be loaded in a viewer without thumbnails.
export default function MorphingLightboxStory() {
  const [value, setValue] = useState<string | null>(null);
  return (
    <>
      <MorphingLightboxPreview />
      <button type="button" onClick={() => setValue("missing")} className="fixed left-4 top-4 h-10 rounded-full bg-muted px-5 text-sm">
        Missing
      </button>
      <ImageViewer images={MISSING} value={value} onValueChange={setValue}>
        <ImageViewerContent />
      </ImageViewer>
    </>
  );
}
