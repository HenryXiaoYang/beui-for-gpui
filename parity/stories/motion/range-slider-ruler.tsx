// The preview, and under it the states it doesn't show.
import { RulerSlider } from "@/components/motion/range-slider-ruler";
import { RangeSliderRulerPreview } from "@/components/previews/motion/range-slider-ruler.preview";

export default function Story() {
  return (
    <>
      <RangeSliderRulerPreview />
      <div className="fixed flex flex-col gap-2" style={{ left: 40, top: 200, width: 384 }}>
        <RulerSlider max={10} step={4} defaultValue={10} gap={40} majorEvery={1} disabled />
      </div>
    </>
  );
}
