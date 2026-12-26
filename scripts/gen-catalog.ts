// Derives this library's structure from beUI's own registry, so that no list is kept by hand:
// Cargo features, module declarations, the gallery's story table, and docs/catalog.json. Creates
// a stub for every component and story that has no file yet and never touches one that has.
// usage: bun scripts/gen-catalog.ts   (after parity/setup.sh)
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";

const root = resolve(import.meta.dir, "..");
const upstream = join(root, "parity/upstream");
const { registry } = await import(join(upstream, "lib/registry.ts"));

type Story = { key: string; name: string; file: string };
type Unit = { slug: string; module: string; category: string; name: string; description: string; files: string[]; lines: number; stories: Story[]; uses: string[] };

const snake = (s: string) => s.replace(/-/g, "_");
const exists = (path: string) => existsSync(join(upstream, path)) && statSync(join(upstream, path)).isFile();
const units: Unit[] = [];
for (const category of registry) {
  // The sounds are one engine with a small recipe per sound, so they port as one unit.
  if (category.slug === "sounds") {
    const files = category.components.flatMap((c: any) => [c.file, ...(c.extraFiles ?? [])]);
    units.push({
      slug: "sounds", module: "sounds", category: "sounds", name: category.name, description: category.description,
      files: [...new Set<string>(files)], lines: 0, uses: [],
      stories: [{ key: "sounds/sound-kit", name: "Sound Kit", file: "components/previews/sounds/sound-kit.preview.tsx" }],
    });
    continue;
  }
  for (const c of category.components) {
    const examples = c.examples ?? [];
    const files = [c.file, ...(c.extraFiles ?? []), ...examples.map((e: any) => e.file)];
    const own = [...new Set<string>(files)].filter((f) => f.startsWith("components/") && exists(f));
    const stories: Story[] = examples.length
      ? examples.map((e: any) => ({ key: e.previewKey, name: e.name, file: e.previewFile }))
      : [{ key: `${category.slug}/${c.slug}`, name: c.name, file: "" }];
    units.push({ slug: c.slug, module: snake(c.slug), category: category.slug, name: c.name, description: c.description, files: own, lines: 0, stories, uses: [] });
  }
}

// Previews without an example are found through the previews index.
const index = readFileSync(join(upstream, "components/previews/index.tsx"), "utf8");
const previewFiles = new Map([...index.matchAll(/"([a-z-]+\/[a-z0-9-]+)": dynamic\(\(\) =>\s*import\("\.\/([^"]+)"\)/g)].map((m) => [m[1], `components/previews/${m[2]}.tsx`]));
for (const unit of units)
  unit.stories = unit.stories
    .filter((s, i, all) => all.findIndex((o) => o.key === s.key) === i)
    .map((s) => ({ ...s, file: previewFiles.get(s.key) ?? s.file }));
for (const unit of units) for (const story of unit.stories) if (!exists(story.file)) console.warn(`no preview for ${story.key}`);

// Who owns a file: the unit it is the main file of, or else the first that ships it.
const owner = new Map<string, string>();
for (const unit of units) if (!owner.has(unit.files[0])) owner.set(unit.files[0], unit.slug);
for (const unit of units) for (const file of unit.files) if (!owner.has(file)) owner.set(file, unit.slug);
function imports(file: string): string[] {
  const source = readFileSync(join(upstream, file), "utf8");
  return [...source.matchAll(/(?:from|import\()\s*"([@.][^"]+)"/g)].flatMap(([, path]) => {
    const base = path.startsWith("@/") ? path.slice(2) : relative(upstream, resolve(upstream, dirname(file), path));
    return [`${base}.tsx`, `${base}.ts`, `${base}/index.tsx`, `${base}/index.ts`].filter(exists).slice(0, 1);
  });
}
// Helpers that everything uses, or that this library's core stands in for.
const core = /^lib\/(utils|ease|i18n|layers|touch|presence-gate|focusable|merge-refs|scroll-lock|dev-warn|audio-context|sound)\.tsx?$|^lib\/hooks\/|^lib\/sounds\//;
const sharedBy = new Map<string, Set<string>>();
for (const unit of units) {
  const uses = new Set<string>();
  // The registry also lists files of other components that a component ships with.
  const files = unit.files.filter((file) => owner.get(file) === unit.slug);
  for (const file of unit.files) if (owner.get(file) !== unit.slug) uses.add(owner.get(file)!);
  for (const file of files) {
    if (!exists(file)) continue;
    for (const dep of imports(file)) {
      if (files.includes(dep)) continue;
      const by = owner.get(dep);
      if (by && by !== unit.slug) uses.add(by);
      else if (dep.startsWith("lib/hooks/")) {
        for (const inner of imports(dep)) if (inner.startsWith("lib/sounds/")) uses.add("sounds");
      }
      else if (!core.test(dep)) {
        files.push(dep);
        if (!by) (sharedBy.get(dep) ?? sharedBy.set(dep, new Set()).get(dep)!).add(unit.slug);
      }
    }
  }
  unit.files = files;
  unit.lines = files.reduce((n, f) => n + readFileSync(join(upstream, f), "utf8").split("\n").length, 0);
  // The port keeps beUI's magnetic wrapper with the button that uses it.
  if (unit.slug === "not-found") uses.add("button");
  // And its tooltip's surface with the tooltip.
  if (unit.slug === "line-chart") uses.add("tooltip");
  unit.uses = [...uses].sort();
}
// Files more than one unit needs, which live once in crates/beui/src/shared/.
const shared = Object.fromEntries([...sharedBy].filter(([, by]) => by.size > 1).map(([file, by]) => [file, [...by]]));
const storyUses = (unit: Unit, story: Story) => {
  // Previews build on each other.
  const files = exists(story.file) ? [story.file] : [];
  for (const file of files) files.push(...imports(file).filter((f) => f.startsWith("components/previews/") && !files.includes(f)));
  return [...new Set(files.flatMap(imports).map((f) => owner.get(f)).filter((s) => s && s !== unit.slug))] as string[];
};

const write = (path: string, text: string) => {
  // Through stdin, because rustfmt on a file also formats the modules it declares.
  if (path.endsWith(".rs")) text = Bun.spawnSync(["rustfmt", "--edition", "2024"], { stdin: Buffer.from(text) }).stdout.toString() || text;
  mkdirSync(dirname(path), { recursive: true });
  if (!existsSync(path) || readFileSync(path, "utf8") !== text) writeFileSync(path, text);
};
const banner = "// @generated by scripts/gen-catalog.ts. Do not edit.\n";

function features(manifest: string, lines: string[]) {
  const path = join(root, manifest);
  const text = readFileSync(path, "utf8");
  const [open, close] = ["# BEGIN GENERATED FEATURES (scripts/gen-catalog.ts)", "# END GENERATED FEATURES"];
  const [before, rest] = text.split(open);
  write(path, `${before}${open}\n${lines.join("\n")}\n${close}${rest.split(close)[1]}`);
}
const list = (items: string[]) => `[${items.map((i) => `"${i}"`).join(", ")}]`;
features("crates/beui/Cargo.toml", [`all = ${list(units.map((u) => u.slug))}`, ...units.map((u) => `${u.slug} = ${list(u.uses)}`)]);
features("crates/gallery/Cargo.toml", [
  `all = ${list(units.map((u) => u.slug))}`,
  ...units.map((u) => `${u.slug} = ${list([...new Set([`beui/${u.slug}`, ...u.stories.flatMap((s) => storyUses(u, s)).map((s) => `beui/${s}`)])])}`),
]);

const gated = units.map((u) => `#[cfg(feature = "${u.slug}")]\npub mod ${u.module};`);
write(join(root, "crates/beui/src/components.rs"), `${banner}\n${gated.join("\n")}\n`);
const moduleOf = (key: string) => snake(key.split("/")[1]);
const table = units.flatMap((u) => u.stories.map((s) => `#[cfg(feature = "${u.slug}")]
    Story { key: "${s.key}", unit: "${u.slug}", category: "${u.category}", name: ${JSON.stringify(s.name)}, render: ${moduleOf(s.key)}::story },`));
write(join(root, "crates/gallery/src/stories.rs"), `${banner}
use crate::Story;

${units.flatMap((u) => u.stories.map((s) => `#[cfg(feature = "${u.slug}")]\nmod ${moduleOf(s.key)};`)).join("\n")}

pub const STORIES: &[Story] = &[
    ${table.join("\n    ")}
];
`);
// Shared helpers are compiled only for the components that use them, so that one being written
// doesn't break the others.
// Named units use them here though beUI's own files don't import them.
const homes: [string, RegExp, ...string[]][] = [
  ["agent", /^components\/agents\/[a-z-]+\.tsx$/, "message-scroller"],
  ["casino", /casino\/|game-sounds/],
  ["listbox", /motion\/combobox\//],
  ["menu", /motion\/menu\//],
  // beUI repeats these parts in each button.
  ["pill", /^$/, "back-to-top", "bookmark-button", "clap-button", "copy-button", "delete-button", "download-button", "follow-button", "lock-toggle", "mute-toggle", "pin-button", "poll-vote", "refresh-button", "resend-button", "send-button"],
  ["rows", /^$/, "avatar-group", "file-upload"],
  ["shimmer", /text-shimmer/],
  ["tick", /tick-sound/],
  ["xy", /charts\/xy\//, "bump-chart", "composition-chart", "donut-chart", "funnel-chart", "heat-calendar", "liquidity-heatmap", "order-book", "price-target-fan", "returns-calendar"],
];
write(join(root, "crates/beui/src/shared.rs"), `${banner}//! Parts that several components are made of. Not public.

// Each component uses only some of this.
#![cfg_attr(not(feature = "all"), allow(dead_code, unused_imports, unused_macros))]

${homes.map(([home, files, ...more]) => {
  const users = [...new Set([...more, ...Object.entries(shared).filter(([f]) => files.test(f)).flatMap(([, by]) => by)])].sort();
  return `#[cfg(any(${users.map((u) => `feature = "${u}"`).join(", ")}))]\npub(crate) mod ${home};`;
}).join("\n")}
`);
let stubs = 0;
for (const unit of units) {
  const file = join(root, `crates/beui/src/components/${unit.module}.rs`);
  if (!existsSync(file)) { write(file, `//! ${unit.name}. Not ported yet.\n`); stubs++; }
  for (const story of unit.stories) {
    const path = join(root, `crates/gallery/src/stories/${moduleOf(story.key)}.rs`);
    if (!existsSync(path))
      write(path, `use gpui::{AnyElement, App, Window};\n\npub fn story(_: &mut Window, _: &mut App) -> AnyElement {\n    crate::not_ported("${story.key}")\n}\n`);
  }
}
write(join(root, "docs/catalog.json"), `${JSON.stringify({ units, shared }, null, 1)}\n`);
console.log(`${units.length} units, ${units.reduce((n, u) => n + u.stories.length, 0)} stories, ${stubs} new stubs`);
