// Package fftlogcgo gives the functions of the Rust crate ricemath-fftlog through its C
// library (capi/include/ricemath_fftlog.h), as an option next to the pure Go package fftlog.
//
// The package needs cgo and the static library target/release/libricemath_fftlog_capi.a.
// Build the library first: cargo build --release -p ricemath-fftlog-capi. With CGO_ENABLED=0
// only this comment is built: the package has no function then. The pure Go package fftlog
// is the default; use this package only when you need the exact results of the Rust code.
//
// Each function has the name and the signature of the function of package fftlog for
// float64. The same function for float32 has the suffix F32 (FhtF32). The types Complex
// and the errors are those of package fftlog: an error status of the C library gives the
// error type of package fftlog with the name of the argument that the error record holds.
//
// The package covers these Rust functions: ln_gamma, reciprocal_center,
// low_ringing_offset, log_grid, coefficients, fht_scratch_len, fht, ifht, spherical_bessel,
// ispherical_bessel, mellin_scratch_len, fht_u_scratch_len, fht_u, ifht_u,
// spherical_bessel_u, ispherical_bessel_u, mellin, mellin_u, inverse_mellin,
// amplitude_phase_std and hankel_ogata (21 functions). hankel_ogata takes the two C
// functions hankel_ogata_nodes and hankel_ogata; only the float64 form exists.
//
// A Rust function that is a plain float helper (new, from_f64, to_f64, is_finite, ln, atan2
// and hypot) has a C function but no function here: the pure Go package has no exported
// function for it. Types such as Complex and Float stay in package fftlog.
package fftlogcgo
