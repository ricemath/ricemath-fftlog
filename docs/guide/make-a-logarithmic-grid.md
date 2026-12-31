# Make a logarithmic grid

Use `log_grid` for radii with a fixed ratio between neighbours.
Use `reciprocal_center` for the center of the wave-number grid.
Here radii use meters (m), so wave numbers use inverse meters (1/m).

```rust
use ricemath_fftlog::{Error, log_grid, reciprocal_center};
fn main() -> Result<(), Error> {
    let mut r = [0.0_f64; 3];
    log_grid(2.0, 0.5, &mut r)?; // center in m; spacing is dimensionless
    let k_center = reciprocal_center(2.0_f64, 0.0)?;
    for radius in r { println!("{radius:.6} m"); }
    println!("{k_center:.6} 1/m");
    Ok(())
}
```

```python
from pyrmathfftlog import log_grid, reciprocal_center
r = log_grid(2.0, 0.5, 3)  # center in m; spacing is dimensionless
k_center = reciprocal_center(2.0, 0.0)
for radius in r:
    print(f"{radius:.6f} m")
print(f"{k_center:.6f} 1/m")
```

Result in both languages:

```text
1.213061 m
2.000000 m
3.297443 m
0.500000 1/m
```

## Inputs

| Name | Unit | Range | Outside range |
| --- | --- | --- | --- |
| `center` | m | Finite and positive | `InvalidInput` |
| `dln` | None; natural log of neighbour ratio | Finite and positive | `InvalidInput` |
| `out` / Python `n` | Points | Nonempty / positive count | `Length` / input error |
| `offset` | None; log of center product | Finite | `InvalidInput` |

## Errors

Correct the named input for `InvalidInput` or an empty buffer for `Length`.
For `Overflow`, reduce the span or move the center so every point fits.
Rust leaves the grid buffer unchanged on error.
Python raises `FftlogError` or `FftlogOverflowError`.

## Pitfalls

`dln` is not a distance or a base-ten logarithm.
Only an odd-length grid has a sample exactly at its center.
An `f32` grid can overflow or round to zero sooner than an `f64` grid.
Zero, negative values, NaN, and infinity are not valid centers or spacings.

## Related

See [transform samples](transform-samples.md) and [reduce ringing](reduce-ringing.md).
The [grid specification](../../spec/grid.yaml) gives the formula and limits.
See [`log_grid`](../pages/functions.md#log_grid) and [`reciprocal_center`](../pages/functions.md#reciprocal_center).
