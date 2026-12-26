// The preview, and below it a feed that failed to load and one that is empty.
import { useState } from "react";
import { InfiniteMasonry } from "@/components/motion/infinite-masonry";
import { InfiniteMasonryPreview } from "@/components/previews/blocks/infinite-masonry.preview";

const card = () => <div className="h-20 rounded-2xl border border-border bg-card" />;

export default function Story() {
  const [page, setPage] = useState<"failed" | "loading" | "loaded">("failed");
  const retry = () => {
    setPage("loading");
    setTimeout(() => setPage("loaded"), 650);
  };
  return (
    <div className="w-full max-w-5xl">
      <InfiniteMasonryPreview />
      <div className="mt-3 grid grid-cols-2 gap-3">
        <InfiniteMasonry
          className="h-72"
          items={page === "loaded" ? [0, 1] : [0]}
          getItemKey={(item) => item}
          renderItem={card}
          onLoadMore={() => {}}
          hasMore={page !== "loaded"}
          loading={page === "loading"}
          error={page === "failed" ? "The connection was lost. Check your network and try again." : undefined}
          onRetry={retry}
          endState="You're all caught up"
        />
        <InfiniteMasonry
          className="h-72"
          items={[] as number[]}
          getItemKey={(item) => item}
          renderItem={card}
          onLoadMore={() => {}}
          hasMore={false}
        />
      </div>
    </div>
  );
}
