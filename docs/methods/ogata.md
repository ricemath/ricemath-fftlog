# Methods: ogata

## hankel_ogata

**Calculates:** the Hankel integral `integral_0^inf f(x) J_nu(k x) x dx` at one point `k`, and an error estimate.

**Equation:** with `g(y) = y f(y / k)`, the integral is `k^(-2) integral g(y) J_nu(y) dy`. The rule is
`pi * sum_(m=1)^n w_m g(pi psi(h xi_m) / h) J_nu(pi psi(h xi_m) / h) psi'(h xi_m)`,
with `psi(t) = t tanh((pi / 2) sinh t)`, `xi_m = j_(nu,m) / pi` for the positive zeros `j_(nu,m)` of `J_nu`, and `w_m = Y_nu(j_(nu,m)) / J_(nu+1)(j_(nu,m))`. `f` has any unit; the result has the unit of `f` times `x^2`.

**Steps the code does:**
1. Check `nu >= 0`, `k` finite and above 0, `n >= 1`, `h` finite and above 0.
2. For `m = 1 .. n` find the next zero of `J_nu`: step by 1 from the last zero (at most 16 steps) until the sign of `J_nu` changes, then bisect 64 times. The first search starts at `max(nu, 0.5)`. A zero not found gives `Error::Overflow`.
3. Compute `xi_m`, the weight `w_m` with `libm` `yn` and `jn`, and `psi` with its slope. For `pi sinh(t) > 300` it uses `psi = t` and slope 1.
4. Evaluate `f(y / k)`; a value that is not finite gives `Error::InvalidInput` (name `f`).
5. Add the term to the sum. Keep the sum at `m = n / 2`.
6. Scale by `1 / k^2`. The error estimate is `|value - half_sum / k^2|`; for `n = 1` it is `|value|`. It is not a bound.

**Range and errors:** `Error::InvalidInput` (`nu`, `k`, `n`, `h`, `f`), `Error::Overflow` (no zero found, or a result that is not finite).

**Source:** Ogata 2005 (`read: none`), tanh-sinh quadrature (see-also). No derivation is written here, so the function is in the gap list.
