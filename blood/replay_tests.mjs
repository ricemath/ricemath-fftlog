// Acceptance scenarios for the native reference replay. Each child has a 10 s limit.
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { resolve } from 'node:path';

const [program, table, output] = process.argv.slice(2).map(path => resolve(path));
const rows = readFileSync(table, 'utf8').trimEnd().split('\n');
const prefix = 'ERROR: the Blood functions and the table';
function replay(lines, valid, name) {
  const path = `${output}/${name}.tsv`;
  writeFileSync(path, `${lines.join('\n')}\n`);
  const run = spawnSync(program, [path], { encoding: 'utf8', timeout: 10000 });
  assert.ifError(run.error);
  assert.equal(run.signal, null);
  if (valid) {
    assert.equal(run.status, 0, run.stderr + run.stdout);
    assert.equal(run.stdout.trim(), `Compared ${rows.length} lines`);
  } else {
    assert.notEqual(run.status, 0, name);
    assert.ok(run.stdout.trimEnd().split('\n').at(-1).startsWith(prefix), name);
  }
  console.log(`PASS: ${name}`);
}
// Given a complete table, when replayed, then every row matches and is counted.
replay(rows, true, 'complete');
// Given a removed individual case, when replayed, then other rows cannot hide it.
replay(rows.slice(1), false, 'removed');
replay([...rows, rows[0]], false, 'duplicate');
const changed = [...rows];
changed[0] = changed[0].slice(0, -1) + (changed[0].endsWith('0') ? '1' : '0');
replay(changed, false, 'changed-bit');
replay([...rows, 'unknown\t0\t0'], false, 'unknown');
const first = rows[0].split('\t')[0];
replay(rows.filter(row => row.split('\t')[0] !== first), false, 'absent');
// Given the generated table, when decoded, then widths and case coverage agree.
const counts = new Map();
const identities = new Set();
for (const row of rows) {
  const fields = row.split('\t');
  const name = fields[0];
  counts.set(name, (counts.get(name) ?? 0) + 1);
  const identity = fields.slice(0, -1).join('\t');
  assert.ok(!identities.has(identity), identity);
  identities.add(identity);
  if (name.startsWith('complex_')) {
    const width = name.endsWith('_f32') ? 8 : 16;
    const pattern = new RegExp(`^[0-9a-f]{${width}},[0-9a-f]{${width}}$`);
    assert.equal(fields.length, name.startsWith('complex_new') ? 3 : 4);
    for (const value of fields.slice(1)) assert.match(value, pattern);
  } else if (name === 'error_Length') {
    assert.equal(fields.length, 5);
    for (const value of fields.slice(2, 4)) assert.match(value, /^(0|[1-9][0-9]*)$/);
  } else if (!name.endsWith('_batch') && (name.startsWith('log_grid') || name.startsWith('reciprocal_center'))) {
    const width = name.endsWith('_f32') ? 8 : 16;
    const hex = new RegExp(`^[0-9a-f]{${width}}$`);
    const result = fields.at(-1);
    assert.equal(fields.length, name.startsWith('log_grid') ? 5 : 4);
    for (const value of fields.slice(1, 3)) assert.match(value, hex);
    if (name.startsWith('log_grid')) assert.match(fields[3], /^(0|[1-9][0-9]*)$/);
    const list = new RegExp(`^${name.startsWith('log_grid') ? `[0-9a-f]{${width}}(,[0-9a-f]{${width}})*` : `[0-9a-f]{${width}}`}$`);
    assert.ok(list.test(result) || result.startsWith('error '), result);
  } else if (name === 'ln_gamma' || name === 'ln_gamma_f32') {
    const width = name.endsWith('_f32') ? 8 : 16;
    const hex = new RegExp(`^[0-9a-f]{${width}}$`);
    assert.equal(fields.length, 4);
    for (const value of fields.slice(1, 3)) assert.match(value, hex);
    assert.ok(new RegExp(`^[0-9a-f]{${width}},[0-9a-f]{${width}}$`).test(fields[3]) || fields[3].startsWith('error '), fields[3]);
  } else if (name === 'fht_scratch_len') {
    assert.equal(fields.length, 3);
    assert.match(fields[1], /^(0|[1-9][0-9]*)$/);
    assert.match(fields[2], /^(None|0|[1-9][0-9]*)$/);
  } else if (name === 'mellin_scratch_len') {
    assert.equal(fields.length, 3);
    assert.match(fields[1], /^(0|[1-9][0-9]*)$/);
    assert.match(fields[2], /^(None|0|[1-9][0-9]*)$/);
  } else if (name === 'fht_u_scratch_len') {
    assert.equal(fields.length, 3);
    assert.match(fields[1], /^(0|[1-9][0-9]*)$/);
    assert.match(fields[2], /^(None|0|[1-9][0-9]*)$/);
  } else if (/^amplitude_phase_std(_f32)?$/.test(name)) {
    const width = name.endsWith('_f32') ? 8 : 16;
    const hex = new RegExp(`^[0-9a-f]{${width}}$`);
    assert.equal(fields.length, 7);
    for (const value of fields.slice(1, 6)) assert.match(value, hex);
    assert.ok(new RegExp(`^[0-9a-f]{${width}},[0-9a-f]{${width}}$`).test(fields[6]) || fields[6].startsWith('error '), fields[6]);
  } else if (/^mellin_u(_f32)?$/.test(name)) {
    const width = name.endsWith('_f32') ? 8 : 16;
    const hex = new RegExp(`^[0-9a-f]{${width}}$`);
    const list = new RegExp(`^([0-9a-f]{${width}}(,[0-9a-f]{${width}})*)?$`);
    assert.equal(fields.length, 9);
    assert.ok(list.test(fields[1]), fields[1]);
    assert.ok(list.test(fields[2]), fields[2]);
    for (const value of fields.slice(3, 5)) assert.match(value, hex);
    for (const value of fields.slice(5, 8)) assert.match(value, /^(0|[1-9][0-9]*)$/);
    const parts = fields[8].split(';');
    assert.ok(fields[8].startsWith('error ') || (parts.length === 2 && list.test(parts[0]) && list.test(parts[1])), fields[8]);
  } else if (/^(inverse_)?mellin(_f32)?$/.test(name)) {
    const width = name.endsWith('_f32') ? 8 : 16;
    const hex = new RegExp(`^[0-9a-f]{${width}}$`);
    const list = new RegExp(`^([0-9a-f]{${width}}(,[0-9a-f]{${width}})*)?$`);
    assert.equal(fields.length, 7);
    assert.ok(list.test(fields[1]), fields[1]);
    for (const value of fields.slice(2, 4)) assert.match(value, hex);
    for (const value of fields.slice(4, 6)) assert.match(value, /^(0|[1-9][0-9]*)$/);
    assert.ok(list.test(fields[6]) || fields[6].startsWith('error '), fields[6]);
  } else if (/^(coefficients|low_ringing_offset)(_f32)?$/.test(name)) {
    const width = name.endsWith('_f32') ? 8 : 16;
    const hex = new RegExp(`^[0-9a-f]{${width}}$`);
    const coefficients = name.startsWith('coefficients');
    const result = fields.at(-1);
    assert.equal(fields.length, coefficients ? 8 : 6);
    const floats = coefficients ? [1, 2, 4, 5] : [1, 2, 3, 4];
    for (const index of floats) assert.match(fields[index], hex);
    if (coefficients) for (const index of [3, 6]) assert.match(fields[index], /^(0|[1-9][0-9]*)$/);
    const list = new RegExp(`^[0-9a-f]{${width}}(,[0-9a-f]{${width}})*$`);
    assert.ok((coefficients ? list : hex).test(result) || result.startsWith('error '), result);
  } else if (/^(ln_gamma|reciprocal_center|low_ringing_offset)_batch$/.test(name)) {
    const list = /^([0-9a-f]{16}(,[0-9a-f]{16})*)?$/;
    const lengths = { ln_gamma_batch: [2, 2], reciprocal_center_batch: [2, 1], low_ringing_offset_batch: [4, 1] }[name];
    assert.equal(fields.length, lengths[0] + lengths[1] + 2);
    for (const value of fields.slice(1, 1 + lengths[0])) assert.ok(list.test(value), value);
    for (const value of fields.slice(1 + lengths[0], -1)) assert.match(value, /^(0|[1-9][0-9]*)$/);
    const result = fields.at(-1);
    assert.ok(result.startsWith('error ') || /^[0-9a-f,;]*;(none|[0-9]+:.+)$/.test(result), result);
  } else {
    assert.ok(['error_InvalidInput',
 'error_Overflow', 'error_Write'].includes(name));
    assert.equal(fields.length, name === 'error_InvalidInput' ? 4 : name === 'error_Write' ? 2 : 3);
  }
}
for (const suffix of ['', '_f32']) {
  for (const operation of ['new', 'add', 'sub', 'mul']) {
    assert.equal(counts.get(`complex_${operation}${suffix}`), suffix ? 147 : 145);
  }
}
for (const name of ['InvalidInput', 'Length', 'Overflow']) assert.equal(counts.get(`error_${name}`), 3);
assert.equal(counts.get('error_Write'), 1);
assert.equal(counts.size, 36);
// Given the transform cases, fht_scratch_len has at least three cases and an error (None).
assert.ok(counts.get('fht_scratch_len') >= 3);
assert.ok(rows.some(row => row.startsWith('fht_scratch_len\t') && row.endsWith('\tNone')));
// Given the grid cases, each function has at least three cases, errors included.
for (const name of ['log_grid', 'log_grid_f32', 'reciprocal_center', 'reciprocal_center_f32']) {
  assert.ok(counts.get(name) >= 3, name);
  assert.ok(rows.some(row => row.startsWith(`${name}\t`) && row.split('\t').at(-1).startsWith('error ')), name);
}
// Given the gamma cases, each function has at least three cases, errors included.
for (const name of ['ln_gamma', 'ln_gamma_f32']) {
  assert.ok(counts.get(name) >= 3, name);
  assert.ok(rows.some(row => row.startsWith(`${name}\t`) && row.split('\t').at(-1).startsWith('error ')), name);
}
// Given the coefficient and batch cases, each function has at least three cases, errors included.
for (const name of ['coefficients', 'coefficients_f32', 'low_ringing_offset', 'low_ringing_offset_f32',
  'ln_gamma_batch', 'reciprocal_center_batch', 'low_ringing_offset_batch']) {
  assert.ok(counts.get(name) >= 3, name);
  assert.ok(rows.some(row => row.startsWith(`${name}\t`) && row.split('\t').at(-1).startsWith('error ')), name);
}
// Given the uncertainty cases, each function has at least three cases, errors included.
for (const name of ['amplitude_phase_std', 'amplitude_phase_std_f32', 'mellin_u', 'mellin_u_f32', 'fht_u_scratch_len']) {
  assert.ok(counts.get(name) >= 3, name);
  assert.ok(rows.some(row => row.startsWith(`${name}\t`) && (row.split('\t').at(-1).startsWith('error ') || row.endsWith('\tNone'))), name);
}
console.log('PASS: encoding-and-coverage');
// Given other valid rows for every name, when an individual case is lost or repeated,
// then function presence and a total count alone cannot conceal the damage.
for (const name of counts.keys()) {
  const index = rows.findIndex(row => row.split('\t')[0] === name);
  replay(rows.filter((_, offset) => offset !== index), false, `removed-${name}`);
  replay([...rows, rows[index]], false, `duplicate-${name}`);
}
replay([...rows].reverse(), true, 'reordered');
replay([], false, 'empty');
replay([...rows, ''], false, 'blank-row');
const changedInput = [...rows];
const inputFields = changedInput[0].split('\t');
inputFields[1] = '0000000000000002,0000000000000003';
changedInput[0] = inputFields.join('\t');
replay(changedInput, false, 'changed-input');
