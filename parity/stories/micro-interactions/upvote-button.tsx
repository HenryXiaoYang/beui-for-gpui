import { UpvoteButton } from "@/components/motion/upvote-button";
import { UpvoteButtonPreview } from "@/components/previews/micro-interactions/upvote-button.preview";
export default function Story() {
  return (
    <div style={{ display: "grid", gridTemplateColumns: "80px 110px 110px", alignItems: "center", justifyItems: "start" }}>
      <UpvoteButtonPreview />
      <UpvoteButton orientation="horizontal" count={9} />
      <UpvoteButton orientation="horizontal" count={99} defaultVoted disabled />
    </div>
  );
}
