// The preview, and beside it rows that are disabled, bare, too long or have more than text in the title.
import { BouncyAccordion } from "@/components/motion/bouncy-accordion";
import { BouncyAccordionPreview } from "@/components/previews/motion/bouncy-accordion.preview";

const items = [
  { id: "badge", title: <span className="flex items-center gap-2">Updates<span className="rounded-full bg-primary px-2 text-xs font-medium text-primary-foreground">New</span></span>, description: "What changed." },
  { id: "disabled", title: "Disabled", description: "Never seen.", disabled: true },
  { id: "long", title: "A title too long for its row", description: "Cut off above." },
  { id: "bare", title: "Nothing in it" },
];

export default function Story() {
  return (
    <>
      <div style={{ position: "fixed", top: 40, left: 16, width: 240 }}>
        <BouncyAccordion items={items} defaultValue="long" />
      </div>
      <BouncyAccordionPreview />
    </>
  );
}
