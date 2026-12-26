import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

// Where scenarios, images and pictures from the web are. film.mjs has its own.
export const root = process.env.PARITY_ROOT ?? join(import.meta.dirname, "..");

export function loadScenario(story) {
  const file = join(root, "scenarios", `${story}.json`);
  if (!existsSync(file)) throw new Error(`no scenario ${file}`);
  return { size: [640, 480], themes: ["light", "dark"], time: "2026-12-25T09:41:00Z", ...JSON.parse(readFileSync(file, "utf8")) };
}
