// Shows one beUI preview, unchanged, on a bare stage.
import { createRoot } from "react-dom/client";
import type { ComponentType } from "react";
import "./main.css";
import { previews } from "@/components/previews";

declare global {
  interface Window {
    __reseed?: () => void;
    __start: () => void;
  }
}

const params = new URLSearchParams(location.search);
const story = params.get("story") ?? "";
if (params.get("theme") === "dark") document.documentElement.classList.add("dark");

// A file in parity/stories replaces the preview, for states the preview can't show.
// The player says when there is one, because Vite only looks for new files as it starts.
const Story: ComponentType = params.has("custom")
  ? (await import(/* @vite-ignore */ `../stories/${story}.tsx`)).default
  : previews[story];
if (!Story) throw new Error(`no story ${story}`);

const stage = document.getElementById("stage") as HTMLElement;
Object.assign(stage.style, {
  width: "100vw", height: "100vh", display: "flex", alignItems: "center", justifyContent: "center", overflow: "hidden",
});

// Previews load lazily. Rendering one out of sight first means that the real one appears whole, in
// a single step, when the player asks for it.
const rehearsal = document.createElement("div");
rehearsal.style.display = "none";
document.body.append(rehearsal);
const root = createRoot(rehearsal);
root.render(<Story />);

Object.assign(window, {
  __ready: () => rehearsal.querySelector("*") !== null,
  __start: () => {
    root.unmount();
    rehearsal.remove();
    window.__reseed?.();
    createRoot(stage).render(<Story />);
  },
});
if (!window.__reseed) {
  // Opened by hand rather than by the player.
  const wait = setInterval(() => {
    if (rehearsal.querySelector("*")) {
      clearInterval(wait);
      window.__start();
    }
  }, 50);
}
