import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import * as wrapper from "../../wasm/js/index.js";
import { engine, setEngine } from "../src/engine.ts";
import { coefficients, lnGamma, logGrid, lowRingingOffset } from "../src/functions.ts";

function bits(values: readonly number[]): string[] {
  return values.map((v) => {
    const view = new DataView(new ArrayBuffer(8));
    view.setFloat64(0, v);
    return view.getBigUint64(0).toString(16);
  });
}

function firstColumn(rows: number[][]): number[] {
  return rows.map((r) => r[0] ?? Number.NaN);
}

await test("engine() before setEngine throws", (): void => {
  assert.throws(() => engine(), /setEngine/);
});

const path = process.env.RICEMATH_FFTLOG_WASM;
assert.ok(path, "RICEMATH_FFTLOG_WASM is not set");
await wrapper.init(readFileSync(path));
setEngine({ f64: wrapper });

await test("LN_GAMMA equals the wrapper bit for bit", (): void => {
  assert.deepEqual(bits(lnGamma(3.5, 0.25)[0] ?? []), bits(wrapper.lnGamma(3.5, 0.25)));
});

await test("COEFFICIENTS equals the wrapper bit for bit", (): void => {
  const got = firstColumn(coefficients(0.5, 0, 16, 0.1, 0.2));
  assert.deepEqual(bits(got), bits(Array.from(wrapper.coefficients(0.5, 0, 16, 0.1, 0.2))));
});

await test("LOW_RINGING_OFFSET equals the wrapper bit for bit", (): void => {
  assert.deepEqual(
    bits([lowRingingOffset(0.5, 0, 0.1, 0)]),
    bits([wrapper.lowRingingOffset(0.5, 0, 0.1, 0)]),
  );
});

await test("LOG_GRID equals the wrapper bit for bit", (): void => {
  const got = firstColumn(logGrid(1, 0.1, 8));
  assert.deepEqual(bits(got), bits(Array.from(wrapper.logGrid(1, 0.1, 8))));
});

await test("an invalid input throws #NUM! and names the input", (): void => {
  assert.throws(() => logGrid(1, 0.1, 2.5), /#NUM! n:/);
  assert.throws(() => lowRingingOffset(Number.NaN, 0, 0.1, 0), /#NUM! mu/);
});
