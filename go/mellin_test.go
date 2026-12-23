package fftlog

import (
	"errors"
	"math"
	"testing"
)

// errName gives the input or buffer name of an InvalidInputError or a LengthError, else "none".
func errName(err error) string {
	var ii *InvalidInputError
	var le *LengthError
	switch {
	case errors.As(err, &ii):
		return ii.Name
	case errors.As(err, &le):
		return le.Name
	}
	return "none"
}

// analyticReport starts a report for a function that the Rust tests check with formulas
// (no row of values.tsv names it), so the report has no error rows.
func analyticReport(function string, rows int) replayReport {
	return replayReport{Function: function, Rows: rows}
}

// check records a failed row and the worst error.
func (r *replayReport) check(label string, got, want, limit float64) {
	d := math.Abs(got - want)
	r.Worst = math.Max(r.Worst, d)
	if !(d <= limit) {
		r.Failed = append(r.Failed, label)
	}
}

// gridPosition gives the grid position of sample j.
func gridPosition(j, n int, dln float64) float64 {
	return (float64(j) - (float64(n)-1)/2) * dln
}

// mellinExact gives the exact Mellin transform of 1/(1+x^2): pi / (2 sin(pi s / 2)).
func mellinExact(c, t float64) (re, im float64) {
	a, b := math.Pi*c/2, math.Pi*t/2
	re, im = math.Sin(a)*math.Cosh(b), math.Cos(a)*math.Sinh(b)
	d := re*re + im*im
	return math.Pi / 2 * re / d, -math.Pi / 2 * im / d
}

func TestMellinScratchLen(t *testing.T) {
	if l, ok := MellinScratchLen(8); !ok || l != 8 {
		t.Errorf("8: %d %v", l, ok)
	}
	if l, ok := MellinScratchLen(5); !ok || l != 5+32 {
		t.Errorf("5: %d %v", l, ok)
	}
	if _, ok := MellinScratchLen(0); ok {
		t.Error("0 must fail")
	}
	if _, ok := MellinScratchLen(math.MaxInt); ok {
		t.Error("overflow must fail")
	}
}

func TestMellinExactPair(t *testing.T) {
	n, dln, c := 512, 0.1, 1.0
	a := make([]float64, n)
	for j := range a {
		a[j] = 1 / (1 + math.Exp(2*gridPosition(j, n, dln)))
	}
	out := make([]Complex[float64], n)
	scratch := make([]Complex[float64], 2*n)
	if err := Mellin(a, dln, c, out, scratch); err != nil {
		t.Fatal(err)
	}
	rep := analyticReport("mellin", n/4)
	for m := 0; m < n/4; m++ {
		tm := 2 * math.Pi * float64(m) / (float64(n) * dln)
		re, im := mellinExact(c, tm)
		rep.check("re", out[m].Re, re, 1e-9)
		rep.check("im", out[m].Im, im, 1e-9)
		if m > 0 {
			rep.check("mirror re", out[n-m].Re, re, 1e-9)
			rep.check("mirror im", out[n-m].Im, -im, 1e-9)
		}
	}
	rep.finish(t)
}

func TestInverseMellinRoundTrip(t *testing.T) {
	rep := analyticReport("inverse_mellin", 3)
	for _, n := range []int{16, 15, 128} {
		a := make([]float64, n)
		for j := range a {
			a[j] = 2 + math.Cos(float64(j))
		}
		m := make([]Complex[float64], n)
		back := make([]float64, n)
		scratch := make([]Complex[float64], 2*n+64)
		if err := Mellin(a, 0.2, 0.3, m, scratch); err != nil {
			t.Fatal(err)
		}
		if err := InverseMellin(m, 0.2, 0.3, back, scratch); err != nil {
			t.Fatal(err)
		}
		for j := range a {
			rep.check("round trip", back[j], a[j], 1e-10)
		}
	}
	rep.finish(t)
}

func TestMellinInputRules(t *testing.T) {
	out := make([]Complex[float64], 4)
	scratch := make([]Complex[float64], 4)
	a := []float64{1, 1, 1, 1}
	nan := math.NaN()
	cases := []struct {
		name string
		err  error
	}{
		{"a", Mellin([]float64{}, 0.1, 0, out, scratch)},
		{"a", Mellin([]float64{1, nan, 1, 1}, 0.1, 0, out, scratch)},
		{"dln", Mellin(a, 0, 0, out, scratch)},
		{"c", Mellin(a, 0.1, nan, out, scratch)},
		{"out", Mellin(a, 0.1, 0, out[:2], scratch)},
		{"scratch", Mellin(a, 0.1, 0, out, scratch[:1])},
	}
	for i, c := range cases {
		var ii *InvalidInputError
		var le *LengthError
		if !errors.As(c.err, &ii) && !errors.As(c.err, &le) {
			t.Errorf("case %d: error %v is no input or length error", i, c.err)
		}
		if got := errName(c.err); got != c.name {
			t.Errorf("case %d: name %q, want %q", i, got, c.name)
		}
	}
	if !errors.Is(Mellin(a, 0.1, 0, out[:2], scratch), ErrLength) {
		t.Error("ErrLength expected")
	}
}

func TestInverseMellinInputRules(t *testing.T) {
	out := make([]float64, 4)
	scratch := make([]Complex[float64], 4)
	m := make([]Complex[float64], 4)
	if got := errName(InverseMellin([]Complex[float64]{}, 0.1, 0, out, scratch)); got != "m" {
		t.Errorf("empty: %q", got)
	}
	m[2].Im = math.Inf(1)
	if got := errName(InverseMellin(m, 0.1, 0, out, scratch)); got != "m" {
		t.Errorf("infinite: %q", got)
	}
	m[2].Im = 0
	if got := errName(InverseMellin(m, 0.1, 0, out[:1], scratch)); got != "out" {
		t.Errorf("short out: %q", got)
	}
	if got := errName(InverseMellin(m, -1, 0, out, scratch)); got != "dln" {
		t.Errorf("dln: %q", got)
	}
}
