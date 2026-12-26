import { ResendButton } from "@/components/motion/resend-button";
import { ResendButtonPreview } from "@/components/previews/micro-interactions/resend-button.preview";
export default function Story() {
  return (
    <div style={{ display: "grid", gridTemplateColumns: "180px 180px", gridAutoRows: 60, alignItems: "center", justifyItems: "center" }}>
      <ResendButtonPreview />
      <ResendButton seconds={90} startOnMount={false} onResend={() => {}} labels={{ cooldown: "Again in {time} min" }} />
      <ResendButton seconds={600} disabled />
    </div>
  );
}
