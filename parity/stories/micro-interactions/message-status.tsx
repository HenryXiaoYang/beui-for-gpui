// The preview, and in the corner one without a label that a click moves on, also halfway.
import { useState } from "react";
import { MessageStatus, type MessageStatusValue } from "@/components/motion/message-status";
import { MessageStatusPreview } from "@/components/previews/micro-interactions/message-status.preview";

const STEPS: MessageStatusValue[] = ["sending", "sent", "delivered", "read"];

export default function Story() {
  const [step, setStep] = useState(3);
  return (
    <>
      <MessageStatusPreview />
      <div className="fixed left-2 top-2 flex" onClick={() => setStep((value) => (value + 1) % STEPS.length)}>
        <MessageStatus status={STEPS[step]} />
      </div>
    </>
  );
}
