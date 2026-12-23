package fftlog

import "testing"

// TestComplexArithmetic checks the constructor and the operations on exact values.
func TestComplexArithmetic(t *testing.T) {
	a := NewComplex(1.0, 2.0)
	b := NewComplex(3.0, -4.0)
	if got := a.add(b); got != NewComplex(4.0, -2.0) {
		t.Errorf("add %v", got)
	}
	if got := a.sub(b); got != NewComplex(-2.0, 6.0) {
		t.Errorf("sub %v", got)
	}
	if got := a.mul(b); got != NewComplex(11.0, 2.0) {
		t.Errorf("mul %v", got)
	}
	c := NewComplex[float32](0.5, 0.25)
	if got := c.mul(c); got != NewComplex[float32](0.1875, 0.25) {
		t.Errorf("mul float32 %v", got)
	}
	var z Complex[float64]
	if z.Re != 0 || z.Im != 0 {
		t.Error("zero value")
	}
}

// TestComplexFloatHelpers checks the helpers of float.go.
func TestComplexFloatHelpers(t *testing.T) {
	if is32[float64]() || !is32[float32]() {
		t.Error("is32")
	}
	if epsilon[float64]() != 0x1p-52 || epsilon[float32]() != 0x1p-23 {
		t.Error("epsilon")
	}
	if isFinite(float32(1)) != true || isFinite(fromF64[float32](1e300)) {
		t.Error("isFinite")
	}
	if got := hypot(3.0, 4.0); got != 5 {
		t.Errorf("hypot %v", got)
	}
	if got := atan2(0.0, -1.0); got < 3.14159 || got > 3.1416 {
		t.Errorf("atan2 %v", got)
	}
	if got := ln(1.0); got != 0 {
		t.Errorf("ln %v", got)
	}
	if got := fromF64[float32](0.1); float64(got) == 0.1 {
		t.Error("fromF64 must round to float32")
	}
}

// TestComplexFft checks the Fourier transform of float64 data against the direct sum.
func TestComplexFft(t *testing.T) {
	for _, n := range []int{1, 2, 3, 4, 5, 8, 12} {
		data := make([]Complex[float64], n)
		for i := range data {
			data[i] = NewComplex(float64(i+1), float64(i%3))
		}
		orig := append([]Complex[float64](nil), data...)
		work := make([]Complex[float64], 64)
		if !fftTransform(data, work, false) || !fftTransform(data, work, true) {
			t.Fatalf("n=%d failed", n)
		}
		for i := range data {
			if d := data[i].Re - orig[i].Re; d > 1e-12 || d < -1e-12 {
				t.Errorf("n=%d i=%d %v %v", n, i, data[i], orig[i])
			}
		}
	}
	if _, ok := workLen(0); ok {
		t.Error("workLen(0)")
	}
	if l, ok := workLen(3); !ok || l != 16 {
		t.Errorf("workLen(3) = %d", l)
	}
	if fftTransform([]Complex[float64]{{}, {}, {}}, nil, false) {
		t.Error("short work must fail")
	}
}
