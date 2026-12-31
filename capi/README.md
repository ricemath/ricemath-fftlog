# C library of ricemath-fftlog

The header is `include/ricemath_fftlog.h`. The page `docs/c-api.md` has the calling rules.

## Number types

(See the same section in docs/c-api.md.) Except for Ogata and batch calls, each numerical function has a plain form (`double`) and an `_f32` form (`float`).
A function with real numbers and no array input also has `_ratio` and `_i64` forms.

- `rm_fftlog_NAME_f32` takes and gives `float`.
- `rm_fftlog_NAME_ratio` takes `rm_ratio { int64_t num; int64_t den; }` for each real input.
- `rm_fftlog_NAME_i64` takes `int64_t` for each real input. C changes an `int64_t` to `double` with no message, also above 2^53. This form refuses such a value.

The functions with these forms: `low_ringing_offset`, `reciprocal_center`, `amplitude_phase_std`.
The result is a `double`: these functions have no exact formula, so the result is rounded one time. A result that is an `rm_ratio` is not given.
The other functions have no `_ratio` and no `_i64` form: `coefficients`, `ln_gamma`, `log_grid`, `mellin`,
`inverse_mellin`, `spherical_bessel`, `ispherical_bessel`, `fht`, `ifht`. They take an array, a complex number or an output array,
and the library does not allocate to convert it.

The batch calls `ln_gamma_batch`, `reciprocal_center_batch` and
`low_ringing_offset_batch` have no `_f32`, `_ratio` or `_i64` form.
They apply the plain `double` function to each row. Use the scalar function
for other number forms.
