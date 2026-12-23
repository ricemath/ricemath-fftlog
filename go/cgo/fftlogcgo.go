//go:build cgo

package fftlogcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_fftlog_capi.a -ldl -lpthread -lm
#include "ricemath_fftlog.h"
*/
import "C"

import (
	"math"
	"unsafe"

	fftlog "github.com/ricemath/ricemath-fftlog/go"
)

type (
	c64 = fftlog.Complex[float64]
	c32 = fftlog.Complex[float32]
)

// cp gives the address of the first item of s, or nil for an empty slice, as the C library wants.
func cp[T, C any](s []T) *C {
	if len(s) == 0 {
		return nil
	}
	return (*C)(unsafe.Pointer(&s[0])) // The Go and C item types have the same layout.
}

func pd(s []float64) *C.double             { return cp[float64, C.double](s) }
func pf(s []float32) *C.float              { return cp[float32, C.float](s) }
func pz(s []c64) *C.rm_fftlog_complex      { return cp[c64, C.rm_fftlog_complex](s) }
func pzf(s []c32) *C.rm_fftlog_complex_f32 { return cp[c32, C.rm_fftlog_complex_f32](s) }
func sz[T any](s []T) C.size_t             { return C.size_t(len(s)) }
func p3(s [][3]float64) (*C.double, C.size_t) {
	return cp[[3]float64, C.double](s), C.size_t(3 * len(s))
}

func p3f(s [][3]float32) (*C.float, C.size_t) {
	return cp[[3]float32, C.float](s), C.size_t(3 * len(s))
}

// text gives the string of a zero ended UTF-8 byte array of an error record.
func text(b []C.uint8_t) string {
	out := make([]byte, 0, len(b))
	for _, c := range b {
		if c == 0 {
			break
		}
		out = append(out, byte(c))
	}
	return string(out)
}

// toError maps a status and its error record to the error type of package fftlog.
func toError(status C.int32_t, d *C.rm_fftlog_detail) error {
	name, reason := text(d.argument[:]), text(d.reason[:])
	switch status {
	case C.RM_FFTLOG_LENGTH:
		return &fftlog.LengthError{Name: name}
	case C.RM_FFTLOG_OVERFLOW:
		return &fftlog.OverflowError{Function: name}
	case C.RM_FFTLOG_INVALID, C.RM_FFTLOG_NULL:
		return &fftlog.InvalidInputError{Name: name, Reason: reason}
	}
	return &fftlog.InvalidInputError{Name: name, Reason: "internal error: " + reason}
}

// run calls a C function with an error record and gives nil or the mapped error.
func run(call func(d *C.rm_fftlog_detail) C.int32_t) error {
	var d C.rm_fftlog_detail
	if status := call(&d); status != C.RM_FFTLOG_OK {
		return toError(status, &d)
	}
	return nil
}

// scratch gives the length of a C scratch length function, or false on any error.
func scratch(call func(out *C.size_t, d *C.rm_fftlog_detail) C.int32_t) (int, bool) {
	var out C.size_t
	if run(func(d *C.rm_fftlog_detail) C.int32_t { return call(&out, d) }) != nil {
		return 0, false
	}
	return int(out), true
}

// LnGamma is fftlog.LnGamma (Rust: ln_gamma) through the C library.
func LnGamma(z fftlog.Complex[float64]) (fftlog.Complex[float64], error) {
	var o C.rm_fftlog_complex
	err := run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_ln_gamma(C.rm_fftlog_complex{re: C.double(z.Re), im: C.double(z.Im)}, &o, d)
	})
	return c64{Re: float64(o.re), Im: float64(o.im)}, err
}

// LnGammaF32 is LnGamma for float32.
func LnGammaF32(z fftlog.Complex[float32]) (fftlog.Complex[float32], error) {
	var o C.rm_fftlog_complex_f32
	err := run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_ln_gamma_f32(C.rm_fftlog_complex_f32{re: C.float(z.Re), im: C.float(z.Im)}, &o, d)
	})
	return c32{Re: float32(o.re), Im: float32(o.im)}, err
}

// ReciprocalCenter is fftlog.ReciprocalCenter (Rust: reciprocal_center).
func ReciprocalCenter(center, offset float64) (float64, error) {
	var o C.double
	err := run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_reciprocal_center(C.double(center), C.double(offset), &o, d)
	})
	return float64(o), err
}

// ReciprocalCenterF32 is ReciprocalCenter for float32.
func ReciprocalCenterF32(center, offset float32) (float32, error) {
	var o C.float
	err := run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_reciprocal_center_f32(C.float(center), C.float(offset), &o, d)
	})
	return float32(o), err
}

// LowRingingOffset is fftlog.LowRingingOffset (Rust: low_ringing_offset).
func LowRingingOffset(mu, bias, dln, initial float64) (float64, error) {
	var o C.double
	err := run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_low_ringing_offset(C.double(mu), C.double(bias), C.double(dln), C.double(initial), &o, d)
	})
	return float64(o), err
}

// LowRingingOffsetF32 is LowRingingOffset for float32.
func LowRingingOffsetF32(mu, bias, dln, initial float32) (float32, error) {
	var o C.float
	err := run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_low_ringing_offset_f32(C.float(mu), C.float(bias), C.float(dln), C.float(initial), &o, d)
	})
	return float32(o), err
}

// LogGrid is fftlog.LogGrid (Rust: log_grid).
func LogGrid(center, dln float64, out []float64) error {
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_log_grid(C.double(center), C.double(dln), pd(out), sz(out), d)
	})
}

// LogGridF32 is LogGrid for float32.
func LogGridF32(center, dln float32, out []float32) error {
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_log_grid_f32(C.float(center), C.float(dln), pf(out), sz(out), d)
	})
}

// Coefficients is fftlog.Coefficients (Rust: coefficients). The C function needs a work slice
// of the length of out; this function allocates it.
func Coefficients(mu, bias float64, n int, dln, offset float64, out []c64) error {
	work := make([]c64, len(out))
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_coefficients(C.double(mu), C.double(bias), C.size_t(n), C.double(dln), C.double(offset),
			pz(out), sz(out), pz(work), sz(work), d)
	})
}

// CoefficientsF32 is Coefficients for float32.
func CoefficientsF32(mu, bias float32, n int, dln, offset float32, out []c32) error {
	work := make([]c32, len(out))
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_coefficients_f32(C.float(mu), C.float(bias), C.size_t(n), C.float(dln), C.float(offset),
			pzf(out), sz(out), pzf(work), sz(work), d)
	})
}

// FhtScratchLen is fftlog.FhtScratchLen (Rust: fht_scratch_len).
func FhtScratchLen(n int) (int, bool) {
	return scratch(func(o *C.size_t, d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_fht_scratch_len(C.size_t(n), o, d)
	})
}

// FhtScratchLenF32 is FhtScratchLen for float32.
func FhtScratchLenF32(n int) (int, bool) {
	return scratch(func(o *C.size_t, d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_fht_scratch_len_f32(C.size_t(n), o, d)
	})
}

// MellinScratchLen is fftlog.MellinScratchLen (Rust: mellin_scratch_len).
func MellinScratchLen(n int) (int, bool) {
	return scratch(func(o *C.size_t, d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_mellin_scratch_len(C.size_t(n), o, d)
	})
}

// MellinScratchLenF32 is MellinScratchLen for float32.
func MellinScratchLenF32(n int) (int, bool) {
	return scratch(func(o *C.size_t, d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_mellin_scratch_len_f32(C.size_t(n), o, d)
	})
}

// FhtUScratchLen is fftlog.FhtUScratchLen (Rust: fht_u_scratch_len).
func FhtUScratchLen(n int) (int, bool) {
	return scratch(func(o *C.size_t, d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_fht_u_scratch_len(C.size_t(n), o, d)
	})
}

// FhtUScratchLenF32 is FhtUScratchLen for float32.
func FhtUScratchLenF32(n int) (int, bool) {
	return scratch(func(o *C.size_t, d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_fht_u_scratch_len_f32(C.size_t(n), o, d)
	})
}

// Fht is fftlog.Fht (Rust: fht).
func Fht(a []float64, mu, dln, offset, bias float64, out []float64, work []c64) error {
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_fht(pd(a), sz(a), C.double(mu), C.double(dln), C.double(offset), C.double(bias),
			pd(out), sz(out), pz(work), sz(work), d)
	})
}

// FhtF32 is Fht for float32.
func FhtF32(a []float32, mu, dln, offset, bias float32, out []float32, work []c32) error {
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_fht_f32(pf(a), sz(a), C.float(mu), C.float(dln), C.float(offset), C.float(bias),
			pf(out), sz(out), pzf(work), sz(work), d)
	})
}

// Ifht is fftlog.Ifht (Rust: ifht).
func Ifht(a []float64, mu, dln, offset, bias float64, out []float64, work []c64) error {
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_ifht(pd(a), sz(a), C.double(mu), C.double(dln), C.double(offset), C.double(bias),
			pd(out), sz(out), pz(work), sz(work), d)
	})
}

// IfhtF32 is Ifht for float32.
func IfhtF32(a []float32, mu, dln, offset, bias float32, out []float32, work []c32) error {
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_ifht_f32(pf(a), sz(a), C.float(mu), C.float(dln), C.float(offset), C.float(bias),
			pf(out), sz(out), pzf(work), sz(work), d)
	})
}

// SphericalBessel is fftlog.SphericalBessel (Rust: spherical_bessel).
func SphericalBessel(a []float64, l, dln, offset, bias float64, out []float64, work []c64) error {
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_spherical_bessel(pd(a), sz(a), C.double(l), C.double(dln), C.double(offset), C.double(bias),
			pd(out), sz(out), pz(work), sz(work), d)
	})
}

// SphericalBesselF32 is SphericalBessel for float32.
func SphericalBesselF32(a []float32, l, dln, offset, bias float32, out []float32, work []c32) error {
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_spherical_bessel_f32(pf(a), sz(a), C.float(l), C.float(dln), C.float(offset), C.float(bias),
			pf(out), sz(out), pzf(work), sz(work), d)
	})
}

// IsphericalBessel is fftlog.IsphericalBessel (Rust: ispherical_bessel).
func IsphericalBessel(a []float64, l, dln, offset, bias float64, out []float64, work []c64) error {
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_ispherical_bessel(pd(a), sz(a), C.double(l), C.double(dln), C.double(offset), C.double(bias),
			pd(out), sz(out), pz(work), sz(work), d)
	})
}

// IsphericalBesselF32 is IsphericalBessel for float32.
func IsphericalBesselF32(a []float32, l, dln, offset, bias float32, out []float32, work []c32) error {
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_ispherical_bessel_f32(pf(a), sz(a), C.float(l), C.float(dln), C.float(offset), C.float(bias),
			pf(out), sz(out), pzf(work), sz(work), d)
	})
}

// FhtU is fftlog.FhtU (Rust: fht_u). parameters are [mu, dln, offset, bias].
func FhtU(a, stdDev []float64, p [4]float64, out, outStd []float64, work []c64) error {
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_fht_u(pd(a), sz(a), pd(stdDev), sz(stdDev), C.double(p[0]), C.double(p[1]), C.double(p[2]),
			C.double(p[3]), pd(out), sz(out), pd(outStd), sz(outStd), pz(work), sz(work), d)
	})
}

// FhtUF32 is FhtU for float32.
func FhtUF32(a, stdDev []float32, p [4]float32, out, outStd []float32, work []c32) error {
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_fht_u_f32(pf(a), sz(a), pf(stdDev), sz(stdDev), C.float(p[0]), C.float(p[1]), C.float(p[2]),
			C.float(p[3]), pf(out), sz(out), pf(outStd), sz(outStd), pzf(work), sz(work), d)
	})
}

// IfhtU is fftlog.IfhtU (Rust: ifht_u).
func IfhtU(a, stdDev []float64, p [4]float64, out, outStd []float64, work []c64) error {
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_ifht_u(pd(a), sz(a), pd(stdDev), sz(stdDev), C.double(p[0]), C.double(p[1]), C.double(p[2]),
			C.double(p[3]), pd(out), sz(out), pd(outStd), sz(outStd), pz(work), sz(work), d)
	})
}

// IfhtUF32 is IfhtU for float32.
func IfhtUF32(a, stdDev []float32, p [4]float32, out, outStd []float32, work []c32) error {
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_ifht_u_f32(pf(a), sz(a), pf(stdDev), sz(stdDev), C.float(p[0]), C.float(p[1]), C.float(p[2]),
			C.float(p[3]), pf(out), sz(out), pf(outStd), sz(outStd), pzf(work), sz(work), d)
	})
}

// SphericalBesselU is fftlog.SphericalBesselU (Rust: spherical_bessel_u). p is [l, dln, offset, bias].
func SphericalBesselU(a, stdDev []float64, p [4]float64, out, outStd []float64, work []c64) error {
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_spherical_bessel_u(pd(a), sz(a), pd(stdDev), sz(stdDev), C.double(p[0]), C.double(p[1]),
			C.double(p[2]), C.double(p[3]), pd(out), sz(out), pd(outStd), sz(outStd), pz(work), sz(work), d)
	})
}

// SphericalBesselUF32 is SphericalBesselU for float32.
func SphericalBesselUF32(a, stdDev []float32, p [4]float32, out, outStd []float32, work []c32) error {
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_spherical_bessel_u_f32(pf(a), sz(a), pf(stdDev), sz(stdDev), C.float(p[0]), C.float(p[1]),
			C.float(p[2]), C.float(p[3]), pf(out), sz(out), pf(outStd), sz(outStd), pzf(work), sz(work), d)
	})
}

// IsphericalBesselU is fftlog.IsphericalBesselU (Rust: ispherical_bessel_u).
func IsphericalBesselU(a, stdDev []float64, p [4]float64, out, outStd []float64, work []c64) error {
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_ispherical_bessel_u(pd(a), sz(a), pd(stdDev), sz(stdDev), C.double(p[0]), C.double(p[1]),
			C.double(p[2]), C.double(p[3]), pd(out), sz(out), pd(outStd), sz(outStd), pz(work), sz(work), d)
	})
}

// IsphericalBesselUF32 is IsphericalBesselU for float32.
func IsphericalBesselUF32(a, stdDev []float32, p [4]float32, out, outStd []float32, work []c32) error {
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_ispherical_bessel_u_f32(pf(a), sz(a), pf(stdDev), sz(stdDev), C.float(p[0]), C.float(p[1]),
			C.float(p[2]), C.float(p[3]), pf(out), sz(out), pf(outStd), sz(outStd), pzf(work), sz(work), d)
	})
}

// Mellin is fftlog.Mellin (Rust: mellin).
func Mellin(a []float64, dln, c float64, out, work []c64) error {
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_mellin(pd(a), sz(a), C.double(dln), C.double(c), pz(out), sz(out), pz(work), sz(work), d)
	})
}

// MellinF32 is Mellin for float32.
func MellinF32(a []float32, dln, c float32, out, work []c32) error {
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_mellin_f32(pf(a), sz(a), C.float(dln), C.float(c), pzf(out), sz(out), pzf(work), sz(work), d)
	})
}

// InverseMellin is fftlog.InverseMellin (Rust: inverse_mellin).
func InverseMellin(m []c64, dln, c float64, out []float64, work []c64) error {
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_inverse_mellin(pz(m), sz(m), C.double(dln), C.double(c), pd(out), sz(out), pz(work), sz(work), d)
	})
}

// InverseMellinF32 is InverseMellin for float32.
func InverseMellinF32(m []c32, dln, c float32, out []float32, work []c32) error {
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_inverse_mellin_f32(pzf(m), sz(m), C.float(dln), C.float(c), pf(out), sz(out), pzf(work), sz(work), d)
	})
}

// MellinU is fftlog.MellinU (Rust: mellin_u). outVar[m] is [var(re), var(im), cov(re, im)].
func MellinU(a, stdDev []float64, dln, c float64, out []c64, outVar [][3]float64, work []c64) error {
	v, vn := p3(outVar)
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_mellin_u(pd(a), sz(a), pd(stdDev), sz(stdDev), C.double(dln), C.double(c),
			pz(out), sz(out), v, vn, pz(work), sz(work), d)
	})
}

// MellinUF32 is MellinU for float32.
func MellinUF32(a, stdDev []float32, dln, c float32, out []c32, outVar [][3]float32, work []c32) error {
	v, vn := p3f(outVar)
	return run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_mellin_u_f32(pf(a), sz(a), pf(stdDev), sz(stdDev), C.float(dln), C.float(c),
			pzf(out), sz(out), v, vn, pzf(work), sz(work), d)
	})
}

// AmplitudePhaseStd is fftlog.AmplitudePhaseStd (Rust: amplitude_phase_std). It gives the
// standard deviations of the amplitude and of the phase.
func AmplitudePhaseStd(re, im, varRe, varIm, cov float64) (float64, float64, error) {
	var o [2]C.double
	err := run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_amplitude_phase_std(C.double(re), C.double(im), C.double(varRe), C.double(varIm), C.double(cov), &o[0], d)
	})
	return float64(o[0]), float64(o[1]), err
}

// AmplitudePhaseStdF32 is AmplitudePhaseStd for float32.
func AmplitudePhaseStdF32(re, im, varRe, varIm, cov float32) (float32, float32, error) {
	var o [2]C.float
	err := run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_amplitude_phase_std_f32(C.float(re), C.float(im), C.float(varRe), C.float(varIm), C.float(cov), &o[0], d)
	})
	return float32(o[0]), float32(o[1]), err
}

// HankelOgata is fftlog.HankelOgata (Rust: hankel_ogata). It gets the nodes from the C library,
// calls f at each node, and gives the C library the values. It gives the integral and an
// error estimate.
func HankelOgata(f func(float64) float64, nu int32, k float64, n int, h float64) (float64, float64, error) {
	if n < 0 {
		return 0, 0, &fftlog.InvalidInputError{Name: "n", Reason: "must be at least 1"}
	}
	nodes := make([]float64, n)
	err := run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_hankel_ogata_nodes(C.int32_t(nu), C.double(k), C.size_t(n), C.double(h), pd(nodes), sz(nodes), d)
	})
	if err != nil {
		return 0, 0, err
	}
	values := make([]float64, n)
	for i, x := range nodes {
		values[i] = f(x)
		if math.IsNaN(values[i]) || math.IsInf(values[i], 0) {
			return 0, 0, &fftlog.InvalidInputError{Name: "f", Reason: "must return finite values"}
		}
	}
	var o [2]C.double
	err = run(func(d *C.rm_fftlog_detail) C.int32_t {
		return C.rm_fftlog_hankel_ogata(pd(values), sz(values), C.int32_t(nu), C.double(k), C.size_t(n), C.double(h),
			&o[0], 2, d)
	})
	return float64(o[0]), float64(o[1]), err
}
