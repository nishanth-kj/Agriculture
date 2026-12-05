// Checks the translation files against the code:
//   * every t("key") used in app/, components/ and context/ exists in messages/en.json;
//   * every other messages/<lang>.json has the exact same keys as en.json, and keeps the same {placeholders}.
// Usage: node scripts/check-messages.mjs   (exit code 1 on any problem)
import fs from "node:fs";
import path from "node:path";

const root = path.resolve(path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, "$1")), "..");
const read = (f) => JSON.parse(fs.readFileSync(path.join(root, "messages", f), "utf8"));
const flatten = (obj, prefix = "") =>
  Object.entries(obj).flatMap(([k, v]) =>
    v && typeof v === "object" ? flatten(v, `${prefix}${k}.`) : [[`${prefix}${k}`, String(v)]],
  );

const en = new Map(flatten(read("en.json")));
const problems = [];

// 1. Keys used in code. Static keys are checked exactly; template keys (`a.${x}`) by prefix.
const files = [];
const walk = (dir) => {
  for (const e of fs.readdirSync(path.join(root, dir), { withFileTypes: true })) {
    const rel = path.join(dir, e.name);
    if (e.isDirectory()) walk(rel);
    else if (/\.tsx?$/.test(e.name)) files.push(rel);
  }
};
["app", "components", "context"].forEach((d) => fs.existsSync(path.join(root, d)) && walk(d));

for (const file of files) {
  const src = fs.readFileSync(path.join(root, file), "utf8");
  const translators = new Map();
  for (const m of src.matchAll(/const (\w+) = (?:await )?(?:useTranslations|getTranslations)\(\s*(?:\{[^}]*namespace:\s*)?["'`](\w+)["'`]/g)) {
    translators.set(m[1], m[2]);
  }
  for (const [fn, ns] of translators) {
    const re = new RegExp(`\\b${fn}(?:\\.rich|\\.raw)?\\(\\s*([\"'\`])([^\"'\`]+)\\1`, "g");
    for (const m of src.matchAll(re)) {
      const key = `${ns}.${m[2]}`;
      if (m[1] === "`" && key.includes("${")) {
        const prefix = key.slice(0, key.indexOf("${"));
        if (![...en.keys()].some((k) => k.startsWith(prefix))) problems.push(`${file}: no keys under ${prefix}*`);
      } else if (!en.has(key)) {
        problems.push(`${file}: missing key ${key}`);
      }
    }
  }
}

// 2. Other languages mirror en.json.
const placeholders = (s) => [...s.matchAll(/\{(\w+)/g)].map((m) => m[1]).sort().join(",");
const langs = fs
  .readdirSync(path.join(root, "messages"))
  .filter((f) => f.endsWith(".json") && f !== "en.json")
  .map((f) => f.replace(/\.json$/, ""))
  .sort();
for (const lang of langs) {
  const other = new Map(flatten(read(`${lang}.json`)));
  for (const [k, v] of en) {
    if (!other.has(k)) problems.push(`${lang}.json: missing ${k}`);
    else if (placeholders(other.get(k)) !== placeholders(v)) problems.push(`${lang}.json: placeholders differ in ${k}`);
  }
  for (const k of other.keys()) if (!en.has(k)) problems.push(`${lang}.json: extra ${k}`);
}

// 3. Every message parses (catches unescaped braces etc. before the build does). Literal
//    braces must be quoted, e.g. '{ status }'.
const { IntlMessageFormat } = await import("intl-messageformat");
for (const lang of ["en", ...langs]) {
  for (const [k, v] of flatten(read(`${lang}.json`))) {
    try {
      new IntlMessageFormat(v, lang, undefined, { ignoreTag: false });
    } catch (e) {
      problems.push(`${lang}.json: ${k} does not parse (${e.message})`);
    }
  }
}

// 4. Every locale in i18n/routing.ts has a messages file, and vice versa.
const routingSrc = fs.readFileSync(path.join(root, "i18n", "routing.ts"), "utf8");
const routed = [...(routingSrc.match(/locales:\s*\[([\s\S]*?)\]/)?.[1] ?? "").matchAll(/"([a-z-]+)"/g)].map((m) => m[1]);
for (const l of routed) if (l !== "en" && !langs.includes(l)) problems.push(`i18n/routing.ts: ${l} has no messages/${l}.json`);
for (const l of langs) if (!routed.includes(l)) problems.push(`messages/${l}.json: ${l} is not in i18n/routing.ts`);

if (problems.length) {
  console.error(problems.join("\n"));
  process.exit(1);
}
console.log(`messages ok: ${en.size} keys in en and ${langs.length} translations (${langs.join(", ")}); every key used in code exists`);
