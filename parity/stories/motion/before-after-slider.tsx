// The preview, and below it a disabled one without labels.
import { BeforeAfterSlider } from "@/components/motion/before-after-slider";
import { BeforeAfterSliderPreview } from "@/components/previews/motion/before-after-slider.preview";

export default function Story() {
  return (
    <div className="w-full">
      <BeforeAfterSliderPreview />
      <div className="mx-auto w-full max-w-xl px-4 pb-6">
        <BeforeAfterSlider
          disabled
          showLabels={false}
          defaultValue={30}
          className="h-24"
          before={<div className="size-full bg-foreground" />}
          after={<div className="size-full bg-border" />}
        />
      </div>
    </div>
  );
}
