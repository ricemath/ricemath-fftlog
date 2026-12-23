import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { before, describe, it } from "node:test";
import * as wrapper from "../../wasm/js/index.js";
import { engine, setEngine } from "../src/engine.ts";
import { coefficients, logGrid, lnGamma, lowRingingOffset } from "../src/functions.ts";

function bits(values: readonly number[]): string[] {
  return values.map((v) => {
    const view = new DataView(new ArrayBuffer(8));
    view.setFloat64(0, v);
    return view.getBigUint64(0).toString(16);
  });
}

describe("engine before setEngine", () => {
  it("throws", () => {
    assert.throws(() => engine(), /setEngine/);
  });
});

describe("custom functions equal the wrapper", () => {
  before(async (): Promise<void> => {
    const path = process.env["RICEMATH_FFTLOG_WASM"];
    assert.ok(path, "RICEMATH_FFTLOG_WASM is not set");
    await wrapper.init(readFileSync(path));
    setEngine({ f64: wrapper });
  });

  it("LN_GAMMA", () => {
    assert.deepEqual(bits(lnGamma(3.5, 0.25)[0] ?? []), bits(wrapper.lnGamma(3.5, 0.25)));
  });

  it("COEFFICIENTS", () => {
    const got = coefficients(0.5, 0, 16, 0.1, 0.2).map((r) => r[0] ?? NaN);
    assert.deepEqual(bits(got), bits(Array.from(wrapper.coefficients(0.5, 0, 16, 0.1, 0.2))));
  });

  it("LOW_RINGING_OFFSET", () => {
    assert.deepEqual(
      bits([lowRingingOffset(0.5, 0, 0.1, 0)]),
      bits([wrapper.lowRingingOffset(0.5, 0, 0.1, 0)]),
    );
  });

  it("LOG_GRID", () => {
    const got = logGrid(1, 0.1, 8).map((r) => r[0] ?? NaN);
    assert.deepEqual(bits(got), bits(Array.from(wrapper.logGrid(1, 0.1, 8))));
  });

  it("an invalid input throws #NUM! and names the input", () => {
    assert.throws(() => logGrid(1, 0.1, 2.5), /#NUM! n:/);
    assert.throws(() => lowRingingOffset(Number.NaN, 0, 0.1, 0), /#NUM! mu/);
  });
});
