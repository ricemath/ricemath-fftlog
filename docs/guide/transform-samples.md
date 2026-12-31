# Transform samples

Use `fht` to transform samples on a logarithmic grid for all wave numbers.
Its convention is `A(k) = k integral a(r) J_mu(k r) dr`.
With radii in meters and wave numbers in inverse meters, `A` has the unit of `a`.

```rust
use ricemath_fftlog::{Complex, Error, fht, fht_scratch_len};
fn main() -> Result<(), Error> {
    let a = [1.0_f64, 0.5, 0.25, 0.125, 0.1, 0.05, 0.02, 0.01]; // V
    let mut out = [0.0; 8];
    let mut scratch = [Complex::ZERO; 13];
    assert_eq!(fht_scratch_len(a.len()), Some(scratch.len()));
    fht(&a, 0.0, 0.25, 0.0, 0.0, &mut out, &mut scratch)?;
    println!("first = {:.6} V; count = {}", out[0], out.len());
    Ok(())
}
```

```python
from pyrmathfftlog import fht
a = [1.0, 0.5, 0.25, 0.125, 0.1, 0.05, 0.02, 0.01]  # V
out = fht(a, 0.0, 0.25, 0.0, 0.0)
print(f"first = {out[0]:.6f} V; count = {len(out)}")
```

Result in both languages:

```text
first = 0.014492 V; count = 8
```

## Inputs

| Name | Unit | Range | Outside range |
| --- | --- | --- | --- |
| `a` | V here | Nonempty, finite samples | `InvalidInput` |
| `mu`, `bias` | None | Finite; both `(mu+1 +/- bias)/2` in `(0, 1e6]` | `InvalidInput` |
| `dln` | None; natural log spacing | Positive, finite; gamma imaginary parts at most `1e6` | `InvalidInput` |
| `offset` | None; log of center product | Finite; finite frequency times offset | `InvalidInput` |
| `out` | V here | At least `a.len()` items | `Length` |
| `scratch` | Complex work items | At least `fht_scratch_len(a.len())` | `Length` |

## Errors

Correct the named argument for `InvalidInput`, including nonfinite bias weights.
Enlarge short buffers for `Length`; Python reserves its own buffers.
For `Overflow`, reduce extreme sample values, bias, or transform size.
Rust leaves `out` unchanged on error.
Python raises `FftlogError` or `FftlogOverflowError`.

## Pitfalls

This convention includes a factor of `k`; check your integral's weights.
These samples use spacing `0.25` and offset zero; choose a radius center separately.
Use the same spacing and offset to make the partner grid.
Even lengths use only the real part of the Nyquist coefficient.
`f32` has less precision and range; this example uses `f64`.
Empty input, NaN, infinity, and zero spacing are errors.

## Related

See [make a grid](make-a-logarithmic-grid.md), [undo a transform](undo-a-transform.md),
[reduce ringing](reduce-ringing.md), and [error bars](numbers-with-an-uncertainty.md).
See [`fht`](../pages/functions.md#fht), [`fht_scratch_len`](../pages/functions.md#fht_scratch_len),
and the [transform specification](../../spec/fht.yaml).
