import { Timeline } from "@/components/motion/timeline";
import { TimelinePreview } from "@/components/previews/motion/timeline.preview";
const events = [
  { id: "a", date: "2023-12-31", title: "A title that does not fit on one line" },
  { id: "b", date: "2024-02-29", title: "Second" },
  { id: "c", date: "2026-01-01", title: "Third", meta: "3 likes" },
];
export default function Story() {
  return (
    <div style={{ display: "grid", gridTemplateColumns: "1100px 420px", alignItems: "center", width: 1520 }}>
      <TimelinePreview />
      <div>
        <Timeline events={events} height={300} defaultValue="b" />
        <Timeline events={events} height={260} years={false} ruler={false} cables={false} itemWidth={160} />
      </div>
    </div>
  );
}
