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
| https://raw.githubusercontent.com/ricemath/ricemath-beams/6cf2475ec82d46cb8d273a26d73ce2a2e5d3d3cb/LICENSE-MIT | 2026-12-22 | 0bd5d5f2e4e53871dd4be9c73492530b5d39f1ab32877d38420b9bef0d645527 | docs/sources/ricemath-beams-LICENSE-MIT |
<!-- parts -->

Ogata 2005 (the Hankel rule at one point): as recalled from the paper (`read: none`); the code is checked against closed-form pairs in `tests/`. The spherical relation `j_l(x) = sqrt(pi / (2 x)) J_(l+1/2)(x)` and the Mellin sum are standard mathematics.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/LICENSE-MIT | 2026-12-23 | 0bd5d5f2e4e53871dd4be9c73492530b5d39f1ab32877d38420b9bef0d645527 | docs/sources/ci-template/LICENSE-MIT |

Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04.
