// The preview, and under it the states it doesn't show. In a flex column a fieldset has no height
// for what is in it, hence the boxes.
import {
  AdaptiveStepper,
  AdaptiveStepperDecrement,
  AdaptiveStepperIncrement,
  AdaptiveStepperValue,
} from "@/components/motion/adaptive-stepper";
import { AdaptiveStepperPreview } from "@/components/previews/motion/adaptive-stepper.preview";

export default function Story() {
  return (
    <>
      <AdaptiveStepperPreview />
      <div className="fixed flex flex-col gap-2" style={{ left: 92, top: 204 }}>
        <div className="h-12">
          <AdaptiveStepper defaultValue={2} disabled>
            <AdaptiveStepperDecrement />
            <AdaptiveStepperValue />
            <AdaptiveStepperIncrement />
          </AdaptiveStepper>
        </div>
        <div className="h-12">
          <AdaptiveStepper min={4} max={4}>
            <AdaptiveStepperDecrement />
            <AdaptiveStepperValue>{(value) => `${value} guests`}</AdaptiveStepperValue>
            <AdaptiveStepperIncrement />
          </AdaptiveStepper>
        </div>
      </div>
    </>
  );
}
