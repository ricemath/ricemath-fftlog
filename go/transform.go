package fftlog

import "math"

// FhtScratchLen gives the number of Complex values that Fht and Ifht need in scratch for n
// points: n + (n/2 + 1) + the work length of the Fourier transform (Rust: fht_scratch_len).
// ok is false when n is 0 or the size does not fit in int.
func FhtScratchLen(n int) (length int, ok bool) {
	if n <= 0 || n > math.MaxInt-(n/2+1) {
		return 0, false
	}
	base := n + n/2 + 1
	work, ok := workLen(n)
	if !ok || work > math.MaxInt-base {
		return 0, false
	}
	return base + work, true
}

// overflowError is the error of a value that does not fit, for Fht and Ifht.
func overflowError() error { return &OverflowError{Function: "fht/ifht"} }

// checkLength gives a LengthError when found is below expected.
func checkLength(name string, found, expected int) error {
	if found < expected {
		return &LengthError{Name: name, Expected: expected, Found: found}
	}
	return nil
}

// weighted gives value * exp(exponent) as T.
func weighted[T Float](value T, exponent float64) (T, error) {
	weight := math.Exp(exponent)
	if !isFinite64(weight) {
		return 0, &InvalidInputError{Name: "bias", Reason: "must give finite weights"}
	}
	result := fromF64[T](float64(value) * weight)
	if !isFinite(result) {
		return 0, overflowError()
	}
	return result, nil
}

// transformArgs holds the parameters of one run of the transform.
type transformArgs[T Float] struct {
	mu, dln, offset, bias T
	// tilt and logScale are the shape of the transform: 0 and 0 for Fht and Ifht.
	tilt, logScale float64
	inverse        bool
}

// prepare checks the arguments and fills the coefficients in c; it gives c, data and work.
func prepare[T Float](a []T, p transformArgs[T], out []T, scratch []Complex[T]) (c, data, work []Complex[T], err error) {
	n := len(a)
	if n == 0 {
		return nil, nil, nil, &InvalidInputError{Name: "a", Reason: "must be nonempty and contain finite values"}
	}
	for _, v := range a {
		if !isFinite(v) {
			return nil, nil, nil, &InvalidInputError{Name: "a", Reason: "must be nonempty and contain finite values"}
		}
	}
	if err = checkLength("out", len(out), n); err != nil {
		return nil, nil, nil, err
	}
	needed, ok := FhtScratchLen(n)
	if !ok {
		return nil, nil, nil, overflowError()
	}
	if err = checkLength("scratch", len(scratch), needed); err != nil {
		return nil, nil, nil, err
	}
	scratch = scratch[:needed]
	c, rest := scratch[:n/2+1], scratch[n/2+1:]
	if err = Coefficients(p.mu, p.bias, n, p.dln, p.offset, c); err != nil {
		return nil, nil, nil, err
	}
	if n%2 == 0 {
		c[len(c)-1].Im = 0
	}
	if p.inverse {
		for _, v := range c {
			if v.Re == 0 && v.Im == 0 {
				return nil, nil, nil, &InvalidInputError{Name: "offset", Reason: "must give nonzero inverse coefficients"}
			}
		}
	}
	return c, rest[:n], rest[n:], nil
}

// weightInput puts the weighted input into data, as real numbers.
func weightInput[T Float](a []T, p transformArgs[T], data []Complex[T]) error {
	center := (sizeFloat(len(a)) - 1.0) / 2.0
	q := float64(p.bias) + p.tilt
	spacing := float64(p.dln)
	shift := float64(p.offset)
	index := 0.0
	for i, input := range a {
		x := (index - center) * spacing
		exponent := -q * x
		if p.inverse {
			exponent = float64(q*(x+shift)) - p.logScale
		}
		w, err := weighted(input, exponent)
		if err != nil {
			return err
		}
		data[i] = Complex[T]{w, 0}
		index++
	}
	return nil
}

// applyCoefficients multiplies (or, for the inverse, divides) data by the coefficients.
func applyCoefficients[T Float](data, c []Complex[T], inverse bool) {
	n := len(data)
	for j := range data {
		frequency := j
		if j > n/2 {
			frequency = n - j
		}
		coefficient := c[frequency]
		if j > n/2 {
			coefficient.Im = -coefficient.Im
		}
		if !inverse {
			data[j] = data[j].mul(coefficient)
			continue
		}
		// Scale before division so that a squared coefficient cannot overflow.
		v := data[j]
		amplitude := hypot(coefficient.Re, coefficient.Im)
		re := coefficient.Re / amplitude
		im := coefficient.Im / amplitude
		data[j] = Complex[T]{
			(T(v.Re*re) + T(v.Im*im)) / amplitude,
			(T(v.Im*re) - T(v.Re*im)) / amplitude,
		}
	}
}

// weightOutput weights the real parts of data by the output exponent.
func weightOutput[T Float](p transformArgs[T], data []Complex[T]) error {
	center := (sizeFloat(len(data)) - 1.0) / 2.0
	q := float64(p.bias) + p.tilt
	spacing := float64(p.dln)
	shift := float64(p.offset)
	index := 0.0
	for i := range data {
		x := (index - center) * spacing
		exponent := float64(-q*(x+shift)) + p.logScale
		if p.inverse {
			exponent = q * x
		}
		w, err := weighted(data[i].Re, exponent)
		if err != nil {
			return err
		}
		data[i].Re = w
		index++
	}
	return nil
}

// reverse reverses data in place.
func reverse[T Float](data []Complex[T]) {
	for i, j := 0, len(data)-1; i < j; i, j = i+1, j-1 {
		data[i], data[j] = data[j], data[i]
	}
}

// runTransform is the common code of Fht and Ifht.
func runTransform[T Float](a []T, p transformArgs[T], out []T, scratch []Complex[T]) error {
	c, data, work, err := prepare(a, p, out, scratch)
	if err != nil {
		return err
	}
	if err = weightInput(a, p, data); err != nil {
		return err
	}
	if p.inverse {
		reverse(data)
	}
	if !fftTransform(data, work, false) {
		return overflowError()
	}
	applyCoefficients(data, c, p.inverse)
	if !fftTransform(data, work, true) {
		return overflowError()
	}
	if !p.inverse {
		reverse(data)
	}
	if err = weightOutput(p, data); err != nil {
		return err
	}
	for i, v := range data {
		out[i] = v.Re
	}
	return nil
}

// Fht gives the fast Hankel transform of a on a logarithmic grid of spacing dln (Rust: fht).
// With the bias q = bias, the result is
// out(k_j) = integral of a(r) (k r)^q... J_mu(k r) dr in the discrete FFTLog form: the input is
// weighted by exp(-q x), convolved with the coefficients of Coefficients, and weighted by
// exp(-q (x + offset)). The units are those of the input; dln and offset are in the
// natural-logarithm unit of the grid.
//
// Errors: *InvalidInputError named "a" (empty or not finite), "mu", "bias", "dln",
// "offset" (as in Coefficients) or "bias" when the weights are not finite; *LengthError
// named "out" (fewer than len(a)) or "scratch" (fewer than FhtScratchLen); *OverflowError
// when a value does not fit in T. A rejected argument or short buffer leaves out unchanged.
func Fht[T Float](a []T, mu, dln, offset, bias T, out []T, scratch []Complex[T]) error {
	return runTransform(a, transformArgs[T]{mu: mu, dln: dln, offset: offset, bias: bias}, out, scratch)
}

// Ifht gives the inverse of Fht for the same mu, dln, offset and bias (Rust: ifht). It
// divides by the coefficients of Coefficients, so the formula is that of Fht reversed. The
// units are those of Fht.
//
// Errors: those of Fht, and *InvalidInputError named "offset" when a coefficient is 0.
func Ifht[T Float](a []T, mu, dln, offset, bias T, out []T, scratch []Complex[T]) error {
	return runTransform(a, transformArgs[T]{mu: mu, dln: dln, offset: offset, bias: bias, inverse: true}, out, scratch)
}
