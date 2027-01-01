// Given Bessel source ports, when inspected, then the API stays private and replay is exact.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
const read = name => readFileSync(new URL(name, import.meta.url), 'utf8');
test('private Bessel ports retain source notices and exact native replay', { timeout: 1000 }, () => {
  for (const module of ['j0', 'j1']) {
    const source = read(`fftlog/math_${module}.blood`);
    assert.match(source, /Copyright \(C\) 1993 by Sun Microsystems/);
    assert.match(source, /provided that this notice/);
    assert.doesNotMatch(source, /pub fn/);
    const omitted = module.replace('j', 'y');
    assert.ok(source.startsWith(`// Not ported: ${omitted}:`));
    assert.match(source, /input=8000000000000001 Blood=fff8000000000000 libm=7ff8000000000000/);
    assert.ok(!source.includes(`fn ${omitted}_f64(`));
    for (const name of [module]) {
      assert.ok(source.includes(`priv fn ${name}_f64(`));
      assert.ok(read(`fftlog/math_${module}_tests.blood`).includes(`"${name}"`));
    }
  }
  assert.match(read('../PROVENANCE.d/bessel-base.libm2018.md'), /libm 0.2.16.*j0.rs.*j1.rs/);
  assert.match(read('../NOTICE'), /private Blood Bessel functions/);
  const gate = read('gate.sh');
  assert.ok(gate.includes('blood_table bessel | cmp -'));
  assert.ok(gate.includes('BLOOD_BESSEL_TABLE='));
  assert.ok(gate.includes('node --test blood/bessel_tests.mjs'));
});
