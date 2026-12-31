// Run the affected Python package tests through the focused test runner.
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { resolve } from 'node:path';

for (const name of ['test_number_forms', 'test_fftlog', 'test_uncertainty',
                    'test_batch', 'test_assistant', 'test_wheel_contract']) {
  test(name, () => {
    const result = spawnSync('python3', ['-m', 'unittest', name], {
      cwd: resolve('python/tests'),
      env: { ...process.env, PYTHONPATH: resolve('python') },
      encoding: 'utf8', timeout: 55000,
    });
    assert.equal(result.status, 0, result.stdout + result.stderr);
  });
}
