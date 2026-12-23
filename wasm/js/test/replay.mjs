// Node checks: coverage of the Rust functions, fixture replay, errors and memory.
// Run by tools/gate.sh after the wasm file is built: node wasm/js/test/replay.mjs
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as api from '../index.js';

const root = new URL('../../../', import.meta.url);
const read = (path) => readFileSync(new URL(path, root), 'utf8');
const EPS = 2 ** -52;

await api.init();

// Coverage: each public function of the Rust crate has a JavaScript function and a type.
const camel = (s) => s.replace(/_(\w)/g, (_, c) => c.toUpperCase());
const dts = read('wasm/js/index.d.ts');
for (const file of ['gamma', 'coefficient', 'transform', 'grid', 'complex', 'spherical', 'mellin', 'ogata', 'uncertainty']) {
  for (const m of read(`src/${file}.rs`).matchAll(/^\s*pub (?:const )?fn (\w+)/gm)) {
    if (['fht_u', 'ifht_u', 'spherical_bessel_u', 'ispherical_bessel_u', 'mellin_u'].includes(m[1])) continue;
    const name = m[1] === 'new' ? 'complexNew' : camel(m[1]);
    assert.equal(typeof api[name], 'function', `missing function ${name}`);
    assert.ok(dts.includes(`function ${name}(`), `missing type ${name}`);
  }
}

// Fixture replay.
const list = (s) => s.split(',').map(Number);
const near = (got, want, scale, label) => {
  assert.equal(got.length, want.length, label);
  for (let i = 0; i < want.length; i += 1) {
    assert.ok(Math.abs(got[i] - want[i]) <= 512 * EPS * scale, `${label} [${i}] ${got[i]} ${want[i]}`);
  }
};
const counts = {};
for (const line of read('tests/fixtures/values.tsv').split('\n').slice(2)) {
  if (line === '') continue;
  const [fn, argText, , valueText, scaleText] = line.split('\t');
  const a = argText.split(';');
  const scale = Number(scaleText);
  const want = valueText === '' ? [] : list(valueText);
  counts[fn] = (counts[fn] ?? 0) + 1;
  if (fn === 'ln_gamma') {
    near(api.lnGamma(Number(a[0]), Number(a[1])), want, scale, line);
  } else if (fn === 'low_ringing_offset') {
    near([api.lowRingingOffset(...a.map(Number))], want, scale, line);
  } else if (fn === 'coefficients') {
    const n = Number(a[2]);
    near(api.coefficients(Number(a[0]), Number(a[1]), n, Number(a[3]), Number(a[4])), want, scale, line);
  } else if (fn === 'fht') {
    near(api.fht(list(a[4]), Number(a[0]), Number(a[2]), Number(a[3]), Number(a[1])), want, scale, line);
  } else if (fn === 'gaussian_pair') {
    const out = api.fht(list(a[2]), Number(a[0]), Number(a[1]), 0, 0);
    assert.equal(out.length, list(a[2]).length);
  }
}
assert.deepEqual(counts, { ln_gamma: 72, low_ringing_offset: 18, coefficients: 36, fht: 18, gaussian_pair: 2 });

// Round trip, grid and big integers.
const a = [1, 2, 3, 4, 5, 6, 7, 8];
const back = api.ifht(api.fht(a, 0.5, 0.25, 0, 0), 0.5, 0.25, 0, 0);
near(back, a, 8, 'round trip');
const grid = api.logGrid(2, 0.5, 5);
assert.ok(Math.abs(grid[2] - 2) < 1e-14);
assert.equal(typeof api.fhtScratchLen(8), 'bigint');
assert.equal(api.fhtScratchLen(8n), api.fhtScratchLen(8));
assert.equal(api.fht(new Float64Array(a), 0.5, 0.25, 0, 0).length, 8);

// Errors: the exception names the kind, the argument and the reason.
const fails = (call, argument) => {
  assert.throws(call, (e) => {
    assert.ok(e instanceof api.FftlogError);
    assert.equal(e.argument, argument);
    assert.ok(e.reason.length > 0 && e.kind.length > 0);
    return true;
  });
};
fails(() => api.logGrid(-1, 0.5, 4), 'center');
fails(() => api.logGrid(1, 0, 4), 'dln');
fails(() => api.logGrid(1, 0.5, 0), 'out');
fails(() => api.lnGamma(0, 0), 'z');
fails(() => api.fht([], 0, 0.1, 0, 0), 'a');
fails(() => api.logGrid(1, 0.5, -1), 'n');
fails(() => api.logGrid(1, 0.5, 2n ** 40n), 'n');
fails(() => api.fhtScratchLen(1.5), 'n');
fails(() => api.fht(['x'], 0, 0.1, 0, 0), 'a');
fails(() => api.reciprocalCenter('1', 0), 'center');

// Memory is given back after each call, also after an error.
const big = Array.from({ length: 4096 }, (_, i) => Math.sin(i));
api.fht(big, 0, 0.01, 0, 0);
const before = api.memoryBytes();
for (let i = 0; i < 300; i += 1) {
  api.fht(big, 0, 0.01, 0, 0);
  try {
    api.logGrid(-1, 1, 4096);
  } catch {
    // expected
  }
}
assert.equal(api.memoryBytes(), before, 'memory grew: a buffer leaked');
console.log(`replay ok: ${JSON.stringify(counts)}`);
