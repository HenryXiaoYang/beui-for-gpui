// The preview, with what it doesn't show: disabled buttons and a link.
import { Button, ButtonLink } from "@/components/motion/button/base";
import { ButtonBasePreview } from "@/components/previews/motion/button-base.preview";

export default function Story() {
  return (
    <div className="flex flex-col items-center gap-6">
      <ButtonBasePreview />
      <div className="flex items-center gap-3">
        <Button disabled>Disabled</Button>
        <Button disabled variant="outline">
          Disabled
        </Button>
        <Button aria-disabled variant="secondary" className="aria-disabled:cursor-not-allowed aria-disabled:opacity-50">
          Not now
        </Button>
        <ButtonLink href="#there" variant="outline" size="sm">
          A link
        </ButtonLink>
      </div>
    </div>
  );
}
