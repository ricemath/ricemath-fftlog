// Add-in tool: functions.json from the JSDoc, manifest check, and the build.
// Standard library only. Commands:
//   functions-json [--check] [--root <excel dir>]
//   check-manifest [--root <excel dir>]
//   build <out> [--root <excel dir>]
import { execFileSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const defaultRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const URL_PREFIX = "https://localhost:3000/";
const WASM_NAME = "ricemath_fftlog.wasm";

/** Files that `build` writes, as paths under the output folder. */
const BUILD_FILES = [
  "functions.html",
  "functions.json",
  "manifest.xml",
  "excel/src/register.js",
  WASM_NAME,
];

function fail(message) {
  console.error(`FAILED: ${message}`);
  process.exit(1);
}

/** Split a parameter list at the commas that are not inside brackets. */
function splitTop(text) {
  const parts = [];
  let depth = 0;
  let start = 0;
  for (let i = 0; i < text.length; i += 1) {
    const ch = text[i];
    if (ch === "(" || ch === "[" || ch === "<" || ch === "{") depth += 1;
    if (ch === ")" || ch === "]" || ch === ">" || ch === "}") depth -= 1;
    if (ch === "," && depth === 0) {
      parts.push(text.slice(start, i));
      start = i + 1;
    }
  }
  parts.push(text.slice(start));
  return parts.map((p) => p.trim()).filter((p) => p !== "");
}

function describeType(type) {
  const t = type.replace(/\s+/g, " ").trim();
  const matrix = t.includes("[][]");
  const text = t.includes("string");
  const number = /\bnumber\b/.test(t);
  let kind = "number";
  if (text && number) kind = "any";
  else if (text) kind = "string";
  return { type: kind, dimensionality: matrix ? "matrix" : "scalar" };
}

/** Parse the `@customfunction` blocks of the sources. */
function parseFunctions(root) {
  const dir = join(root, "src");
  const found = [];
  const names = readdirSync(dir)
    .filter((f) => f.endsWith(".ts"))
    .sort();
  for (const file of names) {
    const source = readFileSync(join(dir, file), "utf8");
    const pattern = /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\s*\(([\s\S]*?)\)\s*:\s*([^{]+?)\s*\{/g;
    for (const m of source.matchAll(pattern)) {
      const [, body, exported, signature, result] = m;
      const lines = body.split("\n").map((l) => l.replace(/^\s*\*\s?/, "").trim());
      const tags = lines.findIndex((l) => l.startsWith("@"));
      const head = (tags < 0 ? lines : lines.slice(0, tags)).filter((l) => l !== "");
      const tagLines = tags < 0 ? [] : lines.slice(tags);
      const idLine = tagLines.find((l) => l.startsWith("@customfunction"));
      if (idLine === undefined) continue;
      const id = idLine.slice("@customfunction".length).trim();
      if (id === "") fail(`${file}: ${exported} has an empty @customfunction`);
      if (head.join(" ").includes("Reserved ABI member")) continue;
      const description = head.join(" ");
      if (description === "") fail(`${id}: the block has no description`);
      const texts = new Map();
      for (const line of tagLines) {
        const pm = /^@param\s+(\w+)\s*(.*)$/.exec(line);
        if (pm) texts.set(pm[1], pm[2].trim());
      }
      const parameters = splitTop(signature).map((p) => {
        const pm = /^(\w+)\s*:\s*([\s\S]+)$/.exec(p);
        if (!pm) fail(`${id}: cannot read the parameter "${p}"`);
        const text = texts.get(pm[1]);
        if (text === undefined || text === "") fail(`${id}: @param ${pm[1]} has no text`);
        return { name: pm[1], description: text, ...describeType(pm[2]) };
      });
      found.push({
        id,
        name: id,
        description,
        parameters,
        result: describeType(result),
        exported,
      });
    }
  }
  const seen = new Set();
  for (const f of found) {
    if (seen.has(f.id)) fail(`${f.id}: the id is used twice`);
    seen.add(f.id);
  }
  return found;
}

function functionsJsonText(root) {
  const functions = parseFunctions(root).map(({ id, name, description, parameters, result }) => ({
    id,
    name,
    description,
    parameters: parameters.map((p) => ({
      name: p.name,
      description: p.description,
      type: p.type,
      dimensionality: p.dimensionality,
    })),
    result: { type: result.type, dimensionality: result.dimensionality },
  }));
  return `${JSON.stringify({ functions }, null, 2)}\n`;
}

function functionsJson(root, check) {
  const path = join(root, "generated", "functions.json");
  const text = functionsJsonText(root);
  if (!check) {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, text);
    console.log(`wrote ${path}`);
    return;
  }
  if (!existsSync(path)) fail(`${path} does not exist; run functions-json`);
  const have = readFileSync(path, "utf8").split("\n");
  const want = text.split("\n");
  const count = Math.max(have.length, want.length);
  for (let i = 0; i < count; i += 1) {
    if (have[i] === want[i]) continue;
    let name = "(none)";
    for (let j = Math.min(i, want.length - 1); j >= 0; j -= 1) {
      const idm = /^\s*"id": "([^"]+)"/.exec(want[j] ?? "");
      if (idm) {
        name = idm[1];
        break;
      }
    }
    fail(
      `functions.json differs at line ${i + 1} (function ${name}): ` +
        `have ${JSON.stringify(have[i])}, want ${JSON.stringify(want[i])}`,
    );
  }
  console.log(`functions.json matches the JSDoc (${parseFunctions(root).length} functions)`);
}

/** Check that the XML tags are balanced. Returns an error text or null. */
function wellFormed(xml) {
  const stack = [];
  const cleaned = xml.replace(/<!--[\s\S]*?-->/g, "").replace(/<\?[\s\S]*?\?>/g, "");
  for (const m of cleaned.matchAll(/<(\/?)([\w:.-]+)((?:[^>"']|"[^"]*"|'[^']*')*?)(\/?)>/g)) {
    const [, closing, tag, , selfClosing] = m;
    if (selfClosing) continue;
    if (!closing) {
      stack.push(tag);
    } else if (stack.pop() !== tag) {
      return `the tag </${tag}> has no matching start`;
    }
  }
  return stack.length === 0 ? null : `the tag <${stack.at(-1)}> is not closed`;
}

function checkManifest(root) {
  const path = join(root, "manifest.xml");
  if (!existsSync(path)) fail(`${path} does not exist`);
  const xml = readFileSync(path, "utf8");
  const bad = wellFormed(xml);
  if (bad) fail(`manifest.xml is not well formed: ${bad}`);
  const guid = /<Id>([^<]*)<\/Id>/.exec(xml)?.[1] ?? "";
  if (!/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(guid)) {
    fail(`manifest.xml: Id "${guid}" is not a GUID`);
  }
  const space = /<bt:String id="Functions\.Namespace" DefaultValue="([^"]*)"/.exec(xml)?.[1];
  if (space !== "FFTLOG") fail(`manifest.xml: namespace is "${space}", want "FFTLOG"`);
  const version = /<Version>([^<]*)<\/Version>/.exec(xml)?.[1];
  const pkg = JSON.parse(readFileSync(join(root, "package.json"), "utf8"));
  if (version !== `${pkg.version}.0`) {
    fail(`manifest.xml: Version "${version}" is not "${pkg.version}.0"`);
  }
  for (const m of xml.matchAll(/(?:DefaultValue|resid)="(https:\/\/[^"]*)"/g)) {
    const url = m[1];
    if (!url.startsWith(URL_PREFIX)) fail(`manifest.xml: URL ${url} is not under ${URL_PREFIX}`);
    const file = url.slice(URL_PREFIX.length);
    if (!BUILD_FILES.includes(file)) {
      fail(`manifest.xml: ${url} is not a file that the build writes`);
    }
  }
  console.log("manifest.xml is valid");
}

function copy(from, to) {
  mkdirSync(dirname(to), { recursive: true });
  copyFileSync(from, to);
}

function build(root, out) {
  const repo = resolve(root, "..");
  const dist = resolve(out);
  checkManifest(root);
  functionsJson(root, true);
  execFileSync(
    "tsc",
    [
      "-p",
      join(root, "tsconfig.json"),
      "--noEmit",
      "false",
      "--outDir",
      dist,
      "--rootDir",
      repo,
    ],
    { stdio: "inherit" },
  );
  copy(join(repo, "wasm", "js", "index.js"), join(dist, "wasm", "js", "index.js"));
  copy(join(root, "src", "functions.html"), join(dist, "functions.html"));
  copy(join(root, "generated", "functions.json"), join(dist, "functions.json"));
  copy(join(root, "manifest.xml"), join(dist, "manifest.xml"));
  const wasm = process.env.RICEMATH_FFTLOG_WASM ?? join(repo, "wasm", "js", WASM_NAME);
  if (existsSync(wasm)) {
    copy(wasm, join(dist, WASM_NAME));
  } else {
    console.log(`SKIPPED: ${WASM_NAME} is not built; the module is not copied`);
  }
  for (const file of BUILD_FILES) {
    if (file === WASM_NAME && !existsSync(wasm)) continue;
    if (!existsSync(join(dist, file))) fail(`the build did not write ${file}`);
  }
  console.log(`built ${dist}`);
}

const args = process.argv.slice(2);
const rootAt = args.indexOf("--root");
let root = defaultRoot;
if (rootAt >= 0) {
  root = resolve(args[rootAt + 1] ?? fail("--root needs a folder"));
  args.splice(rootAt, 2);
}
const [command, ...rest] = args;
if (command === "functions-json") {
  functionsJson(root, rest.includes("--check"));
} else if (command === "check-manifest") {
  checkManifest(root);
} else if (command === "build" && rest[0]) {
  build(root, rest[0]);
} else {
  fail("usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
}
