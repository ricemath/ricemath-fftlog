package fftlog

import "math"

// stirling holds B(2k) / (2k (2k - 1)) for k = 1 to 7 as (numerator, denominator):
// the coefficients of Stirling's series.
var stirling = [7][2]float64{
	{1.0, 12.0},
	{-1.0, 360.0},
	{1.0, 1260.0},
	{-1.0, 1680.0},
	{1.0, 1188.0},
	{-691.0, 360_360.0},
	{1.0, 156.0},
}

// logComplex gives the principal logarithm of z, which is not 0.
func logComplex[T Float](z Complex[T]) Complex[T] {
	return Complex[T]{ln(hypot(z.Re, z.Im)), atan2(z.Im, z.Re)}
}

// inRange is true when the real part of z is above 0 and the parts are at most most in size
// (false for NaN).
func inRange[T Float](z Complex[T], most T) bool {
	return z.Re > 0 && z.Re <= most && z.Im >= -most && z.Im <= most
}

// LnGamma gives the logarithm of the gamma function of a complex number. Use it when the
// gamma function itself would be too large to hold. It is the Go form of ln_gamma of
// src/gamma.rs.
//
// The result is ln gamma(z) for z with a real part above 0. The imaginary part is the
// continuous one: it is 0 on the real axis and is not reduced to -pi..pi. The method is
// the recurrence ln gamma(z) = ln gamma(z + 1) - ln z until |z| is at least 10, then
// Stirling's series. The unit is the radian for the imaginary part.
//
// Errors: *InvalidInputError named "z" when the real part is not above 0, or a part is
// above 1e6 in size or is not a number.
func LnGamma[T Float](z Complex[T]) (Complex[T], error) {
	most := fromF64[T](1e6)
	if !inRange(z, most) {
		return Complex[T]{}, &InvalidInputError{
			Name:   "z",
			Reason: "must have a real part above 0 and parts of at most 1e6 in size",
		}
	}
	var shift Complex[T]
	ten := fromF64[T](10.0)
	for hypot(z.Re, z.Im) < ten {
		shift = shift.add(logComplex(z))
		z.Re++
	}
	return stirlingTail(z, shift), nil
}

// stirlingTail adds Stirling's series for z (with |z| at least 10) and takes off shift.
func stirlingTail[T Float](z, shift Complex[T]) Complex[T] {
	square := T(z.Re*z.Re) + T(z.Im*z.Im)
	inverse := Complex[T]{z.Re / square, -z.Im / square}
	step := inverse.mul(inverse)
	power := inverse
	var series Complex[T]
	for _, p := range stirling {
		c := fromF64[T](p[0] / p[1])
		series = series.add(Complex[T]{T(power.Re * c), T(power.Im * c)})
		power = power.mul(step)
	}
	half := fromF64[T](0.5)
	constant := fromF64[T](math.Float64frombits(0x3fed67f1c864beb5))
	main := Complex[T]{z.Re - half, z.Im}.mul(logComplex(z)).sub(z)
	return main.add(series).add(Complex[T]{constant, 0}).sub(shift)
}
