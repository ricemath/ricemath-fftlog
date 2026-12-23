import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

const excel = new URL("..", import.meta.url).pathname;
const tool = join(excel, "tools", "addin.mjs");

interface Run {
  status: number | null;
  output: string;
}

function run(root: string, ...args: string[]): Run {
  const r = spawnSync(process.execPath, [tool, ...args, "--root", root], { encoding: "utf8" });
  return { status: r.status, output: `${r.stdout}${r.stderr}` };
}

/** A scratch copy of the files that the tool reads. */
function scratch(): string {
  const dir = mkdtempSync(join(tmpdir(), "addin-"));
  for (const name of ["src", "generated", "manifest.xml", "package.json"]) {
    cpSync(join(excel, name), join(dir, name), { recursive: true });
  }
  return dir;
}

function edit(path: string, from: string, to: string): void {
  const text = readFileSync(path, "utf8");
  assert.ok(text.includes(from), `${from} is not in ${path}`);
  writeFileSync(path, text.replace(from, to));
}

await test("functions.json matches the JSDoc and holds 20 functions", (): void => {
  const r = run(excel, "functions-json", "--check");
  assert.equal(r.status, 0, r.output);
  const doc = JSON.parse(readFileSync(join(excel, "generated", "functions.json"), "utf8")) as {
    functions: unknown[];
  };
  assert.equal(doc.functions.length, 20);
});

await test("one changed @param makes --check fail and names the function", (): void => {
  const dir = scratch();
  try {
    edit(
      join(dir, "src", "functions.ts"),
      "@param re Real part of z",
      "@param re Changed text of z",
    );
    const r = run(dir, "functions-json", "--check");
    assert.notEqual(r.status, 0);
    assert.match(r.output, /LN_GAMMA/);
  } finally {
    rmSync(dir, { recursive: true });
  }
});

await test("a @param without text fails and names the function", (): void => {
  const dir = scratch();
  try {
    edit(
      join(dir, "src", "functions.ts"),
      "@param im Imaginary part of z (dimensionless, finite).",
      "@param im",
    );
    const r = run(dir, "functions-json", "--check");
    assert.notEqual(r.status, 0);
    assert.match(r.output, /LN_GAMMA/);
  } finally {
    rmSync(dir, { recursive: true });
  }
});

await test("the manifest passes check-manifest", (): void => {
  const r = run(excel, "check-manifest");
  assert.equal(r.status, 0, r.output);
});

await test("a wrong namespace fails check-manifest", (): void => {
  const dir = scratch();
  try {
    edit(join(dir, "manifest.xml"), 'DefaultValue="FFTLOG"', 'DefaultValue="OTHER"');
    const r = run(dir, "check-manifest");
    assert.notEqual(r.status, 0);
    assert.match(r.output, /namespace/);
  } finally {
    rmSync(dir, { recursive: true });
  }
});

await test("a resource that the build does not write fails check-manifest", (): void => {
  const dir = scratch();
  try {
    edit(join(dir, "manifest.xml"), "localhost:3000/functions.json", "localhost:3000/missing.json");
    const r = run(dir, "check-manifest");
    assert.notEqual(r.status, 0);
    assert.match(r.output, /missing\.json/);
  } finally {
    rmSync(dir, { recursive: true });
  }
});

await test("a wrong version fails check-manifest", (): void => {
  const dir = scratch();
  try {
    edit(join(dir, "manifest.xml"), "<Version>0.1.0.0<", "<Version>0.2.0.0<");
    const r = run(dir, "check-manifest");
    assert.notEqual(r.status, 0);
    assert.match(r.output, /Version/);
  } finally {
    rmSync(dir, { recursive: true });
  }
});

await test("the map of register.ts holds every id of functions.json and no other", (): void => {
  const doc = JSON.parse(readFileSync(join(excel, "generated", "functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
  const source = readFileSync(join(excel, "src", "register.ts"), "utf8");
  const block = /const handlers = \{([\s\S]*?)\n\};/.exec(source)?.[1] ?? "";
  const mapped = [...block.matchAll(/^\s+([A-Z0-9_]+): f\.\w+,$/gm)].map((m) => m[1]);
  assert.deepEqual(
    [...mapped].sort(),
    doc.functions.map((fn) => fn.id).sort(),
  );
});
