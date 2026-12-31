import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import * as wrapper from "../../wasm/js/index.js";
import * as numberForms from "../../wasm/js/number_forms.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bitsOf, numberList, readFixtureRows } from "./lib/fixtures.ts";

const EPSILON = Number.EPSILON;

const path = process.env.RICEMATH_FFTLOG_WASM;
assert.ok(path, "RICEMATH_FFTLOG_WASM is not set");
await wrapper.init(readFileSync(path));
setEngine({ f64: wrapper });

const rows = readFixtureRows(new URL("../../tests/fixtures/values.tsv", import.meta.url).pathname);

/** Wrapper members without a custom function, by an exact list. */
const UNBOUND = ["complexNew", "memoryBytes"];
/** Number forms have their own JavaScript coverage test, with no Excel custom functions. */
const EXCLUDED = ["init", "FftlogError", "hankelOgata", ...Object.keys(numberForms)];

function snake(name: string): string {
  return name.replace(/[A-Z]/g, (c) => `_${c}`).toUpperCase();
}

function numbers(text: string): number[] {
  return text.split(";").map(Number);
}

function close(got: readonly number[], want: readonly number[], tolerance: number): void {
  assert.equal(got.length, want.length);
  got.forEach((g, i) => {
    assert.ok(
      Math.abs(g - (want[i] ?? Number.NaN)) <= tolerance,
      `item ${String(i)}: ${String(g)} vs ${String(want[i])}`,
    );
  });
}

let replayed = 0;

await test("every wrapper member has a custom function or is on the exact list", (): void => {
  const have = new Set(Object.keys(functions));
  const missing = Object.keys(wrapper)
    .filter((m) => !EXCLUDED.includes(m) && !have.has(m))
    .sort();
  assert.deepEqual(missing, UNBOUND, `members without a custom function: ${missing.join(", ")}`);
  for (const member of Object.keys(wrapper).filter((m) => !EXCLUDED.includes(m))) {
    if (UNBOUND.includes(member)) {
      continue;
    }
    const fn = (functions as Record<string, unknown>)[member];
    assert.equal(typeof fn, "function", `no custom function for ${member} (${snake(member)})`);
  }
});

await test("LN_GAMMA replays every fixture row", (): void => {
  for (const row of rows.filter((r) => r.fn === "ln_gamma")) {
    const [re = 0, im = 0] = numbers(row.args.join(";"));
    const got = functions.lnGamma(re, im)[0] ?? [];
    assert.deepEqual(bitsOf(got), bitsOf(wrapper.lnGamma(re, im)));
    close(got, numberList(row.value), 512 * EPSILON * Number(row.scale));
    replayed += 1;
  }
});

await test("COEFFICIENTS replays every fixture row", (): void => {
  for (const row of rows.filter((r) => r.fn === "coefficients")) {
    const [mu = 0, bias = 0, n = 0, dln = 0, offset = 0] = row.args.map(Number);
    const got = functions.coefficients(mu, bias, n, dln, offset).map((r) => r[0] ?? Number.NaN);
    assert.deepEqual(
      bitsOf(got),
      bitsOf(Array.from(wrapper.coefficients(mu, bias, n, dln, offset))),
    );
    close(got, numberList(row.value), 512 * EPSILON * Number(row.scale));
    replayed += 1;
  }
});

await test("LOW_RINGING_OFFSET replays every fixture row", (): void => {
  for (const row of rows.filter((r) => r.fn === "low_ringing_offset")) {
    const [mu = 0, bias = 0, dln = 0, initial = 0] = row.args.map(Number);
    const got = functions.lowRingingOffset(mu, bias, dln, initial);
    assert.deepEqual(bitsOf([got]), bitsOf([wrapper.lowRingingOffset(mu, bias, dln, initial)]));
    close([got], numberList(row.value), 512 * EPSILON * Number(row.scale));
    replayed += 1;
  }
});

await test("FHT replays every fixture row", (): void => {
  const fixture = rows.filter((r) => r.fn === "fht");
  assert.equal(fixture.length, 18);
  for (const row of fixture) {
    const [mu = 0, bias = 0, dln = 0, offset = 0] = row.args.map(Number);
    const a = numberList(row.args[4] ?? "");
    const got = functions
      .fht(
        a.map((v) => [v]),
        mu,
        dln,
        offset,
        bias,
      )
      .map((r) => r[0] ?? Number.NaN);
    assert.deepEqual(bitsOf(got), bitsOf(Array.from(wrapper.fht(a, mu, dln, offset, bias))));
    close(got, numberList(row.value), 512 * EPSILON * Number(row.scale));
    replayed += 1;
  }
});

await test("FHT replays the Gaussian pair rows", (): void => {
  const fixture = rows.filter((r) => r.fn === "gaussian_pair");
  assert.equal(fixture.length, 2);
  for (const row of fixture) {
    const mu = Number(row.args[0]);
    const dln = Number(row.args[1]);
    const a = numberList(row.args[2] ?? "");
    const got = functions
      .fht(
        a.map((v) => [v]),
        mu,
        dln,
        0,
        0,
      )
      .map((r) => r[0] ?? Number.NaN);
    assert.deepEqual(bitsOf(got), bitsOf(Array.from(wrapper.fht(a, mu, dln, 0, 0))));
    let x = -127.5 * dln;
    const selected = got.filter(() => {
      const k = Math.exp(x);
      x += dln;
      return k > 0.1 && k < 5;
    });
    const want = numberList(row.value);
    assert.equal(selected.length, want.length);
    const worst = Math.max(...selected.map((g, i) => Math.abs(g - (want[i] ?? Number.NaN))));
    assert.ok(worst <= (1.6e-6 + 8 * EPSILON) * Number(row.scale), `max error ${String(worst)}`);
    replayed += 1;
  }
});

await test("the replay counted every row of a bound function", (): void => {
  assert.equal(replayed, 146);
});

await test("the transform functions equal the wrapper bit for bit", (): void => {
  const a = Array.from({ length: 16 }, (_, i) => Math.exp(-((i - 8) ** 2) / 20));
  const col = a.map((v) => [v]);
  const flat = (r: number[][]): number[] => r.map((x) => x[0] ?? Number.NaN);
  assert.deepEqual(
    bitsOf(flat(functions.ifht(col, 0.5, 0.1, 0.2, 0))),
    bitsOf(Array.from(wrapper.ifht(a, 0.5, 0.1, 0.2, 0))),
  );
  assert.deepEqual(
    bitsOf(flat(functions.sphericalBessel(col, 1, 0.1, 0, 0))),
    bitsOf(Array.from(wrapper.sphericalBessel(a, 1, 0.1, 0, 0))),
  );
  assert.deepEqual(
    bitsOf(flat(functions.isphericalBessel(col, 1, 0.1, 0, 0))),
    bitsOf(Array.from(wrapper.isphericalBessel(a, 1, 0.1, 0, 0))),
  );
  const m = wrapper.mellin(a, 0.1, 0);
  assert.deepEqual(bitsOf(flat(functions.mellin(col, 0.1, 0))), bitsOf(Array.from(m)));
  assert.deepEqual(
    bitsOf(
      flat(
        functions.inverseMellin(
          Array.from(m, (v) => [v]),
          0.1,
          0,
        ),
      ),
    ),
    bitsOf(Array.from(wrapper.inverseMellin(m, 0.1, 0))),
  );
  assert.deepEqual(
    bitsOf([functions.reciprocalCenter(2, 0.3)]),
    bitsOf([wrapper.reciprocalCenter(2, 0.3)]),
  );
  assert.equal(functions.fhtScratchLen(16), Number(wrapper.fhtScratchLen(16)));
  assert.equal(functions.fhtUScratchLen(16), Number(wrapper.fhtUScratchLen(16)));
  assert.equal(functions.mellinScratchLen(16), Number(wrapper.mellinScratchLen(16)));
});

await test("the uncertainty functions equal the wrapper bit for bit", (): void => {
  const a = Array.from({ length: 16 }, (_, i) => Math.exp(-((i - 8) ** 2) / 20));
  const col = a.map((v) => [v]);
  const r = wrapper.fht(a, 0.5, 0.1, 0.2, 0, 0.01);
  const got = functions.fhtU(col, 0.01, 0.5, 0.1, 0.2, 0);
  assert.deepEqual(bitsOf(got.map((x) => x[0] ?? Number.NaN)), bitsOf(Array.from(r.values)));
  assert.deepEqual(bitsOf(got.map((x) => x[1] ?? Number.NaN)), bitsOf(Array.from(r.stdDev)));
  const per = a.map(() => [0.01]);
  const again = functions.ifhtU(col, per, 0.5, 0.1, 0.2, 0);
  const ri = wrapper.ifht(a, 0.5, 0.1, 0.2, 0, 0.01);
  assert.deepEqual(bitsOf(again.map((x) => x[1] ?? Number.NaN)), bitsOf(Array.from(ri.stdDev)));
  const s = functions.sphericalBesselU(col, 0.01, 1, 0.1, 0, 0);
  const rs = wrapper.sphericalBessel(a, 1, 0.1, 0, 0, 0.01);
  assert.deepEqual(bitsOf(s.map((x) => x[1] ?? Number.NaN)), bitsOf(Array.from(rs.stdDev)));
  const si = functions.isphericalBesselU(col, 0.01, 1, 0.1, 0, 0);
  const rsi = wrapper.isphericalBessel(a, 1, 0.1, 0, 0, 0.01);
  assert.deepEqual(bitsOf(si.map((x) => x[1] ?? Number.NaN)), bitsOf(Array.from(rsi.stdDev)));
  const mu = functions.mellinU(col, 0.01, 0.1, 0);
  const rm = wrapper.mellin(a, 0.1, 0, 0.01);
  assert.deepEqual(bitsOf(mu.flatMap((x) => x.slice(0, 2))), bitsOf(Array.from(rm.values)));
  assert.deepEqual(bitsOf(mu.flatMap((x) => x.slice(2))), bitsOf(Array.from(rm.covariance)));
  assert.deepEqual(
    bitsOf(functions.amplitudePhaseStd(1, 2, 0.1, 0.2, 0.01)[0] ?? []),
    bitsOf(wrapper.amplitudePhaseStd(1, 2, 0.1, 0.2, 0.01)),
  );
});

await test("an invalid input throws #NUM! and names the input", (): void => {
  assert.throws(() => functions.fhtScratchLen(2.5), /#NUM! n:/);
  assert.throws(() => functions.fhtU([[1]], -1, 0, 0.1, 0, 0), /#NUM!/);
});
