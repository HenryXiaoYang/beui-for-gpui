// The preview, with a disabled input, one that is wrong from the start and doesn't say why, and one
// whose message takes its room only while it is there.
import { Mail } from "lucide-react";
import { useState } from "react";
import { Input } from "@/components/motion/input";
import { InputPreview } from "@/components/previews/motion/input.preview";

export default function Story() {
  const [code, setCode] = useState("12");
  return (
    <div className="flex w-full max-w-xs flex-col gap-4">
      <InputPreview />
      <Input label="Name" disabled leftIcon={<Mail />} defaultValue="Ada Lovelace" />
      <Input error placeholder="Required" />
      <Input label="Code" value={code} onChange={setCode} error={code.length < 4 ? "Four digits, please." : undefined} />
    </div>
  );
}
