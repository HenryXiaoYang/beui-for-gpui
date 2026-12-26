// The preview, and beside it what the preview doesn't show.
import { PollVote } from "@/components/motion/poll-vote";
import { PollVotePreview } from "@/components/previews/micro-interactions/poll-vote.preview";

const OPTIONS = [
  { id: "long", label: "A choice whose words need more room than there is", votes: 0 },
  { id: "short", label: "Short", votes: 0 },
];

export default function Story() {
  return (
    <>
      <PollVotePreview />
      <div className="fixed left-2 w-44" style={{ top: 20 }}>
        <PollVote defaultValue="long" options={OPTIONS} />
      </div>
    </>
  );
}
