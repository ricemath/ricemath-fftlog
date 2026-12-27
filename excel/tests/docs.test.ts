import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import test from "node:test";

const root = new URL("../../", import.meta.url).pathname;
const wasm = process.env.RICEMATH_FFTLOG_WASM;
assert.ok(wasm, "RICEMATH_FFTLOG_WASM is not set");

const doc = readFileSync(`${root}docs/excel.md`, "utf8");
const source = readFileSync(`${root}excel/examples/example.ts`, "utf8");

/** The text of the code block that follows `marker` (or the first `ts` block). */
function block(kind: string, after: string): string {
  const start = doc.indexOf(after);
  assert.ok(start >= 0, `docs/excel.md has no ${after}`);
  const open = doc.indexOf(`\`\`\`${kind}\n`, start);
  assert.ok(open >= 0, `no ${kind} block after ${after}`);
  const body = open + kind.length + 4;
  return doc.slice(body, doc.indexOf("\n```", body));
}

await test("the example output equals the block of the document", () => {
  const run = execFileSync(
    process.execPath,
    ["--experimental-strip-types", "--no-warnings", `${root}excel/examples/example.ts`, wasm],
    { encoding: "utf8" },
  );
  const want = block("text", "<!-- expected output of excel/examples/example.ts -->").split("\n");
  const got = run.replace(/\n$/, "").split("\n");
  assert.ok(got.length >= 7, "the example prints too few lines");
  for (let i = 0; i < Math.max(want.length, got.length); i += 1) {
    assert.equal(
      got[i],
      want[i],
      `line ${String(i + 1)} of the example output differs from docs/excel.md`,
    );
  }
  assert.ok(got.some((line) => line.includes("#NUM! (")));
  assert.ok(got.some((line) => line.includes("#VALUE! (")));
});

await test("the ts block equals the source", () => {
  assert.equal(block("ts", "The source:"), source.replace(/\n$/, ""));
});

await test("the document names every id of functions.json", () => {
  const json: unknown = JSON.parse(readFileSync(`${root}excel/generated/functions.json`, "utf8"));
  const list = (json as { functions: { id: string }[] }).functions;
  assert.ok(list.length > 0);
  for (const { id } of list) {
    assert.ok(doc.includes(`### \`FFTLOG.${id}\``), `docs/excel.md lacks ${id}`);
  }
});

await test("the document has its sections and no TODO", () => {
  for (const title of [
    "Install",
    "Build and sideload",
    "Functions",
    "Errors",
    "How it works",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(new RegExp(`^#{2,3} ${title}$`, "m").test(doc), `no section ${title}`);
  }
  assert.ok(doc.includes("Do these steps by hand"));
  assert.ok(!doc.includes("TODO"));
});
