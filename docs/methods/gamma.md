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
