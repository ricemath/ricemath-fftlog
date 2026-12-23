package fftlog

import "math"

// MellinScratchLen gives the number of Complex values that Mellin, InverseMellin and MellinU
// need in scratch for n points: n plus the work length of the Fourier transform
// (Rust: mellin_scratch_len). ok is false when n is 0 or the size does not fit in int.
func MellinScratchLen(n int) (length int, ok bool) {
	work, ok := workLen(n)
	if !ok || work > math.MaxInt-n {
		return 0, false
	}
	return n + work, true
}

// signedIndex gives the signed frequency index of output m: m up to n/2, then m - n.
func signedIndex(m, n int) float64 {
	if m > n/2 {
		return -sizeFloat(n - m)
	}
	return sizeFloat(m)
}

// phase gives cos and sin of sign*pi*(m (n-1)/n), reduced modulo 2 pi first.
func phase[T Float](m, n, sign float64) Complex[T] {
	turns := math.Remainder(m*(n-1.0)/n, 2.0)
	angle := sign * math.Pi * turns
	return Complex[T]{fromF64[T](math.Cos(angle)), fromF64[T](math.Sin(angle))}
}

// mellinPrepare checks dln, c and the scratch length; it gives the scratch items it needs.
func mellinPrepare[T Float](samples int, dln, c T, scratch []Complex[T]) ([]Complex[T], error) {
	if !(isFinite(dln) && dln > 0) {
		return nil, &InvalidInputError{Name: "dln", Reason: "must be finite and positive"}
	}
	if !isFinite(c) {
		return nil, &InvalidInputError{Name: "c", Reason: "must be finite"}
	}
	needed, ok := MellinScratchLen(samples)
	if !ok {
		return nil, overflowError()
	}
	if err := checkLength("scratch", len(scratch), needed); err != nil {
		return nil, err
	}
	return scratch[:needed], nil
}

// finiteSamples is true when a is nonempty and all values are finite.
func finiteSamples[T Float](a []T) bool {
	if len(a) == 0 {
		return false
	}
	for _, v := range a {
		if !isFinite(v) {
			return false
		}
	}
	return true
}

// Mellin gives the Mellin transform of samples a on a logarithmic grid, on the line with real
// part c (Rust: mellin). The formula is M(c + i t) = integral a(x) x^(c-1) dx with x = exp(u),
// computed as dln sum_j a_j exp(c u_j) exp(i t_m u_j) with u_j = (j - (n-1)/2) dln and
// t_m = 2 pi m / (n dln). The unit of dln and u is the natural-logarithm unit of the grid;
// the unit of the result is that of a. out[m] is in Fourier order: for m > n/2 the index is
// m - n. scratch needs MellinScratchLen items. An error can leave out changed.
//
// Errors: *InvalidInputError named "a" (empty or not finite), "dln" (not finite and
// positive) or "c" (not finite); *LengthError named "out" or "scratch" when too short;
// *OverflowError when a weight exp(c u) or a result does not fit.
func Mellin[T Float](a []T, dln T, c T, out []Complex[T], scratch []Complex[T]) error {
	n := len(a)
	if !finiteSamples(a) {
		return &InvalidInputError{Name: "a", Reason: "must be nonempty and contain finite values"}
	}
	if err := checkLength("out", len(out), n); err != nil {
		return err
	}
	scratch, err := mellinPrepare(n, dln, c, scratch)
	if err != nil {
		return err
	}
	work := scratch[n:]
	data := out[:n]
	size := sizeFloat(n)
	center := (size - 1.0) / 2.0
	index := 0.0
	for i, input := range a {
		u := (index - center) * float64(dln)
		w, werr := weighted(input, float64(c)*u)
		if werr != nil {
			return werr
		}
		data[i] = Complex[T]{w, 0}
		index++
	}
	if !fftTransform(data, work, true) {
		return overflowError()
	}
	scale := size * float64(dln)
	for m := range data {
		rotated := data[m].mul(phase[T](signedIndex(m, n), size, -1.0))
		re := fromF64[T](float64(rotated.Re) * scale)
		im := fromF64[T](float64(rotated.Im) * scale)
		if !(isFinite(re) && isFinite(im)) {
			return overflowError()
		}
		data[m] = Complex[T]{re, im}
	}
	return nil
}

// InverseMellin undoes Mellin: it gives the samples from the transform values m, for the
// same dln and c (Rust: inverse_mellin). The input is in the order of the output of Mellin.
// The formula is the inverse Fourier sum divided by n dln, then weighted by exp(-c u_j); the
// result is the real part, since the input of a real function is conjugate symmetric. The
// unit is that of the samples. scratch needs MellinScratchLen items.
//
// Errors: those of Mellin, and *InvalidInputError named "m" when m is empty or not finite.
func InverseMellin[T Float](m []Complex[T], dln T, c T, out []T, scratch []Complex[T]) error {
	n := len(m)
	valid := n > 0
	for _, v := range m {
		valid = valid && isFinite(v.Re) && isFinite(v.Im)
	}
	if !valid {
		return &InvalidInputError{Name: "m", Reason: "must be nonempty and contain finite values"}
	}
	if err := checkLength("out", len(out), n); err != nil {
		return err
	}
	scratch, err := mellinPrepare(n, dln, c, scratch)
	if err != nil {
		return err
	}
	data, work := scratch[:n], scratch[n:]
	size := sizeFloat(n)
	center := (size - 1.0) / 2.0
	for i, input := range m {
		data[i] = input.mul(phase[T](signedIndex(i, n), size, 1.0))
	}
	if !fftTransform(data, work, false) {
		return overflowError()
	}
	scale := 1.0 / (size * float64(dln))
	index := 0.0
	for i, v := range data {
		u := (index - center) * float64(dln)
		g := fromF64[T](float64(v.Re) * scale)
		w, werr := weighted(g, -float64(c)*u)
		if werr != nil {
			return werr
		}
		out[i] = w
		index++
	}
	return nil
}
