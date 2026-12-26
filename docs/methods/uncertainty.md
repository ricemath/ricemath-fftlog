# Methods: uncertainty

## fht_u_scratch_len

**Calculates:** the scratch length of the `_u` transforms for `n` samples.

**Equation:** `2 n + W(n)`, with `W(n)` the work length of the private FFT.

**Steps:** a checked sum; `None` when it does not fit in `usize`.

**Source:** a definition (a helper).

## fht_u

**Calculates:** the transform `fht` and the standard uncertainty of each output, from the standard uncertainty of each input (independent inputs).

**Equation:** `fht` is linear: `y = A x`. For independent inputs `var(y_k) = sum_j (A_kj s_j)^2`. The code finds this sum with one circular convolution of the squared kernel.

**Steps the code does:** build the kernel of `fht` in the data buffer (coefficients, conjugate half, inverse FFT), square each item (real part only), forward FFT the result; weight the squared input uncertainties by `exp(-2 q x_j)`, convolve by FFT, weight by `exp(-2 q (x + offset))`, clamp a negative sum to 0 and take the square root. Then call `fht` for the values.

**Range and errors:** as `fht`, and `Error::InvalidInput` (`std_dev`) when its length is neither 1 nor `n` or a value is not finite or is negative.

**Source:** propagation of uncertainty (see-also, not read). The step that the squared kernel of a circular convolution gives `sum (A_kj s_j)^2` is not derived here: it needs the kernel structure of `fht`, which is a gap. The function stays in the gap list.

## ifht_u

**Calculates:** `ifht` with the uncertainty of each output.

**Steps the code does:** as `fht_u`, with the kernel divided out (`1 / u` as `conj(u) / |u|^2`), the order of items reversed and the weights of `ifht`.

**Source:** as `fht_u`. The function stays in the gap list.

## spherical_bessel_u

**Calculates:** `spherical_bessel` with the uncertainty of each output.

**Steps the code does:** as `fht_u` with order `l + 1/2` and the shape constants of `spherical_bessel`; then it calls `spherical_bessel` for the values.

**Source:** as `fht_u`. The function stays in the gap list.

## ispherical_bessel_u

**Calculates:** `ispherical_bessel` with the uncertainty of each output.

**Steps the code does:** as `ifht_u` with order `l + 1/2` and the shape constants of `spherical_bessel`; then it calls `ispherical_bessel`.

**Source:** as `fht_u`. The function stays in the gap list.

## mellin_u

**Calculates:** `mellin` and the uncertainty of the real and imaginary parts of each output.

**Derivation:** `mellin` is linear: `y_m = dln * sum_j g_j exp(i phi_mj)` with `g_j = a_j exp(c u_j)` and `phi_mj = 2 pi m j / n - pi m (n - 1) / n` (see `mellin`). For independent inputs, `var(sum c_j x_j) = sum c_j^2 var(x_j)` gives, with `w_j = exp(2 c u_j) s_j^2`,
`var(Re y_m) = dln^2 sum_j w_j cos^2 phi_mj`, `var(Im y_m) = dln^2 sum_j w_j sin^2 phi_mj`, `cov(Re y_m, Im y_m) = dln^2 sum_j w_j sin phi_mj cos phi_mj`.
With `cos^2 = (1 + cos 2 phi)/2`, `sin^2 = (1 - cos 2 phi)/2` and `sin cos = (sin 2 phi)/2`, each variance is `(dln^2 / 2) (T +- Re S_m)` and the covariance is `(dln^2 / 2) Im S_m`, with `T = sum_j w_j` and `S_m = sum_j w_j exp(2 i phi_mj)`.

**Steps the code does:** call `mellin` for the values. Put `w_j` in a buffer (`s_j^2` weighted by `exp(2 c u_j)`; a `std_dev` of length 1 is used for every `j`). Run the inverse FFT of the private routine. Take `T` as `n` times the first item. For each `m` take item `(2 m) mod n`, rotate it by the phase `exp(-i pi * remainder(2 s (n - 1) / n, 2))` with `s` the signed index of `m`, and scale by `n`, which gives `S_m`. Store `[var_re, var_im, cov]` with `var_re = (dln^2 / 2)(T + Re S_m)`, `var_im = (dln^2 / 2)(T - Re S_m)` (each clamped to at least 0) and `cov = (dln^2 / 2) Im S_m`.

**Range and errors:** as `mellin`, and `std_dev` as in `fht_u`.

**Source:** the derivation above from the variance of a linear combination.

## amplitude_phase_std

**Calculates:** the standard uncertainty of the size and of the angle of `z = re + i im`, from the variances of `re` and `im` and their covariance.

**Derivation:** start from `r = sqrt(x^2 + y^2)` and `theta = atan2(y, x)` and the first-order rule `var(f) = grad(f)^T C grad(f)` with `C = [[vr, c], [c, vi]]`. The partial derivatives are `dr/dx = x / r`, `dr/dy = y / r`, `dtheta/dx = -y / r^2`, `dtheta/dy = x / r^2`. So
`var(r) = (x^2 vr + y^2 vi + 2 x y c) / r^2` and `var(theta) = (y^2 vr + x^2 vi - 2 x y c) / r^4`.
`theta` is in radians; `r` has the unit of `x`.

**Steps the code does:** check that all inputs are finite and the variances are not negative; return `Error::InvalidInput` (name `y`) when `r^2 <= vr + vi` (the value is zero within its uncertainty); compute the two variances in f64, clamp a negative value to 0 and take the square roots, rounded to the float type.

**Range and errors:** `Error::InvalidInput` as above.

**Source:** the derivation above (first-order propagation).
