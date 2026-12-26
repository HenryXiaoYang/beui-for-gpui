// The preview, and under it the states it doesn't show.
import { InlineSlider } from "@/components/motion/range-slider-inline";
import { InlineSliderPreview } from "@/components/previews/motion/range-slider-inline.preview";

export default function Story() {
  return (
    <>
      <InlineSliderPreview />
      <div className="fixed flex flex-col gap-2" style={{ left: 40, top: 175, width: 384 }}>
        <InlineSlider
          label="A label that is far too long for its part of it"
          defaultValue={50}
          format={(value) => `${value} of one hundred, more or less`}
        />
        <InlineSlider label="Few" max={3} defaultValue={2} disabled />
      </div>
    </>
  );
}
