// Given the remaining sources, when inspected, then ports stay private and replay stays exact.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
const read = name => readFileSync(new URL(name, import.meta.url), 'utf8');

test('remaining private math implementations and attribution', { timeout: 1000 }, () => {
  for (const name of ['jn', 'logf', 'sinh', 'tanh']) {
    const text = read(`fftlog/math_${name}.blood`);
    assert.doesNotMatch(text, /pub fn/);
    assert.match(text, /Ported to Blood from libm 0.2.16/);
    assert.ok(text.includes(`priv fn ${name === 'logf' ? 'log_f32' : `${name}_f64`}(`));
    if (['jn', 'logf'].includes(name)) {
      assert.match(text, /Copyright \(C\) 1993 by Sun Microsystems/);
      assert.match(text, /provided that this notice/);
    }
    assert.ok(read(`fftlog/math_${name}_tests.blood`).includes(`"${name}"`));
    assert.ok(read('../PROVENANCE.d/remaining-math.libm2018.md').includes(`${name}.rs`));
  }
  assert.match(read('../NOTICE'), /math_jn.blood/);
});

test('complete deterministic math replay and guardrails', { timeout: 1000 }, () => {
  const gate = read('gate.sh');
  assert.ok(gate.includes('blood_table remaining | cmp -'));
  assert.ok(gate.includes('BLOOD_REMAINING_TABLE='));
  assert.ok(gate.includes('node --test blood/remaining_math_tests.mjs'));
  for (const retained of ['trig', 'atanlog', 'exp', 'bessel']) {
    assert.ok(gate.includes(`blood_table ${retained} | cmp -`));
  }
  const replay = read('fftlog/math_remaining_tests.blood');
  assert.ok(replay.includes('actual != want'));
  assert.ok(replay.includes('seen.len() < 2000'));
  assert.ok(read('check/remaining_tests.blood').includes('remaining_records'));
  assert.ok(gate.includes('ulimit -v 8388608'));
  assert.ok(gate.includes('BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1'));
});

test('remaining math omissions retain the recorded dependency decisions', { timeout: 1000 }, () => {
  for (const [module, omitted] of [['j0', 'y0'], ['j1', 'y1']]) {
    const source = read(`fftlog/math_${module}.blood`);
    assert.ok(source.startsWith(`// Not ported: ${omitted}:`));
    assert.match(source, /input=8000000000000001 Blood=fff8000000000000 libm=7ff8000000000000/);
    assert.ok(!source.includes(`fn ${omitted}_f64(`));
  }
  const jn = read('fftlog/math_jn.blood');
  assert.ok(jn.startsWith('// Not ported: yn: required y0 and y1 dependencies are omitted'));
  assert.ok(!jn.includes('fn yn_f64('));
  for (const name of ['logf', 'sinh', 'tanh']) {
    assert.doesNotMatch(read(`fftlog/math_${name}.blood`), /Not ported:/);
  }
});
