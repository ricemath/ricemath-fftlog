// @ricemath/fftlog: JavaScript wrapper of the WebAssembly build. Call `init()` once, then use the functions.

const DETAIL_ITEMS = 15;
const MAX_LEN = 0xffffffff;
const KINDS = ['ok', 'invalid-input', 'length', 'overflow', 'null', 'internal'];

/** An error of a function: the kind, the argument name and the reason. */
export class FftlogError extends Error {
  /**
   * @param {string} kind
   * @param {string} argument
   * @param {string} reason
   */
  constructor(kind, argument, reason) {
    super(`${argument}: ${reason}`);
    this.name = 'FftlogError';
    this.kind = kind;
    this.argument = argument;
    this.reason = reason;
  }
}

/** @type {any} */
let wasm = null;

/**
 * Load the WebAssembly module. Call it once before any other function.
 * @param {BufferSource | WebAssembly.Module | Response | Promise<Response> | URL | string} [source]
 * @returns {Promise<void>}
 */
export async function init(source) {
  if (wasm !== null) return;
  let src = source;
  if (src === undefined) src = new URL('./ricemath_fftlog.wasm', import.meta.url);
  if (src instanceof Promise) src = await src;
  /** @type {WebAssembly.Module} */
  let module;
  if (src instanceof WebAssembly.Module) {
    module = src;
  } else if (typeof Response !== 'undefined' && src instanceof Response) {
    module = await WebAssembly.compileStreaming(src);
  } else if (typeof src === 'string' || src instanceof URL) {
    const url = typeof src === 'string' ? new URL(src, import.meta.url) : src;
    const proc = /** @type {any} */ (globalThis).process;
    if (url.protocol === 'file:' && proc && proc.versions && proc.versions.node) {
      const name = 'node:fs/promises';
      const fs = await import(name);
      module = await WebAssembly.compile(await fs.readFile(url));
    } else {
      module = await WebAssembly.compileStreaming(fetch(url));
    }
  } else {
    module = await WebAssembly.compile(/** @type {BufferSource} */ (src));
  }
  wasm = (await WebAssembly.instantiate(module, {})).exports;
}

/** @returns {any} */
function api() {
  if (wasm === null) throw new FftlogError('internal', 'init', 'call init() first');
  return wasm;
}

/**
 * @param {string} name
 * @param {unknown} v
 * @returns {number}
 */
function real(name, v) {
  if (typeof v !== 'number') throw new FftlogError('invalid-input', name, 'must be a number');
  return v;
}

/**
 * @param {string} name
 * @param {unknown} v
 * @returns {number}
 */
function count(name, v) {
  if (typeof v === 'bigint') {
    if (v < 0n || v > BigInt(MAX_LEN)) throw new FftlogError('overflow', name, 'does not fit in 32 bits');
    return Number(v);
  }
  if (typeof v !== 'number' || !Number.isInteger(v) || v < 0) {
    throw new FftlogError('invalid-input', name, 'must be a non-negative integer');
  }
  if (v > MAX_LEN) throw new FftlogError('overflow', name, 'does not fit in 32 bits');
  return v;
}

/**
 * @param {string} name
 * @param {unknown} v
 * @returns {ArrayLike<number>}
 */
function numbers(name, v) {
  if (v === null || typeof v !== 'object' || typeof (/** @type {any} */ (v).length) !== 'number') {
    throw new FftlogError('invalid-input', name, 'must be an array of numbers');
  }
  const list = /** @type {ArrayLike<number>} */ (v);
  for (let i = 0; i < list.length; i += 1) {
    if (typeof list[i] !== 'number') throw new FftlogError('invalid-input', name, 'must hold only numbers');
  }
  return list;
}

/**
 * Run `body` with fresh buffers; free all of them after, also after an error.
 * @template T
 * @param {number[]} sizes items of each buffer
 * @param {(ptrs: number[], f64: () => Float64Array, detail: number) => number | void} call
 * @param {(ptrs: number[], f64: () => Float64Array) => T} read
 * @returns {T}
 */
function withBuffers(sizes, call, read) {
  const x = api();
  /** @type {Array<[number, number]>} */
  const held = [];
  try {
    const alloc = (/** @type {number} */ items) => {
      const ptr = x.rm_alloc(items);
      if (ptr === 0) throw new FftlogError('internal', 'memory', 'allocation failed');
      held.push([ptr, items]);
      return ptr;
    };
    const ptrs = sizes.map(alloc);
    const detail = alloc(DETAIL_ITEMS);
    const f64 = () => new Float64Array(x.memory.buffer);
    const status = call(ptrs, f64, detail);
    if (status !== undefined && status !== 0) {
      const bytes = new Uint8Array(x.memory.buffer, detail, DETAIL_ITEMS * 8);
      const text = (/** @type {number} */ from, /** @type {number} */ to) => {
        let end = from;
        while (end < to && bytes[end] !== 0) end += 1;
        return new TextDecoder().decode(bytes.subarray(from, end));
      };
      throw new FftlogError(KINDS[status] ?? 'internal', text(8, 40), text(40, 120));
    }
    return read(ptrs, f64);
  } finally {
    for (const [ptr, items] of held) x.rm_free(ptr, items);
  }
}

/** @param {number} ptr @returns {number} */
function idx(ptr) {
  return ptr / 8;
}

/**
 * Build a complex number as `[re, im]`.
 * @param {number} re
 * @param {number} im
 * @returns {[number, number]}
 */
export function complexNew(re, im) {
  const a = real('re', re);
  const b = real('im', im);
  return withBuffers([2], ([o], _f, d) => api().rm_complex_new(a, b, o, d), ([o], f) => {
    const m = f();
    return [m[idx(o)], m[idx(o) + 1]];
  });
}

/**
 * Natural log of the complex gamma function as `[re, im]`.
 * @param {number} re
 * @param {number} im
 * @returns {[number, number]}
 */
export function lnGamma(re, im) {
  const a = real('re', re);
  const b = real('im', im);
  return withBuffers([2], ([o], _f, d) => api().rm_ln_gamma(a, b, o, d), ([o], f) => {
    const m = f();
    return [m[idx(o)], m[idx(o) + 1]];
  });
}

/**
 * @param {number} center
 * @param {number} offset
 * @returns {number}
 */
export function reciprocalCenter(center, offset) {
  const a = real('center', center);
  const b = real('offset', offset);
  return withBuffers([1], ([o], _f, d) => api().rm_reciprocal_center(a, b, o, d), ([o], f) => f()[idx(o)] ?? NaN);
}

/**
 * @param {number} mu
 * @param {number} bias
 * @param {number} dln
 * @param {number} initial
 * @returns {number}
 */
export function lowRingingOffset(mu, bias, dln, initial) {
  const a = [real('mu', mu), real('bias', bias), real('dln', dln), real('initial', initial)];
  return withBuffers(
    [1],
    ([o], _f, d) => api().rm_low_ringing_offset(a[0], a[1], a[2], a[3], o, d),
    ([o], f) => f()[idx(o)] ?? NaN,
  );
}

/**
 * Length of the scratch space of `fht` for `n` items, as a bigint.
 * @param {number | bigint} n
 * @returns {bigint}
 */
export function fhtScratchLen(n) {
  const k = count('n', n);
  return withBuffers([1], ([o], _f, d) => api().rm_fht_scratch_len(k, o, d), ([o]) =>
    new DataView(api().memory.buffer).getBigUint64(o, true),
  );
}

/**
 * Points of the logarithmic grid.
 * @param {number} center
 * @param {number} dln
 * @param {number | bigint} n number of points
 * @returns {Float64Array}
 */
export function logGrid(center, dln, n) {
  const a = real('center', center);
  const b = real('dln', dln);
  const k = count('n', n);
  return withBuffers([k], ([o], _f, d) => api().rm_log_grid(a, b, o, k, d), ([o], f) =>
    f().slice(idx(o), idx(o) + k),
  );
}

/**
 * The `n / 2 + 1` coefficients as interleaved `re, im` values.
 * @param {number} mu
 * @param {number} bias
 * @param {number | bigint} n
 * @param {number} dln
 * @param {number} offset
 * @returns {Float64Array}
 */
export function coefficients(mu, bias, n, dln, offset) {
  const p = [real('mu', mu), real('bias', bias)];
  const k = count('n', n);
  const q = [real('dln', dln), real('offset', offset)];
  const items = 2 * (Math.floor(k / 2) + 1);
  return withBuffers(
    [items],
    ([o], _f, d) => api().rm_coefficients(p[0], p[1], k, q[0], q[1], o, d),
    ([o], f) => f().slice(idx(o), idx(o) + items),
  );
}

/**
 * @param {string} fn
 * @param {ArrayLike<number>} a
 * @param {number} mu
 * @param {number} dln
 * @param {number} offset
 * @param {number} bias
 * @returns {Float64Array}
 */
function transform(fn, a, mu, dln, offset, bias) {
  const list = numbers('a', a);
  const p = [real('mu', mu), real('dln', dln), real('offset', offset), real('bias', bias)];
  const n = list.length;
  if (n > MAX_LEN) throw new FftlogError('overflow', 'a', 'does not fit in 32 bits');
  return withBuffers(
    [n, n],
    ([i, o], f, d) => {
      f().set(Array.from(list), idx(i));
      return api()[fn](i, n, p[0], p[1], p[2], p[3], o, d);
    },
    ([, o], f) => f().slice(idx(o), idx(o) + n),
  );
}

/**
 * Forward Hankel transform on a logarithmic grid.
 * @param {ArrayLike<number>} a
 * @param {number} mu
 * @param {number} dln
 * @param {number} offset
 * @param {number} bias
 * @returns {Float64Array}
 */
export function fht(a, mu, dln, offset, bias) {
  return transform('rm_fht', a, mu, dln, offset, bias);
}

/**
 * Inverse of `fht` with the same parameters.
 * @param {ArrayLike<number>} a
 * @param {number} mu
 * @param {number} dln
 * @param {number} offset
 * @param {number} bias
 * @returns {Float64Array}
 */
export function ifht(a, mu, dln, offset, bias) {
  return transform('rm_ifht', a, mu, dln, offset, bias);
}

/** Number of 8-byte items now held by the module memory (for leak checks). @returns {number} */
export function memoryBytes() {
  return api().memory.buffer.byteLength;
}
