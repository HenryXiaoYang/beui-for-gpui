// Writes samples.txt, which holds what Shiki makes of some code, for the tests:
//   node crates/beui/src/shared/agent/code/samples.mjs [<language> <file>...]
// Each line of code is followed by its colors: where a part ends and its number in grammars.txt.
import { readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";

const here = import.meta.dirname;
const require = createRequire(join(here, "../../../../../../parity/upstream/package.json"));
const { createHighlighter } = await import(require.resolve("shiki"));
const themes = { light: "github-light-high-contrast", dark: "github-dark-high-contrast" };
const langs = ["bash", "diff", "json", "tsx", "typescript"];
const highlighter = await createHighlighter({ themes: Object.values(themes), langs });
const inks = readFileSync(join(here, "grammars.txt"), "utf8").split("\n")
  .filter((line) => line.startsWith("c\t")).map((line) => line.slice(2).toLowerCase());

const own = {
  bash: String.raw`#!/usr/bin/env bash
bun test tests/a11y.test.tsx
set -euo pipefail
export NAME="beui $VERSION" COUNT=3
if [[ -f "$file" && $# -gt 0 ]]; then
  echo 'plain' "sub $(git rev-parse --short HEAD | tr -d '\n')" >&2
elif test -z "${"${"}1:-none}"; then
  for f in *.ts; do cat "$f" | grep -E '^a|b$' > /dev/null; done
fi

greet() { local who=$1; printf "%s\n" "$who"; return 0; }
cat <<EOF
Hello $NAME
EOF
echo done && exit 1 # the end
✓ 12 tests passed in 1.4s
error: Cannot find module './missing'`,
  diff: `diff --git a/src/a.ts b/src/a.ts
index 83db48f..bf269f4 100644
--- a/src/a.ts
+++ b/src/a.ts
@@ -1,3 +1,4 @@ function main() {
 const a = 1;
-const b = 2;
+const b = 3;
! changed`,
  json: `{
  "name": "beui",
  "count": -12.5e3,
  "ok": true, "none": null,
  "list": ["a\\n\\u00e9", 1, { "deep": false }],
  bad
}`,
  typescript: `import { type Task, execute as run } from "./task";
export async function runTask() {
  return execute(task);
  const result = await execute(task);
  return normalize(result);
}

/** Says what a {@link Task} is. @param id the task */
export interface Props<T extends object = {}> extends Base { readonly id?: string; run(task: T): Promise<void>; [key: string]: unknown }
type Status = "idle" | "running" | keyof typeof STATES; // a comment
const MAX_COUNT = 1_000, pattern = /^[a-z\\d]+\\s*(?<name>x)$/gi;
@decorated()
export default class Runner<T> extends Base<T> implements Runs {
  private static count = 0x1f;
  constructor(public name: string, readonly items: Array<number> = []) { super(name); }
  get size(): number { return this.items.length ?? 0; }
  #hidden = (a: number, { b, ...rest }: Options): a is 1 => a > 1 ? b[0] : rest!.value as any;
}
enum Color { Red = 1, Green }
const text = \`Hello \${user.name.toUpperCase()} and \${1 + 2}\`;
for (const [key, value] of Object.entries(map)) { if (!value) continue; else delete map[key]; }
try { throw new Error('no' + "\\n"); } catch (error) { console.error(error instanceof Error); } finally { }
switch (kind) { case "a": break; default: yield* other(); }
const object = { method() {}, "quoted": 1, [computed]: undefined, shorthand, arrow: async x => await x };
a = b <c> (d); let y = <any>x; label: while (true) { y ||= x?.z ** 2; }
declare module "x" { export = y; }`,
  tsx: `"use client";
export function Card({ title, children }: { title: string; children?: ReactNode }) {
  const [open, setOpen] = useState<boolean>(false);
  return (
    <Panel.Root className={cn("p-4", open && "open")} onClick={() => setOpen(!open)} {...props} data-id='x'>
      {/* a comment */}
      <h2>{title} &amp; more</h2> text here
      {items.map((item) => <li key={item.id}>{item.name}</li>)}
      <>{children ?? <input disabled />}</>
    </Panel.Root>
  );
}
const generic = <T,>(value: T) => value;`,
};

const args = process.argv.slice(2);
const samples = args.length ? args.slice(1).map((file) => [args[0], readFileSync(file, "utf8")]) : Object.entries(own);
const out = [];
for (const [lang, code] of samples) {
  out.push(`@ ${lang} ${code.split("\n").length}`);
  const lines = highlighter.codeToTokensWithThemes(code, { lang, themes });
  code.split(/\r?\n/).forEach((text, i) => {
    let end = 0;
    const parts = [];
    for (const token of lines[i]) {
      end += [...token.content].length;
      const ink = inks.indexOf(`${token.variants.light.color}\t${token.variants.dark.color}`.toLowerCase());
      if (parts.at(-1)?.[1] === ink) parts.at(-1)[0] = end;
      else parts.push([end, ink]);
    }
    out.push(text, parts.map((part) => part.join(" ")).join(","));
  });
}
if (args.length) process.stdout.write(`${out.join("\n")}\n`);
else writeFileSync(join(here, "samples.txt"), `${out.join("\n")}\n`);
