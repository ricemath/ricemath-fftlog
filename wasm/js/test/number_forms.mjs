// Number-form coverage and edge cases. Run after the WebAssembly build.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import * as api from '../index.js';

const read = path => readFileSync(new URL(path, import.meta.url), 'utf8');
const lines = read('../../../docs/number-forms.tsv').trim().split('\n');
const keys = lines.shift().split('\t');
const rows = lines.map(line => Object.fromEntries(line.split('\t').map((value, i) => [keys[i], value])));
const camel = name => name.replace(/_(\w)/g, (_, c) => c.toUpperCase());
const types = read('../number_forms.d.ts');
for (const row of rows) {
  for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio']]) {
    const name = camel(row.function) + suffix;
    assert.equal(typeof api[name], row[column] === '-' ? 'undefined' : 'function', name);
    if (row[column] !== '-') assert.ok(types.includes(name), `missing type ${name}`);
  }
}
await api.init();
const {checkExamples} = await import('./number_form_examples.mjs');
checkExamples(api);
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
console.log('JavaScript number forms: coverage, examples and edge cases pass');
