package fftlog

import "math"

// realParts gives the real parts of the two gamma arguments, (mu+1+bias)/2 and (mu+1-bias)/2.
func realParts(mu, bias float64) (up, down float64, err error) {
	if !isFinite64(mu) {
		return 0, 0, &InvalidInputError{Name: "mu", Reason: "must be finite"}
	}
	up = (mu + 1.0 + bias) / 2.0
	down = (mu + 1.0 - bias) / 2.0
	if !(isFinite64(bias) && up > 0.0 && down > 0.0 && up <= 1e6 && down <= 1e6) {
		return 0, 0, &InvalidInputError{
			Name:   "bias",
			Reason: "must be finite and give gamma real parts above 0 and at most 1e6",
		}
	}
	return up, down, nil
}

// checkSpacing checks that dln is finite and above 0.
func checkSpacing(dln float64) error {
	if !(isFinite64(dln) && dln > 0.0) {
		return &InvalidInputError{Name: "dln", Reason: "must be finite and above 0"}
	}
	return nil
}

// logU gives the logarithm of the coefficient at the angular frequency y, before the offset.
func logU(up, down, bias, y float64) (Complex[float64], error) {
	numerator, err := LnGamma(Complex[float64]{up, y / 2.0})
	if err != nil {
		return Complex[float64]{}, err
	}
	denominator, err := LnGamma(Complex[float64]{down, -y / 2.0})
	if err != nil {
		return Complex[float64]{}, err
	}
	return Complex[float64]{
		float64(bias*math.Ln2) + numerator.Re - denominator.Re,
		float64(y*math.Ln2) + numerator.Im - denominator.Im,
	}, nil
}

// checkCoefficientArgs checks the arguments of Coefficients in the order of the Rust code
// and gives up, down and max_y.
func checkCoefficientArgs[T Float](mu, bias T, n int, dln, offset T, outLen int) (up, down, maxY float64, err error) {
	up, down, err = realParts(float64(mu), float64(bias))
	if err != nil {
		return 0, 0, 0, err
	}
	if err = checkSpacing(float64(dln)); err != nil {
		return 0, 0, 0, err
	}
	if n <= 0 {
		return 0, 0, 0, &InvalidInputError{Name: "n", Reason: "must be above 0"}
	}
	required := n/2 + 1
	if outLen < required {
		return 0, 0, 0, &LengthError{Name: "out", Expected: required, Found: outLen}
	}
	maxY = (sizeFloat(n/2) / sizeFloat(n)) * (2 * math.Pi / float64(dln))
	if !isFinite64(maxY) || maxY/2.0 > 1e6 {
		return 0, 0, 0, &InvalidInputError{Name: "dln", Reason: "must give gamma imaginary parts of at most 1e6"}
	}
	off := float64(offset)
	if !isFinite64(off) || !isFinite64(maxY*off) {
		return 0, 0, 0, &InvalidInputError{Name: "offset", Reason: "must be finite and give a finite phase product"}
	}
	return up, down, maxY, nil
}

// Coefficients writes the FFTLog coefficients u_m, m = 0 to n/2, into out[:n/2+1] (Rust:
// coefficients). With y = 2 pi m / (n dln), the coefficient is
// exp(Re L) (cos(Im L - y offset) + i sin(Im L - y offset)), where
// L = bias ln 2 + i y ln 2 + ln gamma((mu+1+bias)/2 + i y/2) - ln gamma((mu+1-bias)/2 - i y/2).
// The unit of dln and offset is the natural-logarithm unit of the grid; the phase is in radians.
//
// Errors: *InvalidInputError named "mu", "bias", "dln", "n" or "offset" for that argument;
// *LengthError named "out" when out has fewer than n/2+1 values; *OverflowError when a part
// does not fit in T. An error leaves out unchanged.
func Coefficients[T Float](mu, bias T, n int, dln, offset T, out []Complex[T]) error {
	up, down, _, err := checkCoefficientArgs(mu, bias, n, dln, offset, len(out))
	if err != nil {
		return err
	}
	required := n/2 + 1
	size := sizeFloat(n)
	frequency := 2 * math.Pi / float64(dln)
	off := float64(offset)
	// Compute into a temporary slice first, so an overflow leaves out unchanged.
	result := make([]Complex[T], required)
	m := 0.0
	for i := range result {
		y := (m / size) * frequency
		value, err := logU(up, down, float64(bias), y)
		if err != nil {
			return err
		}
		amplitude := math.Exp(value.Re)
		phase := value.Im - float64(y*off)
		re := fromF64[T](amplitude * math.Cos(phase))
		im := fromF64[T](amplitude * math.Sin(phase))
		if !isFinite(re) || !isFinite(im) {
			return &OverflowError{Function: "coefficients"}
		}
		result[i] = Complex[T]{re, im}
		m++
	}
	copy(out, result)
	return nil
}

// LowRingingOffset gives the offset nearest to initial that makes the Nyquist coefficient
// real (Rust: low_ringing_offset): initial + remainder(base - initial, dln), where
// base = Im L(y = pi/dln) / y and L is as in Coefficients. The unit is that of dln.
//
// Errors: *InvalidInputError named "mu", "bias", "dln" or "initial" for that argument;
// *OverflowError when the result does not fit in T.
func LowRingingOffset[T Float](mu, bias, dln, initial T) (T, error) {
	up, down, err := realParts(float64(mu), float64(bias))
	if err != nil {
		return 0, err
	}
	d := float64(dln)
	if err = checkSpacing(d); err != nil {
		return 0, err
	}
	y := math.Pi / d
	if !isFinite64(y) || y/2.0 > 1e6 {
		return 0, &InvalidInputError{Name: "dln", Reason: "must give gamma imaginary parts of at most 1e6"}
	}
	init := float64(initial)
	if !isFinite64(init) || !isFinite64(init/d) {
		return 0, &InvalidInputError{Name: "initial", Reason: "must be finite and give a finite initial / dln"}
	}
	value, err := logU(up, down, float64(bias), y)
	if err != nil {
		return 0, err
	}
	base := value.Im / y
	result := fromF64[T](init + math.Remainder(base-init, d))
	if !isFinite(result) {
		return 0, &OverflowError{Function: "low_ringing_offset"}
	}
	return result, nil
}
