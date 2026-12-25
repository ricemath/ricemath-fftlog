// The helpers of the Float type: the Go form of the methods of the Rust Float trait.
//
// The Rust crate calls libm for every elementary function. Go has the float64 functions
// of package math only. These wrappers give the same bits as libm for float64 when the
// Go function is exact or correctly rounded (conversion, comparison, finite check, and
// the epsilon). They are other algorithms than libm for ln, atan2 and hypot, and for
// float32 they are computed in float64 and rounded once to float32. So the results agree
// with the Rust within the tolerances of the fixtures, not always in the last bit.

package fftlog

import "math"

// is32 reports whether T has 32 bits. The test is an arithmetic one: no unsafe is used.
func is32[T Float]() bool {
	var one T = 1
	third := one / 3
	three := 3.0
	return float64(third) == float64(float32(1.0/three))
}

// epsilon gives the machine epsilon of T: 2^-23 or 2^-52.
func epsilon[T Float]() T {
	if is32[T]() {
		return T(math.Float32frombits(0x34000000))
	}
	return T(math.Float64frombits(0x3cb0000000000000))
}

// fromF64 gives the value of T nearest to v. The argument is a variable, so the
// conversion rounds at run time (to nearest, ties to even).
func fromF64[T Float](v float64) T { return T(v) }

// isFinite is true when x is neither infinite nor NaN.
func isFinite[T Float](x T) bool { return isFinite64(float64(x)) }

// isFinite64 is true when v is neither infinite nor NaN.
func isFinite64(v float64) bool { return !math.IsNaN(v) && !math.IsInf(v, 0) }

// ln gives the natural logarithm (math.Log on float64(x)).
func ln[T Float](x T) T { return T(math.Log(float64(x))) }

// atan2 gives the angle of the point (x, y) (math.Atan2 on float64 values).
func atan2[T Float](y, x T) T { return T(math.Atan2(float64(y), float64(x))) }

// hypot gives the square root of x*x + y*y (math.Hypot on float64 values).
func hypot[T Float](x, y T) T { return T(math.Hypot(float64(x), float64(y))) }
