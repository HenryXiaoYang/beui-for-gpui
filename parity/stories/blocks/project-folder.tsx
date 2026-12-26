import { ProjectFolder } from "@/components/motion/project-folder";
import { ProjectFolderPreview } from "@/components/previews/blocks/project-folder.preview";

// The preview, and a disabled folder with a long title and one file.
export default function ProjectFolderStory() {
  return (
    <>
      <ProjectFolderPreview />
      <div className="fixed left-4 top-4">
        <ProjectFolder
          title="Archived material from the first exhibition"
          description="Nobody has touched it for years"
          previews={[{ id: "sheet", content: <span className="block h-full bg-sky-200" /> }]}
          itemLabel="sheet"
          className="h-48 w-52"
          disabled
        />
      </div>
    </>
  );
}
