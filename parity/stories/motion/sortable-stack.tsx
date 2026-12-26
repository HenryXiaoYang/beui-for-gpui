import { SortableList } from "@/components/motion/sortable-list";
import { SortableListPreview } from "@/components/previews/motion/sortable-stack.preview";

// The preview, and a disabled list in the default composition.
export default function SortableListStory() {
  return (
    <>
      <SortableListPreview />
      <div className="fixed bottom-2 left-4 w-60">
        <SortableList
          defaultItems={[{ id: "locked", title: "Locked" }]}
          getItemLabel={(item) => item.title}
          renderItem={(item) => <span className="block text-sm">{item.title}</span>}
          showUndo={false}
          disabled
        />
      </div>
    </>
  );
}
