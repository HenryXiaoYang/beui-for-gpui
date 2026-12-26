// The preview, and under it the states it doesn't show.
import { NumberTicker } from "@/components/motion/number-ticker";
import { NumberTickerPreview } from "@/components/previews/motion/number-ticker.preview";

export default function Story() {
  return (
    <>
      <NumberTickerPreview />
      <div className="fixed flex gap-6" style={{ left: 8, top: 196 }}>
        <NumberTicker
          value={1234.5}
          decimals={2}
          locale="en-US"
          prefix="$"
          suffix=" USD"
          blur
        />
        <NumberTicker value={7} pad={4} animateOnMount={false} />
      </div>
    </>
  );
}
