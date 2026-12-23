package fftlog

import (
	"errors"
	"math"
	"testing"
)

// namedErr checks that err is an InvalidInputError or LengthError with the given name.
func namedErr(t *testing.T, err error, name string) {
	t.Helper()
	var ii *InvalidInputError
	var le *LengthError
	switch {
	case errors.As(err, &ii):
		if ii.Name != name {
			t.Errorf("name %q, want %q", ii.Name, name)
		}
	case errors.As(err, &le):
		if le.Name != name {
			t.Errorf("name %q, want %q", le.Name, name)
		}
	default:
		t.Errorf("want an argument error for %s, got %v", name, err)
	}
}

// gridRatios checks that neighbours have the ratio e^dln.
func gridRatios[T Float](t *testing.T, center, dln float64, n int) {
	t.Helper()
	r := make([]T, n)
	if err := LogGrid(fromF64[T](center), fromF64[T](dln), r); err != nil {
		t.Fatal(err)
	}
	eps := float64(epsilon[T]())
	want := math.Exp(float64(fromF64[T](dln)))
	for i := 1; i < n; i++ {
		q := float64(r[i]) / float64(r[i-1])
		if math.Abs(q/want-1) > 4*eps {
			t.Errorf("n=%d q=%g want=%g", n, q, want)
		}
	}
	if n%2 == 1 && math.Abs(float64(r[n/2])/float64(fromF64[T](center))-1) > 2*eps {
		t.Errorf("middle %g", r[n/2])
	}
}

// TestLogGridNeighboursHaveTheRatioEToDln sweeps sizes in both precisions.
func TestLogGridNeighboursHaveTheRatioEToDln(t *testing.T) {
	for _, n := range []int{1, 2, 3, 4, 5, 7, 8, 16, 31, 64, 100, 255, 256, 1000} {
		for _, c := range [][2]float64{{1, 0.01}, {0.37, 0.1}, {25, 0.1}, {1e-3, 0.05}} {
			gridRatios[float64](t, c[0], c[1], n)
			gridRatios[float32](t, c[0], c[1], n)
		}
	}
}

// TestLogGridSymmetricAndReciprocalCenterHasTheProduct checks the symmetry and the partner.
func TestLogGridSymmetricAndReciprocalCenterHasTheProduct(t *testing.T) {
	var r [8]float64
	if err := LogGrid(2.0, 0.3, r[:]); err != nil {
		t.Fatal(err)
	}
	for j := 0; j < 4; j++ {
		if math.Abs(r[j]*r[7-j]/4-1) >= 1e-14 {
			t.Errorf("j=%d", j)
		}
	}
	k, err := ReciprocalCenter(2.0, 0.75)
	if err != nil || math.Abs(k*2/math.Exp(0.75)-1) >= 1e-15 {
		t.Errorf("k=%v %v", k, err)
	}
	k32, err := ReciprocalCenter(float32(3), -0.5)
	if err != nil || math.Abs(float64(k32)*3/math.Exp(-0.5)-1) >= 1e-6 {
		t.Errorf("k32=%v %v", k32, err)
	}
}

// TestLogGridErrorsNameTheArgument checks the errors of LogGrid and ReciprocalCenter.
func TestLogGridErrorsNameTheArgument(t *testing.T) {
	r := []float64{1, 1, 1}
	bad := []float64{0, -1, math.NaN(), math.Inf(1)}
	for _, c := range bad {
		namedErr(t, LogGrid(c, 0.1, r), "center")
		namedErr(t, LogGrid(1.0, c, r), "dln")
	}
	namedErr(t, LogGrid(1.0, 0.1, nil), "out")
	if r[0] != 1 || r[1] != 1 || r[2] != 1 {
		t.Error("written")
	}
	if err := LogGrid(1.0, 1000.0, r); !errors.Is(err, ErrOverflow) {
		t.Errorf("overflow %v", err)
	}
	r32 := []float32{1, 1, 1}
	if err := LogGrid(float32(1), 200, r32); !errors.Is(err, ErrOverflow) {
		t.Errorf("overflow32 %v", err)
	}
	if r[0] != 1 || r[2] != 1 || r32[0] != 1 {
		t.Error("overflow wrote")
	}
	for _, c := range []struct {
		center, offset float64
		name           string
	}{{0, 0, "center"}, {math.NaN(), 0, "center"}, {1, math.NaN(), "offset"}, {1, math.Inf(1), "offset"}} {
		_, err := ReciprocalCenter(c.center, c.offset)
		namedErr(t, err, c.name)
	}
	if _, err := ReciprocalCenter(1.0, 1000.0); !errors.Is(err, ErrOverflow) {
		t.Errorf("overflow %v", err)
	}
}
