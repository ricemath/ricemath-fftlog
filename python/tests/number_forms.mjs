// Run the affected Python package tests through the focused test runner.
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { resolve } from 'node:path';

test('Python number forms and affected package tests', () => {
  const result = spawnSync('python3', [
    '-m', 'unittest', 'discover', '-s', 'python/tests', '-p', 'test_*.py',
  ], {
    env: { ...process.env, PYTHONPATH: resolve('python') },
    encoding: 'utf8', timeout: 55000,
  });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
