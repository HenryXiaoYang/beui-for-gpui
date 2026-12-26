// The preview, and beside it one that has failed.
import { useState } from "react";
import { ImageGeneration } from "@/components/agents/image-generation";
import { ImageGenerationPreview } from "@/components/previews/agents/image-generation.preview";

export default function Story() {
  const [retried, setRetried] = useState(false);
  return (
    <div className="flex items-start gap-6">
      <div style={{ width: 240 }}>
        <ImageGenerationPreview />
      </div>
      <div style={{ width: 240 }}>
        <ImageGeneration
          prompt="a prompt that is far too long to fit in the narrow column that it has"
          resolution=""
          aspectRatio={1.6}
          status={retried ? "generating" : "error"}
          onRetry={() => setRetried(true)}
        >
          <div style={{ background: "linear-gradient(90deg, #60538d, #e59b7b)" }} />
        </ImageGeneration>
      </div>
    </div>
  );
}
