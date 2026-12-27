# Methods: gamma

## ln_gamma

**Calculates:** the continuous logarithm of the gamma function of a complex number `z = x + i y`.

**Equation:** `ln gamma(z) = ln gamma(z + 1) - ln z` (the recurrence), and for large `|z|` the Stirling series
`ln gamma(z) = (z - 1/2) ln z - z + (1/2) ln(2 pi) + sum_(k=1)^7 B(2k) / (2k (2k - 1)) z^(-(2k - 1))`,
with `B(2k)` the Bernoulli numbers. `z` has no unit.

**Steps the code does:**
1. Check the range. The real part must be above 0 and at most 1e6; the imaginary part must be within -1e6 and 1e6.
2. While `|z| < 10`: add `ln z` to a running shift and add 1 to the real part of `z`.
3. With the shifted `z`, compute `1 / z` and `1 / z^2`. Add the seven series terms with a constant `over / under` for each term, using a running power of `1 / z^2`.
4. Result: `(z - 1/2) ln z - z + series + 0.9189385332046728 - shift`, where the constant is `(1/2) ln(2 pi)`.

**Valid range and errors:** `Error::InvalidInput` for a real part not above 0, a part above 1e6 in size, or a part that is not a number. The imaginary part of the result comes from the continuous complex logarithm, so it is not reduced to `-pi..=pi`.

**Source:** the Stirling series (see-also, `wiki-stirling`, not read). The seven coefficients are fixed numbers in the code; they are not traced to a source that was read, so the function stays in the gap list.

## ln_gamma_split

**Calculates:** the internal two-part form of `ln gamma(z)`: the real and imaginary parts, each as `hi + lo` of two `f64`, with an absolute error of at most `1e-17 (1 + |part|)` in the imaginary part. `coefficients` and `low_ringing_offset` use it.

**Equation:** the same recurrence and Stirling series as `ln_gamma`, with the sum and product steps done on two-part numbers (`two_sum`, and `two_prod` by a fused multiply-add). For `ln z = L + i theta`: `Im = (x - 1/2) theta + y L - y + Im(series) - Im(shift)`, and `Re = (x - 1/2) L - y theta - x + Re(series) + (1/2) ln(2 pi) - Re(shift)`.

**Steps the code does:**
1. Multiply `z, z + 1, ...` (until `|z| >= 14`) in two-part complex numbers. The `f64` sum of the angles chooses the multiple of `2 pi` of the angle of the product.
2. Angle with a second part: take `t = atan2(y, x)` in `f64`, find `sin t` and `cos t` by Taylor series in two parts, then `theta = t + b / a` with `a = x cos t + y sin t` and `b = y cos t - x sin t`: `b / a` is the small angle between `z` and the direction of `t`.
3. Logarithm with a second part: `L0 = (1/2) ln(|z|^2)` in `f64`, `E = exp(L0)` in two parts (reduction by `k ln 2`, Taylor series), then `L = L0 + delta / 2` with `delta = (|z|^2 - E^2) / E^2`, which is about `1e-16`, so its square is negligible.
4. Series: start size 14 instead of 10. The first dropped term is `B(16) / (16 * 15) |z|^-15`, below `1e-19`, and the series sum itself is in `f64` because its terms are below `1e-1` of the result and its error is below `1e-18`.
5. The complete phase of `coefficients` is reduced by a multiple of `2 pi` (two parts) before `sin` and `cos`. `y = 2 pi m / (n dln)` is formed with two parts.

**Valid range and errors:** the range of `ln_gamma`.

**Source:** two-part (double-double) arithmetic with error-free sums and products; no source read. Test: the unit test `split_matches_mpmath_oracle` in `src/gamma.rs` with 40 points of `tests/sverif/generated/gamma_split.tsv` (60-digit mpmath, `tools/gamma_split/gen_points.py`).
