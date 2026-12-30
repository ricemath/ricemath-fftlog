package fftlog

import "math"

// nextZero gives the first zero of J_nu above start, or false when there is none within 16 steps.
func nextZero(nu int, start float64) (float64, bool) {
	lo := start
	fLo := math.Jn(nu, lo)
	for range 16 {
		hi := lo + 1.0
		fHi := math.Jn(nu, hi)
		if fLo*fHi <= 0.0 {
			a, b, fa := lo, hi, fLo
			for range 64 {
				mid := (a + b) / 2
				fm := math.Jn(nu, mid)
				if fa*fm <= 0.0 {
					b = mid
				} else {
					a, fa = mid, fm
				}
			}
			return (a + b) / 2, true
		}
		lo, fLo = hi, fHi
	}
	return 0, false
}

// psi gives t tanh((pi/2) sinh t) and its derivative.
func psi(t float64) (value, slope float64) {
	a := math.Pi * math.Sinh(t)
	if a > 300.0 {
		return t, 1.0
	}
	value = t * math.Tanh(0.5*a)
	slope = (float64(math.Pi*t*math.Cosh(t)) + math.Sinh(a)) / (1.0 + math.Cosh(a))
	return value, slope
}

// checkOgata checks the arguments of HankelOgata in the order of the Rust function.
func checkOgata(nu int32, k float64, n int, h float64) error {
	switch {
	case nu < 0:
		return &InvalidInputError{Name: "nu", Reason: "must be a non-negative integer"}
	case nu > 1000:
		return &InvalidInputError{Name: "nu", Reason: "must be at most 1000"}
	case !(isFinite64(k) && k > 0.0):
		return &InvalidInputError{Name: "k", Reason: "must be finite and positive"}
	case n == 0:
		return &InvalidInputError{Name: "n", Reason: "must be at least 1"}
	case !(isFinite64(h) && h > 0.0):
		return &InvalidInputError{Name: "h", Reason: "must be finite and positive"}
	}
	return nil
}

// HankelOgata gives the Hankel integral at one point k (Rust: hankel_ogata) and an error
// estimate. The integral is integral_0^inf f(x) J_nu(k x) x dx, computed with the
// double-exponential rule of Ogata: with y = k x it is k^-2 integral g(y) J_nu(y) dy for
// g(y) = y f(y/k), and the rule is pi sum_(m=1)^n w_m g(pi psi(h xi_m)/h) J_nu(pi psi(h xi_m)/h)
// psi'(h xi_m), with psi(t) = t tanh((pi/2) sinh t), xi_m = j_(nu,m)/pi for the zeros j_(nu,m)
// of J_nu and w_m = Y_nu(j_(nu,m)) / J_(nu+1)(j_(nu,m)). The unit of k is the inverse of the
// unit of x; the unit of the value is that of f times the unit of x squared. The order nu is
// a non-negative integer. The error estimate is the absolute difference between the sum of n
// terms and the sum of the first n/2 terms: an estimate, not a bound.
//
// Errors: *InvalidInputError named "nu" (negative), "k" (not finite and positive), "n"
// (zero), "h" (not finite and positive) or "f" (f gives a value that is not finite);
// *OverflowError when a zero is not found or the result does not fit.
func HankelOgata(f func(float64) float64, nu int32, k float64, n int, h float64) (float64, float64, error) {
	if err := checkOgata(nu, k, n, h); err != nil {
		return 0, 0, err
	}
	overflow := &OverflowError{Function: "hankel_ogata"}
	order := int(nu)
	half := n / 2
	sum, halfSum := 0.0, 0.0
	zero := math.Max(float64(nu), 0.5)
	for m := 1; m <= n; m++ {
		start := zero
		if m != 1 {
			start = zero + 1.0
		}
		var ok bool
		if zero, ok = nextZero(order, start); !ok {
			return 0, 0, overflow
		}
		xi := zero / math.Pi
		weight := math.Yn(order, zero) / math.Jn(order+1, zero)
		p, slope := psi(h * xi)
		y := math.Pi * p / h
		fx := f(y / k)
		if !isFinite64(fx) {
			return 0, 0, &InvalidInputError{Name: "f", Reason: "must return finite values"}
		}
		term := float64(math.Pi*weight) * fx
		sum += float64(float64(term*y)*math.Jn(order, y)) * slope
		if m == half {
			halfSum = sum
		}
	}
	scale := 1.0 / (k * k)
	value := sum * scale
	if !isFinite64(value) {
		return 0, 0, overflow
	}
	if half == 0 {
		return value, math.Abs(value), nil
	}
	return value, math.Abs(value - float64(halfSum*scale)), nil
}
