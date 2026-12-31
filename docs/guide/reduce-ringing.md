# Reduce ringing at the grid ends

Use `low_ringing_offset` to choose the offset nearest your initial value.
Pass that offset to the transform and to the partner-grid calculation.
This sets the phase at the highest frequency; it does not fix every edge effect.

```rust
use ricemath_fftlog::{Error, low_ringing_offset, reciprocal_center};
fn main() -> Result<(), Error> {
    let offset = low_ringing_offset(0.0_f64, 0.0, 0.25, 0.0)?;
    let k_center = reciprocal_center(2.0_f64, offset)?; // radius center is 2 m
    assert!(k_center > 0.0); // partner center uses 1/m
    println!("offset = {offset:.6} (dimensionless)");
    Ok(())
}
```

```python
from pyrmathfftlog import low_ringing_offset, reciprocal_center
offset = low_ringing_offset(0.0, 0.0, 0.25, 0.0)
k_center = reciprocal_center(2.0, offset)  # radius center is 2 m
assert k_center > 0.0  # partner center uses 1/m
print(f"offset = {offset:.6f} (dimensionless)")
```

Result in both languages:

```text
offset = 0.032081 (dimensionless)
```

## Inputs

| Name | Unit | Range | Outside range |
| --- | --- | --- | --- |
| `mu` | None; Bessel order | Finite | `InvalidInput` |
| `bias` | None; power-law exponent | Finite; both `(mu+1 +/- bias)/2` in `(0, 1e6]` | `InvalidInput` |
| `dln` | None; natural log spacing | Positive, finite; `pi/(2*dln) <= 1e6` | `InvalidInput` |
| `initial` | None; log of center product | Finite, with finite `initial/dln` | `InvalidInput` |
| `center` for partner grid | m here | Finite and positive | `InvalidInput` |

## Errors

Correct the named argument for `InvalidInput`.
For a spacing that is too small, enlarge `dln`.
For `Overflow`, choose values whose results fit the output type.
Python raises `FftlogError` or `FftlogOverflowError`.

## Pitfalls

Offsets repeat every `dln`; the result is within `dln/2` of `initial`, apart from rounding.
An exact tie uses an even multiple of `dln`.
Keep the chosen offset for both the forward and inverse transform.
Use it in `reciprocal_center` too; zero offset gives a different partner grid.
`f32` rounds the result after the internal `f64` calculation.
NaN, infinity, zero spacing, and gamma real parts at zero are errors.

## Related

See [make a grid](make-a-logarithmic-grid.md) and [transform samples](transform-samples.md).
See [`low_ringing_offset`](../pages/functions.md#low_ringing_offset) and
[`reciprocal_center`](../pages/functions.md#reciprocal_center).
The [offset specification](../../spec/low_ringing_offset.yaml) gives the phase rule and limits.
