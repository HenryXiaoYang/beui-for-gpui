// The preview, and under it the states it doesn't show.
import { FluidSlider } from "@/components/motion/range-slider-fluid";
import { RangeSliderFluidPreview } from "@/components/previews/motion/range-slider-fluid.preview";

export default function Story() {
  return (
    <>
      <RangeSliderFluidPreview />
      <div className="fixed flex flex-col gap-2" style={{ left: 40, top: 190, width: 384 }}>
        <FluidSlider
          label="A label that is far too long to fit on one line of a slider"
          defaultValue={62}
          format={(value) => `${value} of 100`}
        />
        <FluidSlider defaultValue={30} disabled />
      </div>
    </>
  );
}
