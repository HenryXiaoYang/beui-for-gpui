// The preview, and under it the states it doesn't show.
import { BubbleSlider } from "@/components/motion/range-slider-bubble";
import { RangeSliderBubblePreview } from "@/components/previews/motion/range-slider-bubble.preview";

export default function Story() {
  return (
    <>
      <RangeSliderBubblePreview />
      <div className="fixed flex flex-col gap-2" style={{ left: 40, top: 225, width: 384 }}>
        <BubbleSlider defaultValue={62} disabled />
      </div>
    </>
  );
}
