// The preview, and under it the states it doesn't show.
import { RangeSlider } from "@/components/motion/range-slider";
import { RangeSliderPreview } from "@/components/previews/motion/range-slider.preview";

export default function Story() {
  return (
    <>
      <RangeSliderPreview />
      <div className="fixed flex flex-col gap-2" style={{ left: 40, top: 205, width: 384 }}>
        <RangeSlider defaultValue={6} max={10} step={4} disabled />
        <RangeSlider defaultValue={70} showTicks={false} />
      </div>
    </>
  );
}
