// Check the Excel consumers after a change to the JavaScript exports.
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';

const root = new URL('../../../', import.meta.url);
const result = spawnSync(process.execPath, [
  '--experimental-strip-types', '--test',
  'excel/tests/dispatch.test.ts', 'excel/tests/replay.test.ts',
], {
  cwd: fileURLToPath(root),
  env: {...process.env, RICEMATH_FFTLOG_WASM: fileURLToPath(new URL('../ricemath_fftlog.wasm', import.meta.url))},
  encoding: 'utf8',
  timeout: 55000,
});
process.stdout.write(result.stdout ?? '');
process.stderr.write(result.stderr ?? '');
assert.equal(result.status, 0, result.error?.message);
