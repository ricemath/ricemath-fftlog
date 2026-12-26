// Package test: npm pack, offline install of the tarball, then load() the module and call it.
// Run after wasm/build-npm.sh: node --test wasm/tests/package.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const pkgDir = resolve(import.meta.dirname, '..', 'js');

test('npm pack, offline install and load()', async () => {
  const out = mkdtempSync(join(tmpdir(), 'fftlog-npm-'));
  const packed = execFileSync('npm', ['pack', '--json', '--pack-destination', out], { cwd: pkgDir, encoding: 'utf8' });
  const info = JSON.parse(packed)[0];
  const names = info.files.map((f) => f.path);
  for (const want of ['index.js', 'index.d.ts', 'ricemath_fftlog.wasm', 'LICENSE-MIT', 'LICENSE-APACHE']) {
    assert.ok(names.includes(want), `the tarball lacks ${want}`);
  }
  const app = mkdtempSync(join(tmpdir(), 'fftlog-app-'));
  writeFileSync(join(app, 'package.json'), '{"name":"app","private":true,"type":"module"}');
  execFileSync('npm', ['install', '--offline', '--no-audit', '--no-fund', join(out, info.filename)], { cwd: app });
  const entry = join(app, 'node_modules', '@ricemath', 'fftlog', 'index.js');
  const lib = await import(pathToFileURL(entry).href);
  await lib.init(readFileSync(join(app, 'node_modules', '@ricemath', 'fftlog', 'ricemath_fftlog.wasm')));
  const [re, im] = lib.lnGamma(1, 0);
  assert.ok(Math.abs(re) < 1e-12 && Math.abs(im) < 1e-12, 'ln Gamma(1) is 0');
});
