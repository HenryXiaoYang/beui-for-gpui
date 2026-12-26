// Checks the documentation:  node parity/check-docs.mjs
// Every relative link and anchor in a Markdown file leads somewhere, and every public function in a
// component's source is on its page. That goes by the source text and not by rustdoc, so that it also
// finds what pages.mjs missed.
import { execFileSync } from "node:child_process";
import { existsSync, globSync, readFileSync, statSync } from "node:fs";
import { dirname, join, relative } from "node:path";

const root = join(import.meta.dirname, "..");
const read = (path) => readFileSync(join(root, path), "utf8");
const wrong = [];

const files = execFileSync("git", ["ls-files", "--cached", "--others", "--exclude-standard", "*.md"], { cwd: root, encoding: "utf8" })
  .trim().split("\n").filter((file) => existsSync(join(root, file)));
const withoutCode = (text) => text.replace(/^```[^]*?^```$/gm, "").replace(/`[^`\n]*`/g, (code) => code.replace(/[[\]()]/g, " "));
const anchors = (file) => {
  const seen = new Map();
  return new Set([...withoutCode(read(file)).matchAll(/^#+ (.+)$/gm)].map(([, title]) => {
    const slug = title.toLowerCase().replace(/[^\p{L}\p{N}_ -]/gu, "").trim().replaceAll(" ", "-");
    const count = seen.get(slug) ?? 0;
    seen.set(slug, count + 1);
    return count ? `${slug}-${count}` : slug;
  }));
};
let links = 0;
const own = "https://github.com/HenryXiaoYang/beui-for-gpui/blob/HEAD/";
const check = (from, base, link) => {
  if (!link.startsWith(own) && /^[a-z]+:/.test(link)) return;
  links++;
  const [path, anchor] = (link.startsWith(own) ? link.slice(own.length) : link).split("#");
  const target = !path ? from : link.startsWith(own) ? path : relative(root, join(root, base, path));
  if (!existsSync(join(root, target))) wrong.push(`${from}: no file ${link}`);
  else if (anchor && statSync(join(root, target)).isFile() && !anchors(target).has(anchor)) wrong.push(`${from}: no heading ${link}`);
};
for (const file of files) for (const [, link] of withoutCode(read(file)).matchAll(/\]\(([^)\s]+)\)/g)) check(file, dirname(file), link);
for (const file of globSync("crates/*/src/**/*.rs", { cwd: root })) for (const [link] of read(file).matchAll(/https:\/\/github\.com\/HenryXiaoYang\/[^)>\s]+/g)) check(file, "", link);

let methods = 0;
const { units } = JSON.parse(read("docs/catalog.json"));
const folder = "crates/beui/src/components";
for (const { module, name, category } of units) {
  const page = read(`docs/components/${category}.md`).split(/^## /m).find((part) => part.startsWith(`${name}\n`));
  if (!page?.includes("<details>")) { wrong.push(`${module} has no options`); continue; }
  const main = read(`${folder}/${module}.rs`);
  // What an app can name: what the module declares or exports itself.
  const exported = new Set([...main.matchAll(/^pub use [^;]+;/gm)].flatMap(([use]) => use.match(/\w+/g)));
  for (const [, type] of main.matchAll(/^ *pub (?:struct|enum) (\$?\w+)/gm)) exported.add(type);
  for (const file of [`${module}.rs`, ...globSync(`${module}/**/*.rs`, { cwd: join(root, folder) })]) {
    let owner = "";
    for (const [i, line] of read(`${folder}/${file}`).split("\n").entries()) {
      const type = line.match(/^\s*impl(?:<.*?>)?\s+(?:.*\bfor\s+)?(\$?\w+)/)?.[1];
      if (type) owner = type;
      const method = line.match(/^\s+pub (?:const )?fn (\w+)/)?.[1];
      // A macro's `$name` stands for a type that it exports.
      if (!method || !(owner.startsWith("$") || exported.has(owner))) continue;
      methods++;
      if (!new RegExp(`(\\.|::)${method}\\(`).test(page)) wrong.push(`${folder}/${file}:${i + 1}: ${owner}::${method} is not on the page of ${name}`);
    }
  }
}

console.log(`${files.length} files, ${links} links, ${methods} methods of ${units.length} components`);
if (wrong.length) {
  console.log(wrong.join("\n"));
  process.exit(1);
}
