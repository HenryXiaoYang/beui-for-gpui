// The preview, and under it the states it doesn't show.
import { WaveSlider } from "@/components/motion/range-slider-wave";
import { RangeSliderWavePreview } from "@/components/previews/motion/range-slider-wave.preview";

export default function Story() {
  return (
    <>
      <RangeSliderWavePreview />
      <div className="fixed flex flex-col gap-2" style={{ left: 40, top: 225, width: 448 }}>
        <WaveSlider bars={12} defaultValue={70} disabled />
      </div>
    </>
  );
}
