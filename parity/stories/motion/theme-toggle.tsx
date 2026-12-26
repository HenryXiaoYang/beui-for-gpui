// The preview inside the site's theme provider. Without one the button has no theme to change.
import { ThemeProvider } from "@/components/app/chrome/theme-provider";
import { ThemeTogglePreview } from "@/components/previews/motion/theme-toggle.preview";

const theme = new URLSearchParams(location.search).get("theme") ?? "light";

export default function Story() {
  return (
    <ThemeProvider defaultTheme={theme} enableSystem={false}>
      <ThemeTogglePreview />
    </ThemeProvider>
  );
}
