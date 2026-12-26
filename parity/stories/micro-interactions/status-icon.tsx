// The preview, and in the corner a larger one that a click moves on, also halfway.
import { useState } from "react";
import { StatusIcon, type StatusIconStatus } from "@/components/motion/status-icon";
import { StatusIconPreview } from "@/components/previews/micro-interactions/status-icon.preview";

const STEPS: StatusIconStatus[] = ["idle", "syncing", "error", "syncing", "success", "idle", "warning"];

export default function Story() {
  const [step, setStep] = useState(0);
  return (
    <>
      <StatusIconPreview />
      <div className="fixed left-2 top-2 flex" onClick={() => setStep((value) => (value + 1) % STEPS.length)}>
        <StatusIcon status={STEPS[step]} size={32} />
      </div>
    </>
  );
}
