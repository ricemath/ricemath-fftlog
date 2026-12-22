# @ricemath/fftlog

Fast Hankel transform on a logarithmic grid (FFTLog) for JavaScript and TypeScript.
The code is Rust, built to WebAssembly. It runs in web pages and in Node.
All functions use `f64`. Results have the same bits on every platform.

Nothing is published yet. The package is built from the repository.

## Install

Build the `.wasm` file and put it next to `index.js`:

```sh
cargo build --release --target wasm32-unknown-unknown -p ricemath-fftlog-wasm
cp target/wasm32-unknown-unknown/release/ricemath_fftlog_wasm.wasm wasm/js/ricemath_fftlog.wasm
```

Then use `wasm/js/` as the package folder (`npm install ./wasm/js`).
It is an ES module with types in `index.d.ts`.

## Example

```js
import { init, lnGamma, logGrid, fht, FftlogError } from '@ricemath/fftlog';

await init(); // once, before any other call
console.log(lnGamma(5, 0));
console.log(logGrid(1, 0.25, 4));
console.log(fht(new Float64Array(8).fill(1), 0, 0.25, 0, 0));
try {
  logGrid(-1, 0.25, 4);
} catch (e) {
  if (e instanceof FftlogError) console.log(e.kind, e.argument, e.reason);
}
```

Output:

```text
[ 3.178053830347947, 0 ]
Float64Array(4) [
  0.6872892787909721,
  0.8824969025845955,
  1.1331484530668263,
  1.4549914146182013
]
Float64Array(8) [
  1, 1, 1, 1,
  1, 1, 1, 1
]
invalid-input center must be finite and positive
```

In a web page, `init()` loads `ricemath_fftlog.wasm` with `fetch`, from the folder of `index.js`.
You can pass bytes, a `WebAssembly.Module`, a `Response` or a URL instead.

## Errors

A function that rejects its input throws `FftlogError`. It has three fields:

- `kind`: `invalid-input`, `length`, `overflow`, `null` or `internal`.
- `argument`: the name of the argument, as in this page.
- `reason`: the rule that the argument breaks.

`message` is `argument: reason`. The module frees its memory after each call, also after an error.
Call `init()` first: any other call before it throws kind `internal`.

## Values

Numbers are JavaScript `number`. Lists are `number[]` or typed arrays on input, and `Float64Array` on output.
A count that can be above 2^53 is a `bigint` (`fhtScratchLen` returns one). A count argument takes `number` or `bigint` and must fit in 32 bits.

## Functions

- `init(source?)`: load the module. Returns a promise.
- `complexNew(re, im)`: returns `[re, im]`.
- `lnGamma(re, im)`: natural log of the complex gamma function, `[re, im]`.
- `reciprocalCenter(center, offset)`: the center of the partner grid, a number.
- `lowRingingOffset(mu, bias, dln, initial)`: the low-ringing offset, a number.
- `fhtScratchLen(n)`: scratch size for `n` points, a `bigint`. The package keeps its own scratch space.
- `logGrid(center, dln, n)`: `n` points of the logarithmic grid.
- `coefficients(mu, bias, n, dln, offset)`: `n / 2 + 1` complex coefficients as `re, im, re, im, ...`.
- `fht(a, mu, dln, offset, bias)`: forward transform of the values `a`.
- `ifht(a, mu, dln, offset, bias)`: inverse transform, with the same parameters.
- `memoryBytes()`: size of the module memory in bytes.

## Licence

MIT OR Apache-2.0.
