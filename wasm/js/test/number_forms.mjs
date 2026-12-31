// Number-form coverage and edge cases. Run after the WebAssembly build.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import * as api from '../index.js';
import {ratioNumber} from '../form_support.js';

const read = path => readFileSync(new URL(path, import.meta.url), 'utf8');
const lines = read('../../../docs/number-forms.tsv').trim().split('\n');
const keys = lines.shift().split('\t');
const rows = lines.map(line => Object.fromEntries(line.split('\t').map((value, i) => [keys[i], value])));
const camel = name => name.replace(/_(\w)/g, (_, c) => c.toUpperCase());
const types = read('../number_forms.d.ts');
const expectedForms = [];
for (const row of rows) {
  for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio']]) {
    const name = camel(row.function) + suffix;
    assert.equal(typeof api[name], row[column] === '-' ? 'undefined' : 'function', name);
    if (row[column] !== '-') {
      assert.ok(types.includes(name), `missing type ${name}`);
      expectedForms.push(name);
    }
  }
}
await api.init();
const {checkExamples} = await import('./number_form_examples.mjs');
const called = new Set();
checkExamples(new Proxy(api, {get(target, name) {
  if (typeof name === 'string' && /(?:F32|Ratio)$/.test(name)) called.add(name);
  return target[name];
}}));
assert.deepEqual([...called].sort(), expectedForms.sort(), 'every form has an example call');
const invalid = (fn, argument) => assert.throws(fn, error =>
  error instanceof api.FftlogError && error.kind === 'invalid-input' && error.argument === argument);
invalid(() => api.reciprocalCenterRatio(9007199254740993n, 0n), 'center');
invalid(() => api.reciprocalCenterRatio({num: 1n, den: 0n}, 0n), 'center');
invalid(() => api.reciprocalCenterRatio(1n << 64n, 0n), 'center');
invalid(() => api.reciprocalCenterRatio(-(1n << 63n) - 1n, 0n), 'center');
invalid(() => api.reciprocalCenterRatio({num: 1n << 64n, den: 1n}, 0n), 'center');
invalid(() => api.reciprocalCenterRatio({num: 1n, den: 1n << 64n}, 0n), 'center');
invalid(() => api.reciprocalCenterRatio(2, 0n), 'center');
invalid(() => api.reciprocalCenterF32(1e40, 0), 'center');
assert.equal(api.reciprocalCenterRatio(2n, {num: 0n, den: 1n}), .5);
assert.equal(api.reciprocalCenterF32(3, 0), Math.fround(1 / 3));
assert.equal(api.reciprocalCenterRatio(9007199254740994n, 0n), api.reciprocalCenter(9007199254740994, 0));
invalid(() => api.reciprocalCenterF32(1e-40, 0), 'result');
invalid(() => api.fhtF32([1, 1e40, 1, 1], 0, .25, 0, 0), 'a');
invalid(() => api.fhtF32(null, 0, .25, 0, 0), 'a');
invalid(() => api.reciprocalCenterF32('2', 0), 'center');
const input = [1.1, 2.2, 3.3, 4.4];
const copy = [...input];
api.fhtF32(input, .1, .25, 0, 0);
assert.deepEqual(input, copy, 'F32 keeps caller storage');
const boundary = 1n << 53n;
assert.equal(ratioNumber('x', {num: boundary + 1n, den: boundary}), 1);
assert.equal(ratioNumber('x', {num: boundary + 3n, den: boundary}), 1 + 2 ** -51);
assert.equal(ratioNumber('x', {num: -(boundary + 3n), den: -boundary}), 1 + 2 ** -51);
assert.equal(ratioNumber('x', {num: boundary + 3n, den: -boundary}), -(1 + 2 ** -51));
assert.equal(ratioNumber('x', -(1n << 63n)), -(2 ** 63));
assert.equal(ratioNumber('x', {num: 1n, den: -(1n << 63n)}), -(2 ** -63));
invalid(() => api.lowRingingOffsetRatio(boundary + 1n, 0n, {num: 1n, den: 4n}, 0n), 'mu');
invalid(() => api.amplitudePhaseStdRatio(boundary + 1n, 4n, 1n, 1n, 0n), 're');
console.log('JavaScript number forms: coverage, examples and edge cases pass');
