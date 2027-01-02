# ricemath-fftlog

**Languages:** [Rust](https://github.com/ricemath/ricemath-fftlog/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fftlog/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fftlog/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fftlog/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fftlog/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fftlog/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fftlog/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fftlog/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fftlog/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fftlog/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fftlog/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fftlog/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fftlog/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-fftlog/blob/main/blood/README.md)

## Examples

Each example is a complete program in the folder `examples/`. The gate runs each one and compares its output with the text on this page.

### A round laser beam

A round laser beam has the profile `exp(-r^2/2)`, with `r` in millimetres. The Hankel transform of order 0 gives the far-field pattern. Its unit is radians per millimetre. The exact value is `exp(-k^2/2)`: 0.8825, 0.6065 and 0.1353.

<!-- example: examples/beam_profile.rs -->
```rust
//! A round laser beam has the profile `exp(-r^2/2)`, with `r` in millimetres.
//! The Hankel transform gives the far-field pattern `exp(-k^2/2)`, with `k` in radians per millimetre.

use ricemath_fftlog::hankel_ogata;
use std::io::Write;

fn main() -> Result<(), ricemath_fftlog::Error> {
    let mut o = std::io::stdout().lock();
    let io = |_| ricemath_fftlog::Error::Write;
    for k in [0.5, 1.0, 2.0] {
        let (value, _error) = hankel_ogata(|r| (-0.5 * r * r).exp(), 0, k, 2000, 0.005)?;
        writeln!(o, "k = {k:.1} rad/mm: {value:.4}").map_err(io)?;
    }
    Ok(())
}
```

Output:

```text
k = 0.5 rad/mm: 0.8825
k = 1.0 rad/mm: 0.6065
k = 2.0 rad/mm: 0.1353
```

### A grid of frequencies

A spectrum is sampled on a log grid of five frequencies in hertz. The step is a factor of the square root of 10. The partner grid holds times in seconds, and its centre is 1/100 s.

<!-- example: examples/frequency_grid.rs -->
```rust
//! A spectrum is sampled on a log grid of frequencies in hertz.
//! The partner grid holds times in seconds. The centres obey `f_c * t_c = 1`.

use ricemath_fftlog::{log_grid, reciprocal_center};
use std::io::Write;

fn main() -> Result<(), ricemath_fftlog::Error> {
    let mut o = std::io::stdout().lock();
    let io = |_| ricemath_fftlog::Error::Write;
    let centre_hz = 100.0_f64;
    let mut grid = [0.0_f64; 5];
    log_grid(centre_hz, core::f64::consts::LN_10 / 2.0, &mut grid)?;
    for f in grid {
        writeln!(o, "{f:.3} Hz").map_err(io)?;
    }
    let centre_s = reciprocal_center(centre_hz, 0.0)?;
    writeln!(o, "partner centre: {centre_s:.4} s").map_err(io)?;
    Ok(())
}
```

Output:

```text
10.000 Hz
31.623 Hz
100.000 Hz
316.228 Hz
1000.000 Hz
partner centre: 0.0100 s
```

### A factorial that is too big

The factorial of 99 does not fit in an `f64` that you can print with care, and `ln(n!)` is easy: it is `ln_gamma(n + 1)`. The result has no unit.

<!-- example: examples/log_factorial.rs -->
```rust
//! A count of orderings is a factorial, and a big factorial overflows.
//! The logarithm does not: `ln(n!)` is `ln_gamma(n + 1)`. The result has no unit.

use ricemath_fftlog::{Complex, ln_gamma};
use std::io::Write;

fn main() -> Result<(), ricemath_fftlog::Error> {
    let mut o = std::io::stdout().lock();
    let io = |_| ricemath_fftlog::Error::Write;
    for n in [4.0_f64, 9.0, 99.0] {
        let y = ln_gamma(Complex::new(n + 1.0, 0.0))?;
        writeln!(o, "ln({n:.0}!) = {:.4}", y.re).map_err(io)?;
    }
    Ok(())
}
```

Output:

```text
ln(4!) = 3.1781
ln(9!) = 12.8018
ln(99!) = 359.1342
```


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
