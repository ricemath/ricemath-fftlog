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
