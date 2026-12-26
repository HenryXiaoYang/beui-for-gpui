// The preview, and under it cards that it doesn't have: one to dismiss, and a settled one.
import { ApprovalCard } from "@/components/agents/approval-card";
import { ApprovalCardReviewPreview } from "@/components/previews/agents/approval-card-review.preview";

export default function Story() {
  return (
    <div className="flex w-full flex-col items-center gap-3">
      <ApprovalCardReviewPreview />
      <div className="w-full max-w-lg" style={{ height: 160 }}>
        <ApprovalCard questions={[{ id: "name", title: "What should the release be called?", allowCustom: true }]} onDismiss={() => {}} />
      </div>
      <div className="w-full max-w-lg" style={{ height: 80 }}>
        <ApprovalCard status="changes-requested" />
      </div>
    </div>
  );
}
