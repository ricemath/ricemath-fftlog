# Methods: grid

## log_grid

**Calculates:** `n = out.len()` points with a constant ratio, centred on `center`.

**Equation:** `r_j = center * exp((j - (n - 1)/2) dln)` for `j = 0 .. n - 1`. `r_j` and `center` have the same unit; `dln` has no unit. Neighbours have the ratio `exp(dln)`.

**Steps the code does:**
1. Check that `center` and `dln` are finite and above 0, and that `out` is not empty.
2. Compute the exponent `x = (j - (n - 1)/2) dln` as a rounded product `hi` and its exact error `lo` (by `fma`), so a large exponent keeps its digits.
3. Compute `center * exp(hi) * (1 + lo)` in f64 and round once to the float type.
4. Test both ends first; the grid is monotone, so when both ends are finite and above 0 every point is.

**Range and errors:** `Error::InvalidInput` for `center` or `dln` that is not finite and positive; `Error::Length` for an empty `out`; `Error::Overflow` when a point is not finite or not above 0.

**Source:** a definition of a logarithmic grid.

## reciprocal_center

**Calculates:** the centre of the partner grid.

**Equation:** `k_c = exp(offset) / center`, so `k_c r_c = exp(offset)`. The unit of `k_c` is the inverse of the unit of `center`.

**Steps the code does:** check that `center` is finite and positive and `offset` is finite; compute `exp(offset - ln(center))` in f64; round to the float type; check that it is finite and above 0.

**Range and errors:** `Error::InvalidInput` for a bad argument; `Error::Overflow` when the result is not finite or not above 0.

**Source:** a definition: the partner grid has `k_c r_c = exp(offset)` by the convention of the transform (see `fht`).
