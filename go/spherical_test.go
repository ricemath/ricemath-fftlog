package fftlog

import (
	"math"
	"testing"
)

// sphericalGaussianReport gives the largest error of the Gaussian pair for the order l.
func sphericalGaussianReport(t *testing.T, l float64) replayReport {
	t.Helper()
	n, dln, offset := 256, 0.1, 0.0
	a := make([]float64, n)
	for j := range a {
		r := math.Exp(gridPosition(j, n, dln))
		a[j] = math.Pow(r, l+2) * math.Exp(-0.5*r*r)
	}
	out := make([]float64, n)
	scratch := make([]Complex[float64], 2*n)
	if err := SphericalBessel(a, l, dln, offset, 0, out, scratch); err != nil {
		t.Fatal(err)
	}
	rep := analyticReport("spherical_bessel", 0)
	for j, got := range out {
		x := gridPosition(j, n, dln) + offset
		if math.Abs(x) < 2 {
			k := math.Exp(x)
			want := math.Sqrt(math.Pi/2) * math.Pow(k, l+1) * math.Exp(-0.5*k*k)
			rep.Rows++
			rep.check("gaussian", got, want, 1e-5)
		}
	}
	return rep
}

func TestSphericalBesselGaussianPairs(t *testing.T) {
	for _, l := range []float64{0, 1, 2} {
		sphericalGaussianReport(t, l).finish(t)
	}
}

func TestIsphericalBesselRoundTrip(t *testing.T) {
	rep := analyticReport("ispherical_bessel", 0)
	for _, n := range []int{16, 17, 64} {
		a := make([]float64, n)
		for j := range a {
			a[j] = 1 + math.Sin(float64(j)*0.7)
		}
		out := make([]float64, n)
		back := make([]float64, n)
		size, _ := FhtScratchLen(n)
		scratch := make([]Complex[float64], size)
		for _, l := range []float64{0, 1, 3} {
			if err := SphericalBessel(a, l, 0.1, 0.2, 0.1, out, scratch); err != nil {
				t.Fatal(err)
			}
			if err := IsphericalBessel(out, l, 0.1, 0.2, 0.1, back, scratch); err != nil {
				t.Fatal(err)
			}
			for j := range a {
				rep.Rows++
				rep.check("round trip", back[j], a[j], 1e-9)
			}
		}
	}
	rep.finish(t)
}

func TestSphericalBesselInputRules(t *testing.T) {
	out := make([]float64, 4)
	scratch := make([]Complex[float64], 8)
	bad := []float64{1, math.NaN(), 1, 1}
	if got := errName(SphericalBessel(bad, 0, 0.1, 0, 0, out, scratch)); got != "a" {
		t.Errorf("a: %q", got)
	}
	one := []float64{1, 1, 1, 1}
	if got := errName(SphericalBessel(one, 0, 0.1, 0, 0, out, scratch[:2])); got != "scratch" {
		t.Errorf("scratch: %q", got)
	}
	if got := errName(IsphericalBessel(one, 0, 0.1, 0, 0, out[:2], scratch)); got != "out" {
		t.Errorf("out: %q", got)
	}
}
