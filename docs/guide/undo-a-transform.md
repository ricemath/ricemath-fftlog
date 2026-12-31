# Undo a transform

Use `ifht` with the same order, spacing, offset, and bias as `fht`.
It recovers the input samples from the discrete transform.
Here samples and results use volts (V); radius and wave number have reciprocal units.

```rust
use ricemath_fftlog::{Complex, Error, fht, fht_scratch_len, ifht};
fn main() -> Result<(), Error> {
    let a = [1.0_f64, 0.5, 0.25, 0.125, 0.1, 0.05, 0.02, 0.01]; // V
    let mut transformed = [0.0; 8];
    let mut recovered = [0.0; 8];
    let mut scratch = [Complex::ZERO; 13];
    assert_eq!(fht_scratch_len(a.len()), Some(scratch.len()));
    fht(&a, 0.0, 0.25, 0.0, 0.0, &mut transformed, &mut scratch)?;
    ifht(&transformed, 0.0, 0.25, 0.0, 0.0, &mut recovered, &mut scratch)?;
    for value in recovered { println!("{value:.6} V"); }
    Ok(())
}
```

```python
from pyrmathfftlog import fht, ifht
a = [1.0, 0.5, 0.25, 0.125, 0.1, 0.05, 0.02, 0.01]  # V
transformed = fht(a, 0.0, 0.25, 0.0, 0.0)
recovered = ifht(transformed, 0.0, 0.25, 0.0, 0.0)
for value in recovered:
    print(f"{value:.6f} V")
```

Result in both languages:

```text
1.000000 V
0.500000 V
0.250000 V
0.125000 V
0.100000 V
0.050000 V
0.020000 V
0.010000 V
```

## Inputs

| Name | Unit | Range | Outside range |
| --- | --- | --- | --- |
| `a` | V here | Nonempty, finite transformed samples | `InvalidInput` |
| `mu`, `bias` | None | Finite; both `(mu+1 +/- bias)/2` in `(0, 1e6]` | `InvalidInput` |
| `dln` | None | Positive, finite; gamma imaginary parts at most `1e6` | `InvalidInput` |
| `offset` | None | Finite phase product; inverse coefficients nonzero | `InvalidInput` |
| `out`, `scratch` | V / complex work items | At least `a.len()` / `fht_scratch_len(a.len())` | `Length` |

## Errors

Correct the named input for `InvalidInput`; bias weights must also be finite.
For zero inverse coefficients, choose a low-ringing offset before the forward call.
Enlarge short Rust buffers for `Length`; Python manages buffers.
For `Overflow`, reduce extreme values, bias, or size. Rust leaves `out` unchanged.
Python raises `FftlogError` or `FftlogOverflowError`.

## Pitfalls

Changing any setting between calls changes the inverse problem.
Floating-point recovery is rounded; printed equality is not bit equality.
`f32` has less precision and range than the `f64` example.
Empty input and nonfinite samples are errors, as in the forward call.

## Related

See [transform samples](transform-samples.md) and [reduce ringing](reduce-ringing.md).
See [`ifht`](../pages/functions.md#ifht) and the [transform specification](../../spec/fht.yaml).
