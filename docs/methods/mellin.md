# Methods: mellin

## mellin_scratch_len

**Calculates:** the scratch length (in `Complex` items) that `mellin` and `inverse_mellin` need for `n` samples.

**Equation:** `n + W(n)`, with `W(n)` the work length of the private FFT.

**Steps:** a checked sum; `None` when it does not fit in `usize`.

**Source:** a definition (a helper).

## mellin

**Calculates:** samples of the Mellin transform `M(c + i t) = integral a(x) x^(c - 1) dx` on the line with real part `c`.

**Derivation:** put `x = exp(u)`. Then `dx = x du` and `M = integral a(exp u) exp(c u) du`. Sample `u_j = (j - (n - 1)/2) dln` and use the rectangle rule: `M(c + i t) ~ dln * sum_j a_j exp(c u_j) exp(i t u_j)`. Choose `t_m = 2 pi m / (n dln)`. Then `t_m u_j = 2 pi m j / n - pi m (n - 1) / n`, so the sum is a discrete Fourier sum times the phase `exp(-i pi m (n - 1) / n)`. `a_j` is the value at `x_j = exp(u_j)`. The unit of `M` is the unit of `a` times the unit of `x^c`.

**Steps the code does:**
1. Check that `a` is nonempty and finite, `dln` finite and above 0, `c` finite, and the lengths of `out` and `scratch`.
2. Put `a_j exp(c u_j)` (imaginary part 0) in `out`.
3. Run the inverse FFT of the private routine. It uses the positive exponent `exp(+2 pi i m j / n)` and divides by `n`.
4. For each `m` in Fourier order (an index above `n/2` means a negative `m`), multiply by `exp(-i pi turns)` with `turns = remainder(m (n - 1) / n, 2)`, and by `n dln`. The factor `n` cancels the division of step 3, so the result is `dln` times the sum above.
5. Return `Error::Overflow` when a result is not finite.

**Range and errors:** `Error::InvalidInput` (`a`, `dln`, `c`), `Error::Length` (`out`, `scratch`), `Error::Overflow`.

**Source:** the definition of the Mellin transform; the derivation above.

## inverse_mellin

**Calculates:** the real samples `a_j` from `M` samples, the real part of the inverse sum.

**Derivation:** the inverse of the sum above is `a_j exp(c u_j) = (1 / (n dln)) * Re sum_m M_m exp(+i pi turns_m) exp(-2 pi i m j / n)`.

**Steps the code does:** multiply `M_m` by `exp(+i pi turns_m)` (the same `turns` as `mellin`); run the forward FFT (negative exponent, no division); scale by `1 / (n dln)`; multiply item `j` by `exp(-c u_j)` and keep the real part.

**Range and errors:** as `mellin`, with `InvalidInput` naming `m`.

**Source:** the definition of the Mellin transform; the derivation above.
