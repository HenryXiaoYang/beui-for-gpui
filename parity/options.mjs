// The options of a component for its page: every public item of its module as rustdoc sees it, so that
// re-exports and methods that come from macros are there too. Used by pages.mjs.
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";

// A folder of its own, because the variable below has cargo build GPUI again.
const target = join(process.env.CARGO_TARGET_DIR ?? join(import.meta.dirname, "../target"), "docs-json");

/** Reads the library with rustdoc, whose JSON is unstable: hence the variable. */
export function readDocs(root) {
  const { status, stderr } = spawnSync(
    "cargo",
    ["rustdoc", "-q", "-p", "beui", "--features", "all", "--target-dir", target, "--", "-Z", "unstable-options", "--output-format", "json"],
    { cwd: root, env: { ...process.env, RUSTC_BOOTSTRAP: "1" }, encoding: "utf8" },
  );
  if (status !== 0) throw new Error(`rustdoc failed: ${stderr}`);
  const { index } = JSON.parse(readFileSync(join(target, "doc/beui.json"), "utf8"));
  const components = Object.values(index).find((item) => item.name === "components" && item.inner.module);
  const modules = new Map(components.inner.module.items.map((id) => [index[id].name, index[id]]));
  return { index, modules };
}

const last = (path) => path.split("::").at(-1);

function generics(args) {
  if (!args) return "";
  if (args.parenthesized) {
    const { inputs, output } = args.parenthesized;
    return `(${inputs.map(type).join(", ")})${output ? ` -> ${type(output)}` : ""}`;
  }
  const { args: list, constraints } = args.angle_bracketed ?? { args: [], constraints: [] };
  const parts = [
    ...list.map((arg) => (arg.type ? type(arg.type) : arg.lifetime ?? arg.const?.expr ?? "_")),
    ...constraints.map(({ name, binding }) => `${name}${binding.equality ? ` = ${type(binding.equality.type)}` : `: ${bounds(binding.constraint)}`}`),
  ];
  return parts.length ? `<${parts.join(", ")}>` : "";
}

const bounds = (list) =>
  list
    .filter((bound) => bound.trait_bound)
    .map(({ trait_bound: { trait, modifier } }) => `${modifier === "maybe" ? "?" : ""}${last(trait.path)}${generics(trait.args)}`)
    .join(" + ");

/** A type as it is written, without paths and lifetimes. */
function type(of) {
  const [kind, inner] = Object.entries(of)[0];
  switch (kind) {
    case "primitive":
      return inner === "unit" ? "()" : inner;
    case "generic":
      return inner;
    case "resolved_path":
      return last(inner.path) + generics(inner.args);
    case "borrowed_ref":
      return `&${inner.is_mutable ? "mut " : ""}${type(inner.type)}`;
    case "tuple":
      return `(${inner.map(type).join(", ")}${inner.length === 1 ? "," : ""})`;
    case "slice":
      return `[${type(inner)}]`;
    case "array":
      return `[${type(inner.type)}; ${inner.len}]`;
    case "impl_trait":
      return `impl ${bounds(inner)}`;
    case "dyn_trait":
      return `dyn ${inner.traits.map(({ trait }) => last(trait.path) + generics(trait.args)).join(" + ")}`;
    case "function_pointer":
      return `fn(${inner.sig.inputs.map(([, input]) => type(input)).join(", ")})${inner.sig.output ? ` -> ${type(inner.sig.output)}` : ""}`;
    case "qualified_path":
      return `${type(inner.self_type)}::${inner.name}`;
    default:
      throw new Error(`rustdoc has a kind of type that parity/options.mjs doesn't know: ${kind}`);
  }
}

/** Names from code without the links that only work in rustdoc. */
const prose = (docs) =>
  docs
    .replace(/\[(`[^`\]]+`|[^\]]+)\](?:\((?!https?:)[^)\s]+\)|\[[^\]]*\]|(?!\())/g, (all, words) => (words.startsWith("`") || all.includes("](") ? words : all))
    .replace(/<(https?:[^>]+)>/g, "$1");
const paragraph = (docs) => prose((docs ?? "").split("\n\n")[0].replaceAll("\n", " ").trim());
const said = (docs) => (docs ? `: ${paragraph(docs)}` : "");

function method(item, owner) {
  const { sig, generics: { params } } = item.inner.function;
  // `<E: IntoElement>` is read as part of the arguments that use it.
  const named = Object.fromEntries(params.filter(({ kind }) => kind.type && !kind.type.is_synthetic).map(({ name, kind }) => [name, bounds(kind.type.bounds)]));
  const [self, ...rest] = sig.inputs[0]?.[0] === "self" ? sig.inputs : [null, ...sig.inputs];
  const args = rest.map(([name, of]) => (self && rest.length === 1 ? type(of) : `${name}: ${type(of)}`)).join(", ");
  const where = Object.entries(named).filter(([, bound]) => bound).map(([name, bound]) => `${name}: ${bound}`).join(", ");
  const output = sig.output && !(sig.output.generic === "Self") && !(self && sig.output.resolved_path && last(sig.output.resolved_path.path) === owner) ? ` -> ${type(sig.output)}` : "";
  return `- \`${self ? "." : owner ? `${owner}::` : ""}${item.name}(${args})${output}${where ? ` where ${where}` : ""}\`${said(item.docs)}`;
}

/** What GPUI's traits add, in words. */
function traits(impls) {
  const has = new Set(impls.map(({ trait }) => last(trait.path)));
  const from = impls.filter(({ trait }) => last(trait.path) === "From").map(({ trait }) => `\`${type(trait.args.angle_bracketed.args[0].type)}\``);
  return [
    has.has("Styled") && has.has("ParentElement") ? "Takes GPUI's style methods and children." : has.has("Styled") ? "Takes GPUI's style methods." : has.has("ParentElement") && "Takes children.",
    from.length && `Made from ${from.join(", ")} with \`.into()\`.`,
  ].filter(Boolean).join(" ");
}

/**
 * Everything public in `module`, as Markdown. `format` is for examples, `shown` is the one that is on the
 * page already, and `elsewhere` links to another component.
 */
export function options({ index, modules }, module, { format, shown, elsewhere }) {
  const name = module.replace(/(^|_)(\w)/g, (_, __, letter) => letter.toUpperCase());
  const found = [];
  const collect = (from, path) => {
    for (const id of from.inner.module.items) {
      const item = index[id];
      const { use } = item.inner;
      const real = use ? index[use.id] : item;
      if (!real) throw new Error(`${module} exports ${use.source}, which rustdoc doesn't describe`);
      if (real.inner.module) collect(real, `${path}${real.name}::`);
      else found.push({ item: real, name: path + (use?.name ?? item.name) });
    }
  };
  collect(modules.get(module), "");

  // Parts of other components are described there.
  const borrowed = {};
  for (const entry of [...found]) {
    const [, from] = entry.item.span.filename.match(/src\/components\/(\w+)/) ?? [];
    if (from && from !== module) {
      const alias = entry.name === entry.item.name ? "" : ` (\`${entry.item.name}\` there)`;
      (borrowed[from] ??= []).push(`\`${entry.name}\`${alias}`);
      found.splice(found.indexOf(entry), 1);
    }
  }

  const impls = (item) => (Object.values(item.inner)[0].impls ?? []).map((id) => index[id].inner.impl);
  // `From<MenuItem> for MenuEntry` is listed with both, and belongs to the one it makes.
  const written = (item) => impls(item).filter((of) => of.trait && !of.is_synthetic && !of.blanket_impl && last(of.for.resolved_path?.path ?? "") === item.name);
  const takesSelf = (of) => of.inner.function?.sig.inputs[0]?.[0] === "self";
  const methods = (item) => {
    const all = impls(item).filter((of) => !of.trait).flatMap((of) => of.items.map((id) => index[id]));
    return [...all.filter((of) => !takesSelf(of)), ...all.filter(takesSelf)];
  };
  // Methods that a component passes on to a part say no more than which one they are.
  const passedOn = (docs) => {
    const [, owner, own] = docs?.match(/^See \[`(\w+)::(\w+)`\]\.$/) ?? [];
    const part = owner && found.find(({ name }) => name === owner);
    return part ? methods(part.item).find((of) => of.name === own).docs : docs;
  };
  const isElement = (item) => written(item).some(({ trait }) => last(trait.path) === "IntoElement");
  // What goes on the page first, then what goes in it, then what it is made of.
  const rank = ({ item, name: own }) =>
    own === name ? 0 : item.inner.struct && isElement(item) ? 1 : item.inner.function ? 3 : item.inner.enum ? 4 : item.inner.constant ? 6 : /Labels$/.test(own) ? 5 : 2;
  found.sort((a, b) => rank(a) - rank(b));

  const text = (docs) =>
    (docs ?? "")
      .split(/^(```[^]*?^```)$/m)
      .map((part) => {
        const [, info, body] = part.match(/^```([^\n]*)\n([^]*?)^```$/m) ?? [];
        if (body === undefined) return prose(part).trim();
        if (info && !/^(rust|no_run|compile_fail)/.test(info)) return part;
        const formatted = format(body);
        return formatted === shown ? "" : `\`\`\`rust\n${formatted}\n\`\`\``;
      })
      .filter(Boolean)
      .join("\n\n");

  const parts = found.map(({ item, name: own }) => {
    const [kind, inner] = Object.entries(item.inner)[0];
    if (kind === "function") return method({ ...item, name: own }, "");
    if (kind === "constant") return `- \`${own}: ${type(inner.type)}\`${said(item.docs)}`;
    if (kind === "type_alias") return `**\`${own}\`** is \`${type(inner.type)}\`${said(item.docs)}`;
    const rows = methods(item).map((of) => (of.inner.function ? method({ ...of, docs: passedOn(of.docs) }, own) : `- \`${own}::${of.name}\`${said(of.docs)}`));
    if (kind === "struct") {
      const fields = (inner.kind.plain?.fields ?? []).map((id) => index[id]);
      rows.unshift(...fields.map((field) => `- \`${field.name}: ${type(field.inner.struct_field)}\`${said(field.docs)}`));
    } else {
      const variants = inner.variants.map((id) => index[id]);
      const words = (variant) => {
        const of = variant.inner.variant.kind;
        const fields = of.tuple?.map((id) => type(index[id].inner.struct_field)).join(", ");
        const named = of.struct?.fields.map((id) => `${index[id].name}: ${type(index[id].inner.struct_field)}`).join(", ");
        return `\`${variant.name}${fields ? `(${fields})` : named ? ` { ${named} }` : ""}\`${variant.attrs.some(({ other }) => other?.includes("[default]")) ? " (default)" : ""}`;
      };
      if (variants.some(({ docs }) => docs)) rows.unshift(...variants.map((variant) => `- ${words(variant)}${said(variant.docs)}`));
      else rows.unshift(`- ${variants.map(words).join(", ")}`);
    }
    const about = [text(item.docs), traits(written(item))].filter(Boolean).join("\n\n");
    return `**\`${own}\`**${about ? ` ${about}` : ""}${rows.length ? `\n\n${rows.join("\n")}` : ""}`;
  });
  parts.push(...Object.entries(borrowed).map(([from, names]) => `Also ${names.join(", ")}: see ${elsewhere(from)}.`));
  // Lists of functions and constants run on without a gap.
  return parts.reduce((all, part) => all + (part.startsWith("- ") && all.split("\n").at(-1).startsWith("- ") ? "\n" : "\n\n") + part, "").trim();
}
