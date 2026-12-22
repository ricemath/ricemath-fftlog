# pyrmathfftlog

Fast Hankel transform on a logarithmic grid (FFTLog) for Python.
It also gives the low-ringing offset and the complex log-gamma function.
It calls the C library of `ricemath-fftlog` through `ctypes`.
It has no dependency. It needs Python 3.10 or later. Results are the same on every platform.

Nothing is published yet.

## Install

Build the C library, then install the package. The wheel holds the library in `pyrmathfftlog/_lib/`.

```
cargo build --release --manifest-path capi/Cargo.toml
pip install ./python
```

From a source tree, the package finds `target/release`. Set `RICEMATH_FFTLOG_LIB` to use another library file.

## Example

```python
import pyrmathfftlog as fl

print(fl.ln_gamma(5 + 0j))
print(fl.log_grid(1.0, 0.5, 3))
try:
    fl.log_grid(-1.0, 0.5, 4)
except fl.FftlogError as err:
    print(err.kind, err.name, err.reason)
```

Output:

```
(3.178053830347947+0j)
[0.6065306597126334, 1.0, 1.6487212707001282]
invalid-input center must be finite and positive
```

## How to read an error

An error is `FftlogError`. It is also a `ValueError`.
An error of kind `overflow` is `FftlogOverflowError`. It is also an `OverflowError`.
Each error has three fields:

- `kind`: `invalid-input`, `length`, `overflow`, `null` or `internal`.
- `name`: the name of the argument that failed.
- `reason`: the rule that the argument broke.

## Functions

Each function has the Rust name and the Rust argument names. Use keyword arguments if you like.
Each function has type hints and a docstring with units and an example.
A function returns `int`, `float`, `bool`, `complex` or `list`. Buffers are not visible.
The Rust crate has no `next_...` function, so the package has no iterator function.

- `new(re, im)`: a complex number.
- `ln_gamma(z)`: log of the complex gamma function.
- `coefficients(mu, bias, n, dln, offset)`: list of `n // 2 + 1` complex coefficients.
- `low_ringing_offset(mu, bias, dln, initial)`: the offset in ln units.
- `fht_scratch_len(n)`: the scratch size in complex items.
- `fht(a, mu, dln, offset, bias)`: the forward transform, a list of floats.
- `ifht(a, mu, dln, offset, bias)`: the inverse transform.
- `log_grid(center, dln, n)`: the grid points.
- `reciprocal_center(center, offset)`: the center of the partner grid.
- `from_f64(v)`, `to_f64(v)`, `is_finite(v)`, `ln(v)`, `atan2(v, x)`, `hypot(v, y)`: float helpers.

The package uses `float` (f64). It is thread-safe: you can call it from many threads.

## Tests

`python3 python/tests/run.py` runs the tests. They replay the fixtures and call from 4 threads.

## Licence

MIT OR Apache-2.0.
