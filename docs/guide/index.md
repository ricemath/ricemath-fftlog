# Task guides

- [Make a logarithmic grid](make-a-logarithmic-grid.md).
- [Transform samples](transform-samples.md).
- [Undo a transform](undo-a-transform.md).
- [Reduce ringing at the grid ends](reduce-ringing.md).
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md).

## Which function do I need?

| Question or other name | Start here |
| --- | --- |
| How do I make log-spaced radii and reciprocal wave numbers? | Make a logarithmic grid above: `log_grid`, `reciprocal_center`. |
| How do I compute a Hankel transform or FFTLog of sampled data? | Transform samples above: `fht`. |
| How do I recover samples with an inverse Hankel transform? | Undo a transform above: `ifht`. |
| How do I choose the offset or reduce ringing? | Reduce ringing above: `low_ringing_offset`. |
| How do I propagate error bars or standard deviations? | Numbers with an uncertainty above: `fht_u`. |

For spherical Bessel kernels, Mellin transforms, and one-point Hankel integrals,
see the [function index](../pages/functions.md) and [spectral methods](../spectral-methods.md).

Rust examples use `ricemath-fftlog`. Python examples use `pyrmathfftlog`.
See [Rust setup](../../README.md#install) and [Python setup](../../python/README.md).
Each task guide prints the same result in both languages.
The gate compares each program's output with the result on its page.
