import { ClapButton } from "@/components/motion/clap-button";
import { ClapButtonPreview } from "@/components/previews/micro-interactions/clap-button.preview";
export default function Story() {
  return (
    <div style={{ display: "grid", gridTemplateColumns: "320px 160px 120px", alignItems: "end", justifyItems: "center" }}>
      <ClapButtonPreview />
      <ClapButton defaultCount={1234} />
      <ClapButton defaultCount={7} defaultClaps={7} disabled />
    </div>
  );
}
