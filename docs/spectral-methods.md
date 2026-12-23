# Two ways to a Hankel integral: FFTLog and the rule of Ogata

Both methods compute the Hankel transform of order 0, `integral f(x) J_0(k x) x dx`.

- `fht` (and `spherical_bessel`, `mellin`) work on a whole logarithmic grid at once.
- `hankel_ogata` computes one `k`. The order `nu` is a non-negative integer.

## Measured error

The error is the largest absolute error against the exact result.
Run `cargo run --offline --release --example error_table` to repeat it.
FFTLog: 256 points, `dln = 0.1`, bias 0, `|ln k| < 2`. Ogata: `k` = 0.3, 1, 3.

| f(x) | exact | fht | ogata h=0.0125, n=700 | ogata h=0.005, n=2000 |
|---|---|---|---|---|
| fast: exp(-x^2/2) | exp(-k^2/2) | 2.9e-8 | 6.3e-4 | 2.2e-7 |
| slow: (1+x^2)^(-3/2) | exp(-k) | 2.9e-8 | 7.1e-4 | 2.5e-6 |

The rule of Ogata converges as `h` gets smaller. A small `k` (a narrow feature in
`y = k x`) needs a smaller `h`. At `k = 1` and `h = 0.0125` the Gaussian error was 4e-8.
The error estimate of `hankel_ogata` is the difference between the sums of `n` and `n/2` terms.

## Which one to use

- You need many `k` on a logarithmic grid, and `f` is smooth: use `fht`.
  One call costs `O(n log n)`.
- You need one `k`, or a `k` off the grid, or the grid ends cut the function
  (slow fall-off with wrap-around): use `hankel_ogata`, and halve `h` until the value is stable.
- Always check the pair with a known transform first.
