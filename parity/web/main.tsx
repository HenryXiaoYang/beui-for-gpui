// Shows one beUI preview, unchanged, on a bare stage.
import { createRoot } from "react-dom/client";
import type { ComponentType } from "react";
import "./main.css";
import { previews } from "@/components/previews";

const params = new URLSearchParams(location.search);
const story = params.get("story") ?? "";
if (params.get("theme") === "dark") document.documentElement.classList.add("dark");

// A file in parity/stories replaces the preview, for states the preview can't show.
const custom = import.meta.glob<{ default: ComponentType }>("../stories/**/*.tsx");
const load = custom[`../stories/${story}.tsx`];
const Story = load ? (await load()).default : previews[story];
if (!Story) throw new Error(`no story ${story}`);

const stage = document.getElementById("stage") as HTMLElement;
Object.assign(stage.style, {
  width: "100vw", height: "100vh", display: "flex", alignItems: "center", justifyContent: "center", overflow: "hidden",
});
createRoot(stage).render(<Story />);
