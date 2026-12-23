package fftlog

import "math"

// The uncertainty functions: each sample has an independent standard uncertainty. Each
// transform is linear, y = A x, so var(y_k) = sum_j (A_kj std_dev_j)^2 exactly. The kernel of
// the logarithmic transforms depends only on the difference of the grid positions, so the sum
// is one circular convolution with the squared kernel.

// FhtUScratchLen gives the number of Complex values that the real transforms with
// uncertainty (FhtU, IfhtU, SphericalBesselU, IsphericalBesselU) need in scratch for n
// points: 2n plus the work length of the Fourier transform (Rust: fht_u_scratch_len). ok is
// false when n is 0 or the size does not fit in int.
func FhtUScratchLen(n int) (length int, ok bool) {
	work, ok := workLen(n)
	if !ok || n > (math.MaxInt-work)/2 {
		return 0, false
	}
	return 2*n + work, true
}

// checkSigma checks std_dev: one value for all samples, or one for each; finite, not negative.
func checkSigma[T Float](sigma []T, n int) error {
	if len(sigma) != 1 && len(sigma) != n {
		return &LengthError{Name: "std_dev", Expected: n, Found: len(sigma)}
	}
	for _, s := range sigma {
		if !isFinite(s) || s < 0 {
			return &InvalidInputError{Name: "std_dev", Reason: "must be finite and not negative"}
		}
	}
	return nil
}

// square gives the square of the uncertainty of sample i (the first value when there is one).
func square[T Float](sigma []T, i int) T {
	s := float64(sigma[0])
	if i < len(sigma) {
		s = float64(sigma[i])
	}
	return fromF64[T](s * s)
}

// deviation gives the square root of v, or 0 when v is not positive.
func deviation[T Float](v T) T {
	if v > 0 {
		return fromF64[T](math.Sqrt(float64(v)))
	}
	return 0
}

// squaredKernel puts the squared kernel of the transform in h, as its circular convolution.
func squaredKernel[T Float](h, work []Complex[T], p transformArgs[T]) error {
	n := len(h)
	half := n/2 + 1
	if err := Coefficients(p.mu, p.bias, n, p.dln, p.offset, h[:half]); err != nil {
		return err
	}
	if n%2 == 0 {
		h[half-1].Im = 0
	}
	if p.inverse {
		for _, c := range h[:half] {
			if c.Re == 0 && c.Im == 0 {
				return &InvalidInputError{Name: "offset", Reason: "must give nonzero inverse coefficients"}
			}
		}
	}
	for j := half; j < n; j++ {
		m := h[n-j]
		h[j] = Complex[T]{m.Re, -m.Im}
	}
	if p.inverse {
		for i, c := range h {
			amplitude := hypot(c.Re, c.Im)
			h[i] = Complex[T]{(c.Re / amplitude) / amplitude, -(c.Im / amplitude) / amplitude}
		}
	}
	if !fftTransform(h, work, true) {
		return overflowError()
	}
	for i, c := range h {
		h[i] = Complex[T]{c.Re * c.Re, 0}
	}
	if !fftTransform(h, work, false) {
		return overflowError()
	}
	return nil
}

// varianceInput puts the weighted squared uncertainties into v.
func varianceInput[T Float](sigma []T, p transformArgs[T], v []Complex[T]) error {
	n := len(v)
	q := float64(p.bias) + p.tilt
	size := sizeFloat(n)
	center := (size - 1.0) / 2.0
	spacing, shift := float64(p.dln), float64(p.offset)
	index := 0.0
	for j := range v {
		source, position := j, index
		if p.inverse {
			source, position = n-1-j, size-1.0-index
		}
		x := (position - center) * spacing
		exponent := -q * x
		if p.inverse {
			exponent = float64(q*(x+shift)) - p.logScale
		}
		w, err := weighted(square(sigma, source), 2.0*exponent)
		if err != nil {
			return err
		}
		v[j] = Complex[T]{w, 0}
		index++
	}
	return nil
}

// varianceOutput puts the standard deviations of the output into outStd.
func varianceOutput[T Float](p transformArgs[T], v []Complex[T], outStd []T) error {
	n := len(v)
	q := float64(p.bias) + p.tilt
	size := sizeFloat(n)
	center := (size - 1.0) / 2.0
	spacing, shift := float64(p.dln), float64(p.offset)
	index := 0.0
	for k := range n {
		x := (index - center) * spacing
		exponent := float64(-q*(x+shift)) + p.logScale
		source := n - 1 - k
		if p.inverse {
			exponent, source = q*x, k
		}
		sum := v[source].Re
		if math.IsNaN(float64(sum)) || sum <= 0 {
			sum = 0
		}
		w, err := weighted(sum, 2.0*exponent)
		if err != nil {
			return err
		}
		outStd[k] = deviation(w)
		index++
	}
	return nil
}

// variance gives the standard deviations of a real transform with the checks of the Rust code.
func variance[T Float](a, sigma []T, p transformArgs[T], outStd []T, scratch []Complex[T]) error {
	n := len(a)
	if !finiteSamples(a) {
		return &InvalidInputError{Name: "a", Reason: "must be nonempty and contain finite values"}
	}
	if err := checkSigma(sigma, n); err != nil {
		return err
	}
	if err := checkLength("out_std", len(outStd), n); err != nil {
		return err
	}
	needed, ok := FhtUScratchLen(n)
	if !ok {
		return overflowError()
	}
	if err := checkLength("scratch", len(scratch), needed); err != nil {
		return err
	}
	h, v, work := scratch[:n], scratch[n:2*n], scratch[2*n:needed]
	if err := squaredKernel(h, work, p); err != nil {
		return err
	}
	if err := varianceInput(sigma, p, v); err != nil {
		return err
	}
	if !fftTransform(v, work, false) {
		return overflowError()
	}
	for i, kernel := range h {
		v[i] = v[i].mul(kernel)
	}
	if !fftTransform(v, work, true) {
		return overflowError()
	}
	return varianceOutput(p, v, outStd)
}

// transformWithStd runs the variance, then the plain transform, for the four real functions.
func transformWithStd[T Float](a, stdDev []T, p transformArgs[T], out, outStd []T, scratch []Complex[T]) error {
	if err := checkLength("out", len(out), len(a)); err != nil {
		return err
	}
	if err := variance(a, stdDev, p, outStd, scratch); err != nil {
		return err
	}
	return runTransform(a, p, out, scratch)
}

// plainArgs gives the arguments of Fht or Ifht from the parameters [mu, dln, offset, bias].
func plainArgs[T Float](parameters [4]T, inverse bool) transformArgs[T] {
	return transformArgs[T]{
		mu: parameters[0], dln: parameters[1], offset: parameters[2],
		bias: parameters[3], inverse: inverse,
	}
}

// sphericalArgs gives the arguments of the spherical transforms from [l, dln, offset, bias].
func sphericalArgs[T Float](parameters [4]T, inverse bool) transformArgs[T] {
	tilt, logScale := sphericalShape()
	p := plainArgs(parameters, inverse)
	p.mu = sphericalOrder(parameters[0])
	p.tilt, p.logScale = tilt, logScale
	return p
}

// FhtU gives Fht of a and the standard deviation of each output (Rust: fht_u). The
// uncertainty of the samples is stdDev: one value for all, or one for each. The formula is
// var(y_k) = sum_j (A_kj stdDev_j)^2, exact for independent samples. parameters are
// [mu, dln, offset, bias] as in Fht. out is the same, bit for bit, as that of Fht. The unit
// of outStd is the unit of out. scratch needs FhtUScratchLen items.
//
// Errors: those of Fht, *InvalidInputError named "std_dev" (negative or not finite),
// *LengthError named "std_dev" (not 1 and not len(a)) or "out_std" (shorter than a).
func FhtU[T Float](a []T, stdDev []T, parameters [4]T, out []T, outStd []T, scratch []Complex[T]) error {
	return transformWithStd(a, stdDev, plainArgs(parameters, false), out, outStd, scratch)
}

// IfhtU gives Ifht of a and the standard deviation of each output (Rust: ifht_u). The formula
// and the units are those of FhtU, for the inverse transform.
//
// Errors: those of FhtU and Ifht.
func IfhtU[T Float](a []T, stdDev []T, parameters [4]T, out []T, outStd []T, scratch []Complex[T]) error {
	return transformWithStd(a, stdDev, plainArgs(parameters, true), out, outStd, scratch)
}

// SphericalBesselU gives SphericalBessel of a and the standard deviation of each output
// (Rust: spherical_bessel_u). parameters are [l, dln, offset, bias]. The formula and the units
// are those of FhtU, with order l + 1/2.
//
// Errors: those of FhtU and SphericalBessel.
func SphericalBesselU[T Float](a []T, stdDev []T, parameters [4]T, out []T, outStd []T, scratch []Complex[T]) error {
	return transformWithStd(a, stdDev, sphericalArgs(parameters, false), out, outStd, scratch)
}

// IsphericalBesselU gives IsphericalBessel of a and the standard deviation of each output
// (Rust: ispherical_bessel_u). The formula and the units are those of SphericalBesselU.
//
// Errors: those of IfhtU and IsphericalBessel.
func IsphericalBesselU[T Float](a []T, stdDev []T, parameters [4]T, out []T, outStd []T, scratch []Complex[T]) error {
	return transformWithStd(a, stdDev, sphericalArgs(parameters, true), out, outStd, scratch)
}

// mellinVariance fills outVar from the squared uncertainties in v (after the transform).
func mellinVariance[T Float](v []Complex[T], dln T, outVar [][3]T) {
	n := len(v)
	size := sizeFloat(n)
	total := float64(v[0].Re) * size
	halfSquare := 0.5 * float64(dln) * float64(dln)
	for m := range n {
		raw := v[(2*m)%n]
		rotated := raw.mul(phase[T](2.0*signedIndex(m, n), size, -1.0))
		re, im := float64(rotated.Re)*size, float64(rotated.Im)*size
		outVar[m] = [3]T{
			fromF64[T](math.Max(float64(halfSquare*(total+re)), 0.0)),
			fromF64[T](math.Max(float64(halfSquare*(total-re)), 0.0)),
			fromF64[T](halfSquare * im),
		}
	}
}

// MellinU gives Mellin of a and the variances of its real and imaginary parts and their
// covariance (Rust: mellin_u). outVar[m] is [var(re), var(im), cov(re, im)] of out[m]. The
// formula is var = sum_j (A_mj stdDev_j)^2, exact for independent samples; the unit of the
// variances is the square of the unit of out. scratch needs MellinScratchLen items. stdDev
// is one value for all samples, or one for each.
//
// Errors: those of Mellin, *InvalidInputError named "std_dev" (negative or not finite),
// *LengthError named "std_dev" (not 1 and not len(a)) or "out_var" (shorter than a).
func MellinU[T Float](a []T, stdDev []T, dln T, c T, out []Complex[T], outVar [][3]T, scratch []Complex[T]) error {
	n := len(a)
	if !finiteSamples(a) {
		return &InvalidInputError{Name: "a", Reason: "must be nonempty and contain finite values"}
	}
	if err := checkSigma(stdDev, n); err != nil {
		return err
	}
	if err := checkLength("out_var", len(outVar), n); err != nil {
		return err
	}
	if err := Mellin(a, dln, c, out, scratch); err != nil {
		return err
	}
	scratch, err := mellinPrepare(n, dln, c, scratch)
	if err != nil {
		return err
	}
	v, work := scratch[:n], scratch[n:]
	size := sizeFloat(n)
	center := (size - 1.0) / 2.0
	index := 0.0
	for j := range v {
		u := (index - center) * float64(dln)
		w, werr := weighted(square(stdDev, j), 2.0*float64(c)*u)
		if werr != nil {
			return werr
		}
		v[j] = Complex[T]{w, 0}
		index++
	}
	if !fftTransform(v, work, true) {
		return overflowError()
	}
	mellinVariance(v, dln, outVar)
	return nil
}

// AmplitudePhaseStd gives the standard deviations of the amplitude and of the phase of the
// complex value re + i im (Rust: amplitude_phase_std), from the variances varRe and varIm
// and the covariance cov. With r2 = re^2 + im^2 the amplitude variance is
// (re^2 varRe + im^2 varIm + 2 re im cov) / r2 and the phase variance is
// (im^2 varRe + re^2 varIm - 2 re im cov) / r2^2. The amplitude has the unit of re; the
// phase is in radians.
//
// Errors: *InvalidInputError named "y" when a value is not finite, a variance is negative, or
// the value is zero within its uncertainty (r2 <= varRe + varIm).
func AmplitudePhaseStd[T Float](re T, im T, varRe T, varIm T, cov T) (T, T, error) {
	x, y, vr, vi, c := float64(re), float64(im), float64(varRe), float64(varIm), float64(cov)
	for _, v := range [5]float64{x, y, vr, vi, c} {
		if !isFinite64(v) {
			return 0, 0, &InvalidInputError{Name: "y", Reason: "needs finite values and nonnegative variances"}
		}
	}
	if vr < 0.0 || vi < 0.0 {
		return 0, 0, &InvalidInputError{Name: "y", Reason: "needs finite values and nonnegative variances"}
	}
	r2 := float64(x*x) + float64(y*y)
	if r2 <= vr+vi {
		return 0, 0, &InvalidInputError{Name: "y", Reason: "is zero within its uncertainty"}
	}
	amplitude := (float64(float64(x*x)*vr) + float64(float64(y*y)*vi) + float64(float64(2.0*x)*y*c)) / r2
	phaseVar := (float64(float64(y*y)*vr) + float64(float64(x*x)*vi) - float64(float64(2.0*x)*y*c)) / (r2 * r2)
	return fromF64[T](math.Sqrt(math.Max(amplitude, 0.0))), fromF64[T](math.Sqrt(math.Max(phaseVar, 0.0))), nil
}
