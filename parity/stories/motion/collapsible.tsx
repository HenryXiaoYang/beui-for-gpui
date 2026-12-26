// The preview, and above it one that is disabled.
import { Collapsible, CollapsibleContent, CollapsibleIndicator, CollapsibleTrigger } from "@/components/motion/collapsible";
import { CollapsiblePreview } from "@/components/previews/motion/collapsible.preview";

export default function Story() {
  return (
    <>
      <div style={{ position: "fixed", top: 4, left: 16, width: 448 }}>
        <Collapsible disabled className="rounded-3xl border border-border bg-background p-2">
          <CollapsibleTrigger>
            Disabled
            <CollapsibleIndicator />
          </CollapsibleTrigger>
          <CollapsibleContent>Never seen</CollapsibleContent>
        </Collapsible>
      </div>
      <CollapsiblePreview />
    </>
  );
}
