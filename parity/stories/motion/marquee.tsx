import { Marquee } from "@/components/motion/marquee";
const logos = ["Vercel", "Linear", "Stripe", "Figma", "GitHub", "Notion", "Loom", "Raycast"];
const pill = (l: string) => <div key={l} className="rounded-full border border-border bg-card px-6 py-3 text-sm font-medium">{l}</div>;
export default function T() {
  return (<div className="flex gap-8 h-[300px]">
    <Marquee direction="up" speed={10} gap="8px" className="h-full w-32">{logos.map(pill)}</Marquee>
    <Marquee direction="down" speed={10} className="h-full w-32">{logos.map(pill)}</Marquee>
    <div className="w-60 self-center"><Marquee direction="right" fade={false} speed={10}>{logos.map(pill)}</Marquee></div>
  </div>);
}
