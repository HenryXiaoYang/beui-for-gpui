// The preview, and under it a disabled input with a text that is hard to wrap.
import { PromptInput } from "@/components/agents/prompt-input";
import { PromptInputPreview } from "@/components/previews/agents/prompt-input.preview";

const TEXT = `Long${"word".repeat(24)} 👩‍👩‍👧 é 今天天气很好我们去公园散步吧今天天气很好我们去公园散步吧\n\nand (so) on.\n`;

export default function Story() {
  return (
    <div className="relative flex w-full items-center justify-center" style={{ height: 460 }}>
      <PromptInputPreview />
      <div className="absolute" style={{ left: 40, top: 306, width: 480 }}>
        <PromptInput disabled maxRows={3} defaultValue={TEXT} models={[{ value: "a", label: "A" }]} model="gone" actions={[{ value: "a", label: "A" }]} />
      </div>
    </div>
  );
}
