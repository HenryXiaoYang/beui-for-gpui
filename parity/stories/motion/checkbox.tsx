// The preview, except that clicking the partly selected box selects it all, so that one mark
// takes over from the other.
import { useState } from "react";
import { Checkbox } from "@/components/motion/checkbox";

export default function Story() {
  const [terms, setTerms] = useState(true);
  const [updates, setUpdates] = useState(false);
  const [partial, setPartial] = useState(true);
  return (
    <div className="flex flex-col gap-3">
      <Checkbox checked={terms} onCheckedChange={setTerms} label="Accept terms and conditions" />
      <Checkbox checked={updates} onCheckedChange={setUpdates} label="Email me product updates" />
      <Checkbox checked indeterminate={partial} onCheckedChange={() => setPartial(!partial)} label="Select all (partial)" />
      <Checkbox checked disabled onCheckedChange={() => {}} label="Disabled" />
    </div>
  );
}
