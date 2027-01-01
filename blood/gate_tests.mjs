// Given disposable workspaces, when checked, then native restrictions are enforced.
import assert from 'node:assert/strict';
import { cpSync, mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';
import { validateWorkspace, validateSummary } from './validate.mjs';

const root = resolve(import.meta.dirname, '..');
function variant(change, message) {
  const temporary = mkdtempSync(join(tmpdir(), 'blood-restrictions-'));
  try {
    cpSync(join(root, 'blood'), join(temporary, 'blood'), {
      recursive: true, filter: path => !path.split('/').includes('.blood'),
    });
    cpSync(join(root, 'Cargo.toml'), join(temporary, 'Cargo.toml'));
    change(temporary);
    if (message) assert.throws(() => validateWorkspace(temporary), message);
    else assert.ok(validateWorkspace(temporary) > 0);
  } finally {
    rmSync(temporary, { recursive: true, force: true });
  }
}
function replace(base, path, before, after) {
  const file = join(base, path);
  const text = readFileSync(file, 'utf8');
  assert.ok(text.includes(before), before);
  writeFileSync(file, text.replace(before, after));
}

test('native package restrictions name the offending file', { timeout: 10000 }, () => {
  variant(() => {});
  variant(base => replace(base, 'blood/fftlog/package.blood', 'caps: []', 'nothing: []'), /fftlog\/package.blood/);
  for (const [path, before, after, message] of [
    ['blood/workspace.blood', 'toolchain:', 'unpinned:', /workspace.blood/],
    ['blood/workspace.blood', '0.0.25', '0.0.24', /workspace.blood/],
    ['blood/fftlog/package.blood', '0.1.0', '9.9.9', /fftlog\/package.blood/],
    ['blood/fftlog/package.blood', 'caps: []', 'caps: [.Fs]', /fftlog\/package.blood/],
    ...['deps', 'test_deps', 'ffi'].map(key => [
      'blood/fftlog/package.blood', 'caps: []', `caps: [], ${key}: []`, /fftlog\/package.blood/,
    ]),
    ['blood/check/package.blood', 'name: "check"', 'ffi: [], name: "check"', /check\/package.blood/],
  ]) variant(base => replace(base, path, before, after), message);
  const forbidden = 'exp exp2 expm1 ln log1p log2 log10 pow sin cos sin_cos tan asin acos atan atan2 sinh cosh tanh cbrt hypot erf erfc'.split(' ');
  for (const source of [
    'extern service Foreign {}', 'extern fn foreign() {}',
    '/* comment */ extern fn foreign() {}',
    'fn access() needs { std /* gap */ . sys . Fs } {}',
    'fn access() needs { std.sys.Fs } {}',
    ...forbidden.map(name => `fn bad() { std.math.${name} /* gap */ (1.0) }`),
    'use std.math.exp as hidden',
  ]) variant(base => writeFileSync(join(base, 'blood/fftlog/probe.blood'), source), /probe.blood/);
  variant(base => {
    writeFileSync(join(base, 'blood/fftlog/probe.blood'),
      '// extern fn x() {}\n/* ffi: [] /* nested */ std.sys.Fs */\nfn note() { "extern std.sys.Fs" }');
  });
  variant(base => writeFileSync(join(base, 'blood/check/probe.blood'), 'extern fn foreign() {}'), /check\/probe.blood/);
  variant(base => {
    mkdirSync(join(base, 'blood/extra'));
    writeFileSync(join(base, 'blood/extra/package.blood'), 'Package { ffi: [] }');
  }, /extra\/package.blood/);
});

test('test totals must prove every test executed', { timeout: 1000 }, () => {
  const summary = 'picked=3 executed=3 passed=3 failed=0 skipped=0 refused=0';
  validateSummary(summary, 3);
  for (const text of ['', summary.replace('picked=3', 'picked=2'),
    summary.replace('executed=3', 'executed=0 cached=3'),
    summary.replace('passed=3', 'passed=2'),
    ...['failed', 'skipped', 'refused'].map(key => summary.replace(`${key}=0`, `${key}=1`)),
    `${summary}\n${summary}`,
  ]) assert.throws(() => validateSummary(text, 3));
  assert.throws(() => validateSummary(summary, 0));
});

test('missing compiler fails without a skip or pass', { timeout: 1000 }, () => {
  const result = spawnSync('/bin/bash', ['blood/gate.sh'], {
    cwd: root, env: { PATH: '/nonexistent' }, encoding: 'utf8', timeout: 900,
  });
  assert.ifError(result.error);
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /MISSING TOOL: blood/);
  assert.doesNotMatch(result.stdout, /skip|pass/i);
});

test('Blood scope mapping and gate order remain explicit', { timeout: 1000 }, () => {
  const scope = readFileSync(join(root, 'tools/gate_scope.py'), 'utf8');
  assert.ok(scope.includes('"blood": (r"Blood", ("blood/",), ("blood",)),'));
  const directory = join(root, 'tools/gate.d');
  const parts = readdirSync(directory).filter(name => /^\d\d-.*\.sh$/.test(name)).sort();
  const steps = parts.flatMap(name => [...readFileSync(join(directory, name), 'utf8')
    .matchAll(/^step "([^"]+)"/gm)].map(match => ({ name, title: match[1] })));
  const indices = steps.flatMap((step, index) => step.title.startsWith('Blood') ? [index] : []);
  assert.equal(indices.length, 1);
  const index = indices[0];
  assert.ok(steps.slice(index + 1).some(step => /Repository pages/.test(step.title)));
  assert.ok(!steps.slice(index + 1).some(step => /^(Go|Ada|Java|Excel|Python|Perl|Kotlin|PHP|Swift|Visual Basic|C#|XLL|wasm)\b/.test(step.title)));
  assert.ok(Number(steps[index].name.slice(0, 2)) > 64);
  const fault = readFileSync(join(root, 'blood/COMPILER-BUGS.md'), 'utf8');
  assert.ok(fault.startsWith('# Blood compiler faults\n'));
  assert.ok(!fault.includes('<!-- user-page -->'));
});
