# Methods: spherical

## spherical_bessel

**Calculates:** `A(k) = k * integral a(r) j_l(k r) dr`, with `j_l` the spherical Bessel function of order `l`, on the partner log grid.

**Derivation:** start from `j_l(x) = sqrt(pi / (2 x)) J_(l + 1/2)(x)` and from the definition of `fht` (`B(k) = k integral b(r) J_mu(k r) dr`). Then
`A(k) = k integral a(r) sqrt(pi / (2 k r)) J_mu(k r) dr = sqrt(pi / 2) k^(-1/2) * [k integral (a(r) r^(-1/2)) J_mu(k r) dr]` with `mu = l + 1/2`.
So `A(k) = sqrt(pi / 2) k^(-1/2) * fht(a r^(-1/2))(k)`. Units: `A` has the unit of `a` times the unit of `r`, times `k` (see `fht`).

**Steps the code does:** it calls the private routine of `fht` with order `mu = l + 1/2` and two shape constants: a tilt `0.5` and a log scale `0.5 ln(pi / 2)`. The routine adds the tilt to `bias`, so the input gets the weight `exp(-(bias + 1/2) x)`, which holds `r^(-1/2)`, and the output gets `exp(-(bias + 1/2)(x + offset)) * sqrt(pi / 2)`, which holds `k^(-1/2)` (the constant `exp(-offset/2)` is `(k_c r_c)^(-1/2)`, which closes the constants of the two grids). All the other steps are those of `fht`.

**Range and errors:** as `fht`.

**Source:** the derivation above. It rests on `fht`, which is in the gap list.

## ispherical_bessel

**Calculates:** the inverse of `spherical_bessel`.

**Derivation:** the inverse of the relation above: `fht` is inverted by `ifht`, then the weights `sqrt(pi / 2) k^(-1/2)` and `r^(-1/2)` are removed in reverse order.

**Steps the code does:** as `spherical_bessel`, with the private routine in inverse mode (as `ifht`) and the same two shape constants. The inverse input weight is `exp((bias + 1/2)(x + offset) - 0.5 ln(pi / 2))` and the output weight is `exp((bias + 1/2) x)`.

**Range and errors:** as `ifht`.

**Source:** the derivation above. It rests on `ifht`, which is in the gap list.
