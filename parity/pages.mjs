// Writes the comparison into README.md, and docs/components: a page for each category and an index.
//   node parity/pages.mjs
// The clips come from film.mjs, the options and examples from the documentation in the source, and
// what a component is for from docs/purposes.json. Fails if a component lacks one of them, or if a page
// gets too big. The clips themselves are on the branch "media", so that installing the library doesn't
// download them: parity/publish.sh. To get them without filming:
//   git fetch origin media && mkdir -p parity/film/media && git archive origin/media | tar -x -C parity/film/media
import { spawnSync } from "node:child_process";
import { existsSync, globSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { options, readDocs } from "./options.mjs";

const root = join(import.meta.dirname, "..");
const source = join(root, "crates/beui/src/components");
const media = join(import.meta.dirname, "film/media");
const url = "https://raw.githubusercontent.com/HenryXiaoYang/beui-for-gpui/media";
const SHOWCASE = ["dynamic-island", "tabs", "drawer", "line-chart", "prompt-input", "bookshelf"];
// `text` is what GitHub still shows as a page.
const LIMIT = { readme: 2_000_000, page: 1_000_000, text: 500_000 };
const TITLES = { motion: "Motion", "micro-interactions": "Micro interactions", blocks: "Blocks", agents: "Agents and chat", charts: "Charts", casino: "Casino", sounds: "Sounds" };

const { units } = JSON.parse(readFileSync(join(root, "docs/catalog.json"), "utf8"));
const missing = units.filter((unit) => !existsSync(join(media, unit.category, `${unit.slug}.json`)));
if (missing.length) throw new Error(`no clip of ${missing.map((unit) => unit.slug).join(", ")}`);
const purposes = Object.entries(JSON.parse(readFileSync(join(root, "docs/purposes.json"), "utf8")));
for (const unit of units) {
  const [group, more] = purposes.filter(([, of]) => unit.slug in of);
  if (!group || more) throw new Error(`docs/purposes.json needs ${unit.slug} once`);
  unit.purpose = group[1][unit.slug];
  unit.clip = JSON.parse(readFileSync(join(media, unit.category, `${unit.slug}.json`), "utf8"));
  unit.differences = JSON.parse(readFileSync(join(root, "parity/clips", `${unit.slug}.json`), "utf8")).differences;
}

// An example from the documentation, which `cargo test` compiles. Lines that are hidden there with
// "# " are shown here, so that nothing is missing.
const formatted = new Map();
function format(code) {
  if (formatted.has(code)) return formatted.get(code);
  const { status, stdout, stderr } = spawnSync("rustfmt", ["--edition", "2024"], { input: `fn main() {\n${code.replace(/^# ?(?!\[)/gm, "")}\n}`, encoding: "utf8" });
  if (status !== 0) throw new Error(`an example can't be formatted: ${stderr}\n${code}`);
  const shown = stdout.trim().split("\n").slice(1, -1).map((line) => line.replace(/^ {4}/, "")).join("\n");
  formatted.set(code, shown);
  return shown;
}

// The first example in a component's documentation.
function example({ module, slug }) {
  const files = [`${module}.rs`, ...globSync(`${module}/**/*.rs`, { cwd: source }).sort()];
  for (const file of files) {
    const docs = readFileSync(join(source, file), "utf8").split("\n").map((line) => line.match(/^\s*\/\/[/!] ?(.*)/)?.[1] ?? "").join("\n");
    const [, code] = docs.match(/^```(?:no_run)?\n([^]*?)^```$/m) ?? [];
    if (code) return format(code);
  }
  throw new Error(`no example in the documentation of ${slug}`);
}

const anchor = ({ name }) => name.toLowerCase().replace(/[^\w -]/g, "").replaceAll(" ", "-");
const docs = readDocs(root);
const elsewhere = (module) => {
  const unit = units.find((unit) => unit.module === module);
  return `[${unit.name}](${unit.category}.md#${anchor(unit)})`;
};
const apart = ({ clip }) => `difference ${clip.median.toFixed(2)}, at worst ${clip.worst.toFixed(2)}`;
const size = (bytes) => `${(bytes / 1e6).toFixed(1)} MB`;
const sum = (of, what) => of.reduce((sum, unit) => sum + unit.clip[what], 0);
const check = (name, bytes, limit) => {
  if (bytes > limit) throw new Error(`${name} loads ${size(bytes)} of pictures, ${size(limit)} allowed`);
  console.log(`${name.padEnd(20)} ${size(bytes)}`);
};
const table = (header, rows) => [header, header.map(() => "---"), ...rows].map((row) => `| ${row.join(" | ")} |`).join("\n");

const categories = Object.keys(TITLES).map((key) => ({ key, units: units.filter((unit) => unit.category === key).sort((a, b) => a.name.localeCompare(b.name)) }));
if (categories.flatMap(({ units }) => units).length !== units.length) throw new Error("a category has no page");
mkdirSync(join(root, "docs/components"), { recursive: true });
for (const { key, units } of categories) {
  const others = categories.map((other) => (other.key === key ? `**${TITLES[key]}**` : `[${TITLES[other.key]}](${other.key}.md)`)).join(" · ");
  const parts = units.map((unit) => [
    `## ${unit.name}`,
    unit.purpose,
    `[<img src="${url}/${key}/${unit.slug}.still.webp" width="640" alt="${unit.name}, this library on the left and beUI in Chrome on the right">](${url}/${key}/${unit.slug}.webp)`,
    `[Play](${url}/${key}/${unit.slug}.webp) · \`beui::${unit.module}\` · feature \`${unit.slug}\` · ${apart(unit)}`,
    `\`\`\`rust\n${example(unit)}\n\`\`\``,
    ...(unit.differences ?? []).map((difference) => `> ${difference}`),
    `<details><summary>All options</summary>\n\n${options(docs, unit.module, { format, shown: example(unit), elsewhere })}\n\n</details>`,
  ].join("\n\n"));
  const page = `<!-- Written by parity/pages.mjs -->
# ${TITLES[key]}

${others} · [All components by purpose](README.md)

This library is on the left, beUI in Chrome on the right. Click a picture to play it. The numbers are
[explained here](../../README.md#how-close-it-is).

"All options" has everything public in the component's module. Methods return the component unless
something else is written. The [guide](../GUIDE.md) says how to use a value or a handler from your view.

${parts.join("\n\n")}
`;
  if (page.length > LIMIT.text) throw new Error(`${key}.md has ${page.length} characters, ${LIMIT.text} allowed`);
  writeFileSync(join(root, "docs/components", `${key}.md`), page);
  check(key, sum(units, "still"), LIMIT.page);
}

const index = purposes.map(([group, of]) => {
  const rows = Object.keys(of).map((slug) => units.find((unit) => unit.slug === slug));
  return `## ${group}\n\n${table(["Component", "What it is", "Module", "Feature"], rows.map((unit) => [`[${unit.name}](${unit.category}.md#${anchor(unit)})`, unit.purpose, `\`${unit.module}\``, `\`${unit.slug}\``]))}`;
});
writeFileSync(join(root, "docs/components/README.md"), `<!-- Written by parity/pages.mjs from docs/purposes.json -->
# All ${units.length} components

By what they are for. A link goes to the component's picture, example and options. The module is in
\`beui::\`, and the feature is what \`Cargo.toml\` calls it.

${index.join("\n\n")}
`);

const shown = SHOWCASE.map((slug) => units.find((unit) => unit.slug === slug));
const worst = units.toSorted((a, b) => b.clip.worst - a.clip.worst).slice(0, 5);
const medians = units.map(({ clip }) => clip.median).sort((a, b) => a - b);
const within = (limit) => units.filter(({ clip }) => clip.worst <= limit).length;
const section = `${shown.map((unit) => `**${unit.name}** (${apart(unit)})

<img src="${url}/${unit.category}/${unit.slug}.webp" width="640" alt="${unit.name}, this library on the left and beUI in Chrome on the right">`).join("\n\n")}

All ${units.length} components, [by what they are for](docs/components/README.md) or by page:

${table(["Page", "Components"], categories.map(({ key, units }) => [`[${TITLES[key]}](docs/components/${key}.md)`, units.length]))}

### How close it is

Both sides play the same clicks, drags and keys on a clock that moves in steps of 16 ms, and are
photographed every 32 ms. The numbers are the difference between the two pictures before they are
compressed, averaged over all pixels, on a scale from 0 to 255. The first is a typical moment of the clip, the
second its worst.

The typical difference of the middle component is ${medians[medians.length >> 1].toFixed(2)}. In ${within(1)} of ${units.length} clips even the worst
moment stays within 1. These are furthest apart:

${table(["Component", "Typical", "Worst"], worst.map((unit) => [`[${unit.name}](docs/components/${unit.category}.md#${anchor(unit)})`, unit.clip.median.toFixed(2), unit.clip.worst.toFixed(2)]))}`;
const file = join(root, "README.md");
const [before, after] = ["<!-- clips -->", "<!-- /clips -->"].map((mark) => {
  const readme = readFileSync(file, "utf8");
  if (readme.split(mark).length !== 2) throw new Error(`README.md needs one ${mark}`);
  return mark === "<!-- clips -->" ? readme.split(mark)[0] + mark : mark + readme.split(mark)[1];
});
writeFileSync(file, `${before}\n${section}\n${after}`);
check("README.md", sum(shown, "bytes"), LIMIT.readme);
