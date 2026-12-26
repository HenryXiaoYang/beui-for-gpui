// The preview, and beside it what the preview doesn't show.
import { confetti } from "@/components/motion/confetti";
import { ConfettiPreview } from "@/components/previews/micro-interactions/confetti.preview";

export default function Story() {
  return (
    <>
      <ConfettiPreview />
      <button
        type="button"
        aria-label="Sideways"
        className="fixed top-2 left-2 size-10 rounded-lg bg-muted outline-none"
        onClick={() => void confetti({ count: 40, colors: ["#dc2626", "#2563eb"], angle: 20, spread: 10, power: 1.5 })}
      />
    </>
  );
}
