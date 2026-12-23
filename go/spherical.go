package fftlog

import "math"

// sphericalShape gives the tilt and the log constant of the relation j_l(x) = sqrt(pi/(2x))
// J_(l+1/2)(x): the input carries r^(-1/2), the output k^(-1/2) sqrt(pi/2).
func sphericalShape() (tilt, logScale float64) {
	return 0.5, 0.5 * math.Log(math.Pi/2)
}

// sphericalOrder gives the order l + 1/2 of the Bessel function of the relation.
func sphericalOrder[T Float](l T) T { return fromF64[T](float64(l) + 0.5) }

// sphericalRun is the common code of SphericalBessel and IsphericalBessel.
func sphericalRun[T Float](a []T, l, dln, offset, bias T, out []T, scratch []Complex[T], inverse bool) error {
	tilt, logScale := sphericalShape()
	return runTransform(a, transformArgs[T]{
		mu: sphericalOrder(l), dln: dln, offset: offset, bias: bias,
		tilt: tilt, logScale: logScale, inverse: inverse,
	}, out, scratch)
}

// SphericalBessel gives the Hankel-type transform with the spherical kernel j_l on a
// logarithmic grid (Rust: spherical_bessel). The formula is A(k) = k integral a(r) j_l(k r) dr
// on the grid r_j = exp(x_j), k_j = exp(x_j + offset), x_j = (j - (n-1)/2) dln. It is Fht of
// order l + 1/2, with the input weighted by r^(-1/2) and the output by sqrt(pi/2) k^(-1/2).
// For a(r) = r^(l+2) exp(-r^2/2) the exact result is sqrt(pi/2) k^(l+1) exp(-k^2/2). The
// units are those of Fht; dln and offset are in the natural-logarithm unit of the grid.
//
// Errors: those of Fht, with l + 1/2 as the order mu.
func SphericalBessel[T Float](a []T, l T, dln T, offset T, bias T, out []T, scratch []Complex[T]) error {
	return sphericalRun(a, l, dln, offset, bias, out, scratch, false)
}

// IsphericalBessel undoes SphericalBessel for the same l, dln, offset and bias (Rust:
// ispherical_bessel). The formula is that of SphericalBessel reversed, as Ifht reverses Fht.
// The units are those of SphericalBessel.
//
// Errors: those of Ifht, with l + 1/2 as the order mu.
func IsphericalBessel[T Float](a []T, l T, dln T, offset T, bias T, out []T, scratch []Complex[T]) error {
	return sphericalRun(a, l, dln, offset, bias, out, scratch, true)
}
