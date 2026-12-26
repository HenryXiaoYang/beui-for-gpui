// The preview, unchanged. While Chrome runs its own drag and drop, the page hears of only some of
// the player's mouse movements, so where a drag is differs from run to run. This stops it at the
// trusted `dragstart` and sends the page the same events for every movement: as in a browser, only
// a target that takes the `dragover` gets a `drop`, and until then nothing but the source is hovered.
import { useEffect } from "react";
import { AISidebarPreview } from "@/components/previews/agents/ai-sidebar.preview";

function useDragEvents() {
  useEffect(() => {
    let source: Element | null = null;
    let target: Element | null = null;
    const send = (type: string, on: Element, at: MouseEvent, data: DataTransfer) =>
      !on.dispatchEvent(
        new DragEvent(type, {
          bubbles: true,
          cancelable: true,
          clientX: at.clientX,
          clientY: at.clientY,
          dataTransfer: data,
        }),
      );
    const data = new DataTransfer();
    const cover = document.createElement("div");
    cover.style.cssText = "position:fixed;inset:0;z-index:9999";
    const hovered = document.createElement("style");
    hovered.textContent =
      "[data-dragging=true]{background:var(--color-muted)!important;color:var(--color-foreground)!important}" +
      "[data-dragging=true] button{opacity:1!important}";
    const start = (event: DragEvent) => {
      if (!event.isTrusted || !(event.target instanceof Element)) return;
      event.preventDefault();
      event.stopPropagation();
      source = event.target;
      send("dragstart", source, event, data);
      document.body.append(hovered, cover);
    };
    const move = (event: MouseEvent) => {
      if (!source) return;
      const over = document.elementsFromPoint(event.clientX, event.clientY)[1];
      target = over && send("dragover", over, event, data) ? over : null;
    };
    const end = (event: MouseEvent) => {
      if (!source) return;
      hovered.remove();
      cover.remove();
      if (target) send("drop", target, event, data);
      send("dragend", source, event, data);
      source = target = null;
    };
    document.addEventListener("dragstart", start, true);
    window.addEventListener("mousemove", move, true);
    window.addEventListener("mouseup", end, true);
    return () => {
      document.removeEventListener("dragstart", start, true);
      window.removeEventListener("mousemove", move, true);
      window.removeEventListener("mouseup", end, true);
    };
  }, []);
}

export default function Story() {
  useDragEvents();
  return <AISidebarPreview />;
}
