package fftlog

import (
	"errors"
	"math"
	"strconv"
	"testing"
)

// extremeValues are the inputs of the extreme-input tests of the Rust code.
func extremeValues() []float64 {
	return []float64{
		math.NaN(), math.Inf(-1), math.Inf(1), -math.MaxFloat64, math.MaxFloat64, -1e7, 1e7, -1.0, 0.0,
		math.Float64frombits(1), 0x1p-1022, 1e-6, 0.25, 1.0,
	}
}

// replayCoefficients replays the coefficients and low_ringing_offset rows in precision T.
func replayCoefficients[T Float](t *testing.T) {
	t.Helper()
	rep := replayVector("coefficients", 128, func(args []string) ([]T, error) {
		n, err := strconv.Atoi(args[2])
		if err != nil {
			return nil, err
		}
		out := make([]Complex[T], n/2+1)
		err = Coefficients(argT[T](args[0]), argT[T](args[1]), n, argT[T](args[3]), argT[T](args[4]), out)
		flat := make([]T, 0, 2*len(out))
		for _, z := range out {
			flat = append(flat, z.Re, z.Im)
		}
		return flat, err
	})
	if rep.Rows != 36 {
		t.Errorf("rows %d, want 36", rep.Rows)
	}
	rep.finish(t)
	rep = replayScalar("low_ringing_offset", 128, func(args []string) (T, error) {
		return LowRingingOffset(argT[T](args[0]), argT[T](args[1]), argT[T](args[2]), argT[T](args[3]))
	})
	if rep.Rows != 18 {
		t.Errorf("rows %d, want 18", rep.Rows)
	}
	rep.finish(t)
}

// TestReplayCoefficientsAndLowRingingOffset replays the fixtures in both precisions.
func TestReplayCoefficientsAndLowRingingOffset(t *testing.T) {
	replayCoefficients[float64](t)
	replayCoefficients[float32](t)
}

// coefficientProperties checks the unit magnitude and the real Nyquist coefficient.
func coefficientProperties[T Float](t *testing.T) {
	t.Helper()
	eps := float64(epsilon[T]())
	for _, n := range []int{1, 2, 3, 7, 16, 31, 64, 127} {
		for _, mu := range []float64{-0.75, 0, 0.5, 3} {
			out := make([]Complex[T], n/2+2)
			tail := NewComplex(fromF64[T](7), fromF64[T](9))
			out[n/2+1] = tail
			if err := Coefficients(fromF64[T](mu), 0, n, fromF64[T](0.2), fromF64[T](0.3), out); err != nil {
				t.Fatal(err)
			}
			if out[n/2+1] != tail {
				t.Error("wrote past n/2+1")
			}
			for _, z := range out[:n/2+1] {
				if math.Abs(float64(hypot(z.Re, z.Im))-1) > 8*eps {
					t.Errorf("magnitude %v", z)
				}
			}
		}
	}
	for _, bias := range []float64{-0.2, 0, 0.2} {
		for _, initial := range []float64{-10, -0.1, 0, 0.7, 10} {
			mu, b, dln := fromF64[T](0.5), fromF64[T](bias), fromF64[T](0.2)
			offset, err := LowRingingOffset(mu, b, dln, fromF64[T](initial))
			if err != nil || math.Abs(float64(offset)-initial) > 0.1+16*eps {
				t.Fatalf("offset %v %v", offset, err)
			}
			out := make([]Complex[T], 9)
			if err := Coefficients(mu, b, 16, dln, offset, out); err != nil {
				t.Fatal(err)
			}
			if math.Abs(float64(out[8].Im)) > 256*eps {
				t.Errorf("nyquist %v", out[8])
			}
			again, _ := LowRingingOffset(mu, b, dln, offset)
			if math.Abs(float64(again)-float64(offset)) > 16*eps {
				t.Errorf("again %v %v", again, offset)
			}
		}
	}
}

// TestCoefficientsUnitMagnitudeAndNearestRealNyquist runs the properties in both precisions.
func TestCoefficientsUnitMagnitudeAndNearestRealNyquist(t *testing.T) {
	coefficientProperties[float64](t)
	coefficientProperties[float32](t)
}

// TestCoefficientsInvalidArgumentsAndShortBuffersDoNotWrite checks the names of the errors.
func TestCoefficientsInvalidArgumentsAndShortBuffersDoNotWrite(t *testing.T) {
	nan, inf := math.NaN(), math.Inf(1)
	for _, c := range []struct {
		mu, bias float64
		n        int
		dln, off float64
		name     string
	}{
		{nan, 0, 8, 0.2, 0, "mu"},
		{inf, 0, 8, 0.2, 0, "mu"},
		{0, nan, 8, 0.2, 0, "bias"},
		{0, 1, 8, 0.2, 0, "bias"},
		{0, -1, 8, 0.2, 0, "bias"},
		{-1, 0, 8, 0.2, 0, "bias"},
		{0, 0, 0, 0.2, 0, "n"},
		{0, 0, 8, 0, 0, "dln"},
		{0, 0, 8, -0.2, 0, "dln"},
		{0, 0, 8, nan, 0, "dln"},
		{0, 0, 8, inf, 0, "dln"},
		{0, 0, 8, 0x1p-1022, 0, "dln"},
		{0, 0, 8, 0.2, nan, "offset"},
		{0, 0, 8, 0.2, math.MaxFloat64, "offset"},
	} {
		out := []Complex[float64]{{3, 4}, {3, 4}, {3, 4}, {3, 4}, {3, 4}}
		namedErr(t, Coefficients(c.mu, c.bias, c.n, c.dln, c.off, out), c.name)
		for _, z := range out {
			if z != (Complex[float64]{3, 4}) {
				t.Errorf("%s wrote", c.name)
			}
		}
		if c.name != "n" {
			want := c.name
			if want == "offset" {
				want = "initial"
			}
			_, err := LowRingingOffset(c.mu, c.bias, c.dln, c.off)
			namedErr(t, err, want)
		}
	}
	namedErr(t, Coefficients(0.0, 0, 8, 0.2, 0, make([]Complex[float64], 4)), "out")
	namedErr(t, Coefficients(0.0, 0, math.MaxInt, 0.2, 0, nil), "out")
}

// extremeCoefficients runs the extreme inputs in precision T.
func extremeCoefficients[T Float](t *testing.T) {
	t.Helper()
	for _, value := range extremeValues() {
		for arg := 0; arg < 4; arg++ {
			args := [4]T{0, 0, 0.25, 0}
			args[arg] = fromF64[T](value)
			out := make([]Complex[T], 9)
			if Coefficients(args[0], args[1], 16, args[2], args[3], out) == nil {
				for _, z := range out {
					if !isFinite(z.Re) || !isFinite(z.Im) {
						t.Errorf("not finite %v", z)
					}
				}
			}
			if o, err := LowRingingOffset(args[0], args[1], args[2], args[3]); err == nil && !isFinite(o) {
				t.Errorf("offset %v", o)
			}
		}
	}
}

// TestCoefficientsExtremeInputsReturnWithoutPanicsInBothPrecisions covers the extreme inputs.
func TestCoefficientsExtremeInputsReturnWithoutPanicsInBothPrecisions(t *testing.T) {
	extremeCoefficients[float64](t)
	extremeCoefficients[float32](t)
	one := make([]Complex[float64], 1)
	var oe *OverflowError
	if err := Coefficients(1000.0, 900, 1, 0.25, 0, one); !errors.As(err, &oe) || oe.Function != "coefficients" {
		t.Errorf("float64 overflow: %v", err)
	}
	one32 := make([]Complex[float32], 1)
	if err := Coefficients(float32(100), 50, 1, 0.25, 0, one32); !errors.As(err, &oe) || oe.Function != "coefficients" {
		t.Errorf("float32 overflow: %v", err)
	}
}
