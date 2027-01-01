// Static checks run before Blood can compile a workspace.
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { join, relative, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

// Keep strings as single tokens; discard line and nested block comments.
function tokens(text) {
  const out = [];
  let offset = 0;
  while (offset < text.length) {
    if (/\s/.test(text[offset])) { offset++; continue; }
    if (text.startsWith('//', offset)) {
      const end = text.indexOf('\n', offset);
      offset = end < 0 ? text.length : end + 1;
    } else if (text.startsWith('/*', offset)) {
      let depth = 1;
      offset += 2;
      while (offset < text.length && depth) {
        if (text.startsWith('/*', offset)) { depth++; offset += 2; }
        else if (text.startsWith('*/', offset)) { depth--; offset += 2; }
        else offset++;
      }
      assert.equal(depth, 0, 'unclosed block comment');
    } else {
      const token = /^(?:"(?:\\.|[^"\\])*"|[A-Za-z_][A-Za-z_0-9]*|[0-9]+|.)/s.exec(text.slice(offset))[0];
      out.push(token);
      offset += token.length;
    }
  }
  return out;
}

function sources(folder) {
  return readdirSync(folder, { withFileTypes: true }).flatMap(entry => {
    const path = join(folder, entry.name);
    if (entry.name === '.blood') return [];
    return entry.isDirectory() ? sources(path) : entry.name.endsWith('.blood') ? [path] : [];
  });
}

export function validateWorkspace(root) {
  const version = /^version\s*=\s*"([^"]+)"/m.exec(readFileSync(join(root, 'Cargo.toml'), 'utf8'))?.[1];
  assert.ok(version, 'Cargo.toml: missing package version');
  for (const name of ['blood/workspace.blood', 'blood/fftlog/package.blood', 'blood/check/package.blood']) {
    assert.ok(readFileSync(join(root, name), 'utf8').length, `${name}: missing manifest`);
  }
  let count = 0;
  for (const path of sources(join(root, 'blood'))) {
    const name = relative(root, path).replaceAll('\\', '/');
    const code = tokens(readFileSync(path, 'utf8'));
    const fail = message => { throw new Error(`${name}: ${message}`); };
    const field = key => code.some((token, index) => token === key && code[index + 1] === ':');
    const value = key => code[code.findIndex((token, index) => token === key && code[index + 1] === ':') + 2];
    if (code.includes('extern')) fail('extern is forbidden');
    if (name.endsWith('/package.blood') && field('ffi')) fail('ffi is forbidden');
    if (name === 'blood/workspace.blood' && value('toolchain') !== '"0.0.25"') {
      fail('pin toolchain to 0.0.25');
    }
    if (name === 'blood/fftlog/package.blood') {
      if (value('version') !== JSON.stringify(version)) fail('version differs from Cargo.toml');
      const caps = code.findIndex(token => token === 'caps');
      if (caps < 0 || code.slice(caps, caps + 4).join('') !== 'caps:[]') fail('caps must be []');
      if (field('deps') || field('test_deps')) fail('dependencies are forbidden');
    }
    if (name.startsWith('blood/fftlog/')) {
      const plain = code.map(token => token.startsWith('"') ? '""' : token).join(' ');
      const testFile = /(?:^|\/)\w+_tests?\.blood$/.test(name);
      if (!testFile && /\bstd\s*\.\s*sys\s*\./.test(plain)) fail('non-test std.sys access is forbidden');
      const forbidden = 'exp|exp2|expm1|ln|log1p|log2|log10|pow|sin|cos|sin_cos|tan|asin|acos|atan|atan2|sinh|cosh|tanh|cbrt|hypot|erf|erfc';
      if (new RegExp(`\\.\\s*(?:${forbidden})\\s*\\(`).test(plain)
          || new RegExp(`\\bstd(?:\\s*\\.\\s*\\w+)*\\s*\\.\\s*(?:${forbidden})\\b`).test(plain)) {
        fail('standard-library math is forbidden');
      }
    }
    count += code.filter((token, index) => token === 'test' && code[index + 1]?.startsWith('"')).length;
  }
  assert.ok(count > 0, 'blood/: no tests discovered');
  return count;
}

export function validateSummary(text, count) {
  assert.ok(count > 0, 'Blood test count must be positive');
  const summaries = [...text.matchAll(/\bpicked=(\d+)\b[^\r\n]*/g)];
  assert.equal(summaries.length, 1, 'Blood must report one test summary');
  const summary = summaries[0][0];
  for (const key of ['picked', 'executed', 'passed', 'failed', 'skipped', 'refused']) {
    const values = [...summary.matchAll(new RegExp(`\\b${key}=(\\d+)\\b`, 'g'))];
    assert.equal(values.length, 1, `Blood summary needs ${key}`);
    assert.equal(Number(values[0][1]), ['picked', 'executed', 'passed'].includes(key) ? count : 0,
      `Blood ${key} does not match the discovered tests`);
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  try {
    if (process.argv[2] === '--summary') validateSummary(readFileSync(0, 'utf8'), Number(process.argv[3]));
    else console.log(validateWorkspace(resolve(process.argv[2] ?? '.')));
  } catch (error) {
    console.error(`ERROR: ${error.message}`);
    process.exitCode = 1;
  }
}
