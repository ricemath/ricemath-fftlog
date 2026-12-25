package fftlog

import "math"

// positive is true when x is finite and above 0 (false for NaN).
func positive[T Float](x T) bool { return isFinite(x) && x > 0 }

// gridPoint gives center * exp(x * step) as T. The product x*step is split into a rounded
// part and its exact error, so that a large exponent does not lose digits.
func gridPoint[T Float](center, step, x float64) (T, error) {
	hi := x * step
	lo := math.FMA(x, step, -hi)
	v := fromF64[T](center * math.Exp(hi) * (1.0 + lo))
	if isFinite(v) && v > 0 {
		return v, nil
	}
	return 0, &OverflowError{Function: "log_grid"}
}

// LogGrid writes the logarithmic grid of len(out) points into out (Rust: log_grid). The
// point j is center * exp((j - (n-1)/2) * dln), so the neighbours have the ratio exp(dln)
// and the middle of the grid is center. The unit of the points is the unit of center.
//
// Errors: *InvalidInputError named "center" or "dln" when it is not finite and positive;
// *LengthError named "out" when out is empty; *OverflowError when a point does not fit in T.
// An error leaves out unchanged.
func LogGrid[T Float](center, dln T, out []T) error {
	if !positive(center) {
		return &InvalidInputError{Name: "center", Reason: "must be finite and positive"}
	}
	if !positive(dln) {
		return &InvalidInputError{Name: "dln", Reason: "must be finite and positive"}
	}
	if len(out) == 0 {
		return &LengthError{Name: "out", Expected: 1, Found: 0}
	}
	c := float64(center)
	step := float64(dln)
	half := (sizeFloat(len(out)) - 1.0) / 2.0
	// The grid is monotone: when both ends fit, all points fit.
	if _, err := gridPoint[T](c, step, -half); err != nil {
		return err
	}
	if _, err := gridPoint[T](c, step, half); err != nil {
		return err
	}
	x := -half
	for i := range out {
		v, err := gridPoint[T](c, step, x)
		if err != nil {
			return err
		}
		out[i] = v
		x++
	}
	return nil
}

// ReciprocalCenter gives the center of the partner grid, exp(offset) / center (Rust:
// reciprocal_center), in the reciprocal unit of center.
//
// Errors: *InvalidInputError named "center" when it is not finite and positive, or named
// "offset" when it is not finite; *OverflowError when the result does not fit in T.
func ReciprocalCenter[T Float](center, offset T) (T, error) {
	if !positive(center) {
		return 0, &InvalidInputError{Name: "center", Reason: "must be finite and positive"}
	}
	if !isFinite(offset) {
		return 0, &InvalidInputError{Name: "offset", Reason: "must be finite"}
	}
	v := fromF64[T](math.Exp(float64(offset) - math.Log(float64(center))))
	if isFinite(v) && v > 0 {
		return v, nil
	}
	return 0, &OverflowError{Function: "reciprocal_center"}
}
