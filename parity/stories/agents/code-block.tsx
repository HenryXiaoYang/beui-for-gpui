// The preview, and under it a block without line numbers and copy button, whose lines go on out of view. Not one with
// `wrap`, which does nothing in beUI: its `min-w-max` keeps the lines long.
import { CodeBlock } from "@/components/agents/code-block";
import { CodeBlockPreview } from "@/components/previews/agents/code-block.preview";

const SCRIPT = [
  "# Everything that has to pass before a release, in the order the pipeline runs it.",
  "bun run lint --max-warnings 0 && bun run typecheck && bun test tests/a11y.test.tsx --coverage --reporter=verbose",
  "echo done",
].join("\n");

export default function CodeBlockStory() {
  return (
    <div style={{ display: "grid", gap: 24, width: 576 }}>
      <CodeBlockPreview />
      <CodeBlock code={SCRIPT} language="bash" highlightLines={[2]} showLineNumbers={false} copyable={false} />
    </div>
  );
}
