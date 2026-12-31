// Run focused standard-library Python tests through the test runner.
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { resolve } from 'node:path';

test('Python number forms and existing float fixtures', () => {
  const result = spawnSync('python3', ['-m', 'unittest', 'discover', '-s', 'python/tests', '-p', 'test_number_forms.py'], {
    env: { ...process.env, PYTHONPATH: resolve('python') },
    encoding: 'utf8', timeout: 55000,
  });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
