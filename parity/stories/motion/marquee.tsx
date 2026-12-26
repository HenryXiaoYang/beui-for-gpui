// The preview, and the other directions around it.
import type { ReactNode } from "react";
import { Marquee } from "@/components/motion/marquee";
import { MarqueePreview } from "@/components/previews/motion/marquee.preview";

const tiles = ["One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten"].map((name) => (
  <div key={name} className="flex h-10 items-center justify-center rounded-full bg-muted px-6 text-sm font-medium text-foreground">
    {name}
  </div>
));
const At = ({ children, ...style }: { children: ReactNode; top: number; left: number; width: number }) => (
  <div style={{ position: "fixed", ...style }}>{children}</div>
);

export default function Story() {
  return (
    <>
      <At top={16} left={0} width={640}>
        <Marquee direction="right" speed={20} gap="8px" fade={false}>{tiles}</Marquee>
      </At>
      <At top={264} left={120} width={160}>
        <Marquee direction="up" speed={10} className="h-32">{tiles}</Marquee>
      </At>
      <At top={264} left={360} width={160}>
        <Marquee direction="down" speed={10} pauseOnHover={false} className="h-32">{tiles}</Marquee>
      </At>
      <MarqueePreview />
    </>
  );
}
