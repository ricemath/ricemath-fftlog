package fftlog

import (
	"errors"
	"math"
	"testing"
)

func TestHankelOgataExactPairs(t *testing.T) {
	gauss := func(x float64) float64 { return math.Exp(-0.5 * x * x) }
	rep := analyticReport("hankel_ogata", 9)
	for _, k := range []float64{0.3, 1.0, 2.5} {
		v0, e0, err := HankelOgata(gauss, 0, k, 2000, 0.005)
		if err != nil {
			t.Fatal(err)
		}
		rep.check("nu=0", v0, math.Exp(-0.5*k*k), 1e-6)
		rep.check("error estimate", e0, 0, 1e-5)
		v1, _, err := HankelOgata(func(x float64) float64 { return x * gauss(x) }, 1, k, 2000, 0.005)
		if err != nil {
			t.Fatal(err)
		}
		rep.check("nu=1", v1, k*math.Exp(-0.5*k*k), 1e-6)
		slow := func(x float64) float64 { return math.Pow(1+x*x, -1.5) }
		v2, _, err := HankelOgata(slow, 0, k, 2000, 0.005)
		if err != nil {
			t.Fatal(err)
		}
		rep.check("slow", v2, math.Exp(-k), 1e-5)
	}
	rep.finish(t)
}

func TestHankelOgataInputRules(t *testing.T) {
	f := func(x float64) float64 { return x }
	nan := func(float64) float64 { return math.NaN() }
	cases := []struct {
		name string
		err  error
	}{
		{"nu", second(HankelOgata(f, -1, 1, 10, 0.1))},
		{"k", second(HankelOgata(f, 0, 0, 10, 0.1))},
		{"n", second(HankelOgata(f, 0, 1, 0, 0.1))},
		{"h", second(HankelOgata(f, 0, 1, 10, math.NaN()))},
		{"f", second(HankelOgata(nan, 0, 1, 10, 0.1))},
	}
	for _, c := range cases {
		var ii *InvalidInputError
		if !errors.As(c.err, &ii) || ii.Name != c.name {
			t.Errorf("want input error %q, got %v", c.name, c.err)
		}
	}
}

// second gives the error of a result of HankelOgata.
func second(_, _ float64, err error) error { return err }
