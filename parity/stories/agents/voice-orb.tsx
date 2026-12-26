// The preview, and orbs with what it can't show: steady levels, other colors, speeds and shapes,
// and one that a press on it pauses.
import { useState } from "react";
import { VoiceOrb } from "@/components/agents/voice-orb";
import { VoiceOrbPreview } from "@/components/previews/agents/voice-orb.preview";

export default function Story() {
  const [active, setActive] = useState(true);
  return (
    <div className="flex flex-col items-center gap-6">
      <VoiceOrbPreview />
      <div className="flex items-center gap-4">
        <VoiceOrb className="w-32" activity={0.8} speed={2} colors={["#4f7cff", "#fff", "#120a4a"]} />
        <div onClick={() => setActive(!active)}>
          <VoiceOrb className="w-32" activity={1} active={active} />
        </div>
        <VoiceOrb className="w-32" activity={Number.NaN} speed={0} />
        <VoiceOrb className="w-40" activity={0.5} style={{ aspectRatio: "auto", height: 80 }} />
      </div>
    </div>
  );
}
