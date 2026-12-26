# Methods: coefficient

## coefficients

**Calculates:** the first `n / 2 + 1` complex multipliers `u_m` of the FFTLog transform of order `mu`.

**Equation:** with `y_m = 2 pi m / (n dln)`,
`u_m = 2^(bias + i y_m) * gamma((mu + 1 + bias + i y_m)/2) / gamma((mu + 1 - bias - i y_m)/2) * exp(-i y_m offset)`.
`mu`, `bias`, `y_m` and `offset` have no unit when `dln` has none.

**Steps the code does:**
1. Check `mu` finite; check that both gamma real parts `(mu + 1 +- bias)/2` are above 0 and at most 1e6; check `dln` finite and above 0; check `n > 0` and `out.len() >= n/2 + 1`.
2. Check that the largest `y` gives gamma imaginary parts of at most 1e6, and that `offset` is finite with a finite phase product.
3. For each `m`: compute `ln(U) = bias ln 2 + i y ln 2 + ln gamma(up + i y/2) - ln gamma(down - i y/2)` with `ln_gamma`; the amplitude is `exp(Re)`, the phase is `Im - y offset`.
4. Write `amplitude cos(phase)` and `amplitude sin(phase)`, rounded once to the float type. Return `Error::Overflow` when a part is not finite.

**Valid range and errors:** `Error::InvalidInput` (names `mu`, `bias`, `dln`, `n`, `offset`), `Error::Length` (`out`), `Error::Overflow`.

**Source:** the FFTLog method of Talman 1978 and Hamilton 2000 (`read: none`). No derivation is written here, so the function is in the gap list.

## low_ringing_offset

**Calculates:** an offset near `initial` that makes the transform ring little.

**Equation:** at `y = pi / dln`, let `phi = Im ln U(bias + i y)`, with `U` the gamma ratio of `coefficients`. The code returns `initial + remainder(phi / y - initial, dln)`. The result differs from `phi / y` by a multiple of `dln`, and it is the one nearest to `initial`. Valid offsets are spaced by `dln`.

**Steps the code does:** check the arguments as in `coefficients`; compute `phi` by the same log of `U` at `y = pi / dln`; compute `base = phi / y`; return `initial + remainder(base - initial, dln)` (the IEEE remainder, so a tie goes to an even multiple), rounded to the float type.

**Valid range and errors:** `Error::InvalidInput` (names `mu`, `bias`, `dln`, `initial`); `Error::Overflow` when the result is not finite.

**Source:** the low-ringing condition of the FFTLog method (Talman 1978, Hamilton 2000; `read: none`). The code was not compared with the papers. The function stays in the gap list.
