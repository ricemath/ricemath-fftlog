# Provenance

The code is written new from the mathematics. No upstream code is ported.

## Methods

Talman 1978 and Hamilton 2000 (the FFTLog method), as recalled (`read: none`). scipy (BSD-3-Clause) `scipy.fft.fht`: documentation, and called by the generator for values.

`read: none` means that no text of the source was read for the seed.

## Not permitted

`mcfit` (GPL-3.0): do not read, run or copy it. The Fortran code of FFTLog and the Python package `hankel`: their licences are not checked, so do not read them.

## Tools

| Tool | Licence | Use |
|---|---|---|
| Python standard library | PSF-2.0 | the fixture generator and the gate checks |
| mpmath | BSD-3-Clause | called by the fixture generator |
| scipy | BSD-3-Clause | called by the fixture generator; its source is not read |

Ogata 2005 (the Hankel rule at one point): as recalled from the paper (`read: none`); the code is checked against closed-form pairs in `tests/`. The spherical relation `j_l(x) = sqrt(pi / (2 x)) J_(l+1/2)(x)` and the Mellin sum are standard mathematics.
