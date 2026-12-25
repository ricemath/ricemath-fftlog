# Methods: transform

## fht_scratch_len

**Calculates:** the number of `Complex` items of scratch that `fht` and `ifht` need for `n` samples.

**Equation:** `n + (n/2 + 1) + W(n)`, with `W(n)` the work length of the private FFT (for a power of two, 0; otherwise twice the smallest power of two that is at least `2n - 1`, for the Bluestein method).

**Steps:** add `n`, `n/2 + 1` and `W(n)` with checked addition. It returns `None` when a sum or `W(n)` does not fit in `usize`.

**Source:** a definition (a helper that counts the buffers that `fht` uses).

## fht

**Calculates:** `A(k) = k * integral a(r) J_mu(k r) dr` on the partner log grid (the `scipy.fft.fht` convention).

**Equation:** the grids obey `k_c r_c = exp(offset)`. With `x_j = (j - (n - 1)/2) dln`, the code builds `b_j = a_j exp(-bias x_j)`, convolves `b` with the kernel of the coefficients `u_m` (see `coefficients`) by FFT, and returns `A_j = exp(-bias (x_j + offset)) * (b * u)_(n-1-j)`.

**Steps the code does:**
1. Check that `a` is nonempty and finite, and that `out` and `scratch` are long enough.
2. Fill the first `n/2 + 1` scratch items with `coefficients`. For even `n` set the imaginary part of the last (Nyquist) item to 0.
3. Weight each input by `exp(-q x_j)` (`q = bias`), as a complex value with imaginary part 0.
4. Forward FFT. Multiply item `j` by `u_j` for `j <= n/2`, and by the conjugate of `u_(n-j)` otherwise.
5. Inverse FFT, then reverse the order of the items.
6. Weight item `j` by `exp(-q (x_j + offset))` and keep the real part.

**Valid range and errors:** `Error::InvalidInput` (`a`, or the arguments of `coefficients`), `Error::Length` (`out`, `scratch`), `Error::Overflow`.

**Source:** Talman 1978 and Hamilton 2000 (`read: none`); the convention is the one of `scipy.fft.fht` (page not read). No derivation is written here; the function is in the gap list.

## ifht

**Calculates:** the inverse of `fht`.

**Equation:** the same grids and weights as `fht`, with the multiplication by `u` replaced by division by `u`, and the weights changed to `exp(q (x + offset))` on input and `exp(q x)` on output.

**Steps the code does:** as `fht`, with these changes. Before the FFT the data are reversed. A coefficient with zero real and imaginary part gives `Error::InvalidInput` (name `offset`). The division uses the amplitude `|u|`: it scales `u` by `1/|u|` first and divides by `|u|` after, so a squared coefficient cannot overflow. There is no reversal after the second FFT.

**Valid range and errors:** as `fht`, and `InvalidInput` for an offset that gives a zero coefficient.

**Source:** as `fht` (`read: none`). The function stays in the gap list.
