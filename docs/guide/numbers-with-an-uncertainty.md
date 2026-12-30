# Numbers with an uncertainty

## A plain call

A plain call takes values and gives values. It does not know how well you know the input.

```rust
let mut out = [0.0; 8];
fht(&a, 0.0, 0.25, 0.0, 0.0, &mut out, &mut scratch)?;
```

## Without uncertainty nothing changes

The plain functions (`fht`, `ifht`, `spherical_bessel`, `ispherical_bessel`, `mellin`) have no uncertainty argument. Their call and their output stay as they are.

An uncertain call is a second function with the suffix `_u`: `fht_u`, `ifht_u`, `spherical_bessel_u`, `ispherical_bessel_u` and `mellin_u`. Its `out` has the same bits as the plain output.

## The form of this library

This library takes an array of standard deviations beside the data. The argument `std_dev` holds either one value for all samples or one value for each sample. The call gives a second array, `out_std`, with the standard deviation of each output.

Use it when your samples have error bars and you want error bars on the result.

`std_dev` is one standard deviation of a sample, in the unit of the sample. A `std_dev` of 0 means the number is exact. A `std_dev` of all zeros gives an `out_std` of zeros.

## Example from daily work

You measured eight values with an error of 0.01 each. You want the Hankel transform and its error. The plain call and the uncertain call give the same values. The uncertain call adds the error.

```rust
//! Print the plain call and the call with an uncertainty, side by side.
//!
//! Run: `cargo run --offline --release --example uncertainty_guide`.

use std::io::Write;

use ricemath_fftlog::{Complex, Error, fht, fht_u, fht_u_scratch_len};

fn main() -> Result<(), Error> {
    let mut log = std::io::stdout();
    let a = [1.0_f64, 0.5, 0.25, 0.125, 0.1, 0.05, 0.02, 0.01];
    let n = a.len();
    let parameters = [0.0, 0.25, 0.0, 0.0];
    let mut scratch = vec![Complex::ZERO; fht_u_scratch_len(n).unwrap_or(0)];

    let mut plain = [0.0; 8];
    fht(&a, 0.0, 0.25, 0.0, 0.0, &mut plain, &mut scratch)?;

    let mut out = [0.0; 8];
    let mut std = [0.0; 8];
    fht_u(&a, &[0.01], parameters, &mut out, &mut std, &mut scratch)?;
    writeln!(log, "plain[0]    = {:.6}", plain[0]).ok();
    writeln!(log, "with[0]     = {:.6} +- {:.6}", out[0], std[0]).ok();
    writeln!(
        log,
        "same values = {}",
        plain
            .iter()
            .zip(&out)
            .all(|(p, o)| p.to_bits() == o.to_bits())
    )
    .ok();

    fht_u(&a, &[0.0], parameters, &mut out, &mut std, &mut scratch)?;
    writeln!(
        log,
        "exact: max std = {:.1}",
        std.iter().fold(0.0_f64, |m, v| m.max(*v))
    )
    .ok();

    let bad = fht_u(&a, &[-1.0], parameters, &mut out, &mut std, &mut scratch);
    writeln!(log, "negative std_dev: {bad:?}").ok();
    Ok(())
}
```

The output of this example is checked by the gate:

```text
plain[0]    = 0.014492
with[0]     = 0.014492 +- 0.009903
same values = true
exact: max std = 0.0
negative std_dev: Err(InvalidInput { name: "std_dev", reason: "must be finite and not negative" })
```

## A warning and an unavailable result

No function of this library gives a warning. A result is available or it is an error. A `std_dev` that is negative, not finite or of the wrong length gives `Error::InvalidInput` or `Error::Length` with the name `std_dev`. An error leaves `out` and `out_std` unchanged.

## Inputs that depend on each other

The functions assume that the errors of the samples are independent. They do not take a covariance matrix. `mellin_u` gives, for each output, the variance of the real part, the variance of the imaginary part and their covariance.

## The method

The transforms are linear, `y = A x`. So `var(y_k) = sum_j (A_kj std_dev_j)^2` is exact, not a first-order estimate. Only `amplitude_phase_std` uses a first-order rule: it turns the variances of a real and an imaginary part into those of an amplitude and a phase.

## Exact settings and measured settings

The settings `mu`, `dln`, `offset` and `bias` are exact numbers. Only the samples carry `std_dev`.
