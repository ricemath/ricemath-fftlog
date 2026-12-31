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
    if (['fht_u', 'ifht_u', 'spherical_bessel_u', 'ispherical_bessel_u', 'mellin_u', 'reciprocal_center_u'].includes(m[1])) continue;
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

// Bit replay: the native Rust results (written by the example fixture_results into
// target/wasm/native_results.tsv) are compared with the same calls through the .wasm file.
// There is no tolerance. Each result is compared as its 16 hex digits of bits; a NaN is compared
// as "NaN" because its payload is not a part of the promise.
const view = new DataView(new ArrayBuffer(8));
const floatOf = (hex) => {
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
};
const textOf = (v) => {
  if (Number.isNaN(v)) return 'NaN';
  view.setFloat64(0, v);
  return view.getBigUint64(0).toString(16).padStart(16, '0');
};
const nativeText = (path) => readFileSync(path, 'utf8');
const nativePath = process.env.RICEMATH_FFTLOG_NATIVE ?? new URL('target/wasm/native_results.tsv', root);
const rows = nativeText(nativePath).split('\n').filter((line) => line !== '');
const end = rows.pop() ?? '';
assert.ok(end.startsWith('END\t'), 'the native results lack their END line');
const nativeCount = Number(end.split('\t')[1]);
assert.equal(rows.length, nativeCount, 'native rows are missing or extra');
const fixtureCount = Object.values(counts).reduce((sum, n) => sum + n, 0);
assert.equal(nativeCount, fixtureCount, 'native rows do not cover every fixture row');
const flat = (out) => (typeof out === 'number' ? [out] : Array.from(out));
const seen = new Set();
let bitRows = 0;
for (const row of rows) {
  const [tag, , , key, argText, resultText, status] = row.split('\t');
  assert.equal(tag, 'R', row);
  assert.ok(!seen.has(key), `${key} appears twice`);
  seen.add(key);
  const name = key.split(':')[0];
  const args = argText === '-' ? [] : argText.split(',');
  const f = (i) => floatOf(args[i]);
  const slice = (start) => {
    const n = Number(args[start].slice(1));
    return args.slice(start + 1, start + 1 + n).map(floatOf);
  };
  let out;
  try {
    if (name === 'ln_gamma') out = api.lnGamma(f(0), f(1));
    else if (name === 'low_ringing_offset') out = api.lowRingingOffset(f(0), f(1), f(2), f(3));
    else if (name === 'coefficients') out = api.coefficients(f(0), f(1), Number(args[2].slice(1)), f(3), f(4));
    else if (name === 'fht') out = api.fht(slice(4), f(0), f(2), f(3), f(1));
    else if (name === 'gaussian_pair') out = api.fht(slice(2), f(0), f(1), 0, 0);
    else assert.fail(`no call for ${name}`);
  } catch (e) {
    assert.ok(e instanceof api.FftlogError, `${key}: ${e}`);
    assert.notEqual(status, '0', `${key}: the wasm call failed but the native call did not`);
    bitRows += 1;
    continue;
  }
  assert.equal(status, '0', `${key}: the native call failed with status ${status} but the wasm call did not`);
  const want = resultText === '-' ? [] : resultText.split(',').map((h) => textOf(floatOf(h)));
  assert.deepEqual(flat(out).map(textOf), want, `${key} differs in bits`);
  bitRows += 1;
}
assert.equal(bitRows, fixtureCount, 'some rows were not compared');
console.log(`bit replay ok: ${bitRows} rows, no tolerance`);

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

// Given fixture samples, when each real transform runs, then bits and exact variances agree.
let advancedRows = 0;
for (const line of read('tests/fixtures/values.tsv').split('\n').slice(2)) {
  if (!line.startsWith('fht\t')) continue;
  const fields = line.split('\t')[1].split(';');
  const input = list(fields[4]);
  const p = [Number(fields[0]), Number(fields[2]), Number(fields[3]), Number(fields[1])];
  const sigma = input.map((_, i) => .01*(i+1));
  for (const fn of [api.fht, api.ifht, api.sphericalBessel, api.isphericalBessel]) {
    const values = fn(input, ...p);
    const result = fn(input, ...p, sigma);
    assert.deepEqual(new Uint8Array(values.buffer), new Uint8Array(result.values.buffer));
    const variance = input.map(() => 0);
    for (let j = 0; j < input.length; j += 1) {
      const basis = input.map((_, i) => i === j ? sigma[j] : 0);
      fn(basis, ...p).forEach((v, k) => { variance[k] += v*v; });
    }
    result.stdDev.forEach((v, k) => assert.ok(Math.abs(v*v - variance[k]) < 2e-10 * Math.max(1, variance[k])));
    assert.deepEqual(fn(input, ...p, 0).stdDev, new Float64Array(input.length));
    assert.deepEqual(fn(input, ...p, .1), fn(input, ...p, input.map(() => .1)));
  }
  advancedRows += 1;
}
assert.ok(advancedRows > 0);

// Given Mellin samples, when stdDev is present, then variance triples match direct sums.
for (const n of [1, 4, 5, 8]) {
  const samples = Array.from({length: n}, (_, j) => j+1);
  const sigma = samples.map(v => .01*v);
  const result = api.mellin(samples, .25, .3, sigma);
  assert.deepEqual(result.values, api.mellin(samples, .25, .3));
  for (let m = 0; m < n; m += 1) {
    const freq = m <= Math.floor(n/2) ? m : m-n;
    const expected = [0, 0, 0];
    const value = [0, 0];
    for (let j = 0; j < n; j += 1) {
      const u = (j-(n-1)/2)*.25;
      const angle = 2*Math.PI*freq*u/(n*.25);
      const re = .25*Math.exp(.3*u)*Math.cos(angle);
      const im = .25*Math.exp(.3*u)*Math.sin(angle);
      expected[0] += (sigma[j]*re)**2;
      expected[1] += (sigma[j]*im)**2;
      expected[2] += sigma[j]**2*re*im;
      value[0] += samples[j]*re; value[1] += samples[j]*im;
    }
    near(result.values.slice(2*m, 2*m+2), value, 100, 'direct Mellin value');
    near(result.covariance.slice(3*m, 3*m+3), expected, 1, 'direct Mellin covariance');
  }
  near(api.inverseMellin(result.values, .25, .3), samples, 100, 'inverse Mellin');
  assert.ok(api.mellin(samples, .25, .3, 0).covariance.every(v => v === 0));
  assert.deepEqual(api.mellin(samples, .25, .3, .1), api.mellin(samples, .25, .3, samples.map(() => .1)));
}
for (const fn of [api.fht, api.ifht, api.sphericalBessel, api.isphericalBessel]) {
  for (const sigma of [-.1, NaN, Infinity, -Infinity, [], [.1, .1, .1], [.1, .1, .1, .1, .1], [.1, -.1, .1, .1]]) {
    fails(() => fn([1, 2, 3, 4], 0, .25, 0, 0, sigma), 'std_dev');
    fails(() => api.mellin([1, 2, 3, 4], .25, .3, sigma), 'std_dev');
  }
}
assert.equal(api.fhtUScratchLen(8), 16n);
assert.equal(api.mellinScratchLen(8), 8n);
near(api.amplitudePhaseStd(3, 4, .01, .01, 0), [.1, .02], 1, 'amplitude and phase');
fails(() => api.amplitudePhaseStd(.01, 0, .01, .01, 0), 'y');
for (const nu of [0, 1]) {
  const [value, estimate] = api.hankelOgata(x => x**nu*Math.exp(-x*x/2), nu, 1, 2000, .005);
  assert.ok(Math.abs(value - Math.exp(-.5)) < 1e-6);
  assert.ok(estimate < 1e-5);
}
fails(() => api.hankelOgata(x => x, -1, 1, 4, .1), 'nu');
fails(() => api.hankelOgata(x => x, 0, 0, 4, .1), 'k');
fails(() => api.hankelOgata(x => x, 0, 1, 0, .1), 'n');
fails(() => api.hankelOgata(x => x, 0, 1, 4, NaN), 'h');
fails(() => api.hankelOgata(() => NaN, 0, 1, 4, .1), 'f');
console.log('advanced bindings ok: direct variances, bits, errors, Mellin and Ogata');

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

// The five `_u` functions return the same bits as the plain transforms.
{
  const x = new Float64Array([1, 2, 3, 4, 5, 6, 7, 8]);
  const same = (p, q, what) => assert.deepEqual(Array.from(p, v => Object.is(v, -0) ? 0 : v), Array.from(q, v => Object.is(v, -0) ? 0 : v), what);
  same(api.fhtU(x, 0.5, 0.25, 0, 0, 0.1).values, api.fht(x, 0.5, 0.25, 0, 0), 'fhtU');
  same(api.ifhtU(x, 0.5, 0.25, 0, 0, 0.1).values, api.ifht(x, 0.5, 0.25, 0, 0), 'ifhtU');
  same(api.sphericalBesselU(x, 1, 0.25, 0, 0, 0.1).values, api.sphericalBessel(x, 1, 0.25, 0, 0), 'sphericalBesselU');
  same(api.isphericalBesselU(x, 1, 0.25, 0, 0, 0.1).values, api.isphericalBessel(x, 1, 0.25, 0, 0), 'isphericalBesselU');
  same(api.mellinU(x, 0.25, 0.5, 0.1).values, api.mellin(x, 0.25, 0.5), 'mellinU');
  fails(() => api.fhtU(x, 0.5, 0.25, 0, 0), 'std_dev');
}
