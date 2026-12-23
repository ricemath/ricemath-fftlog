package fftlog

import (
	"math"
	"testing"
)

// replayLnGamma replays the ln_gamma rows in precision T.
func replayLnGamma[T Float](t *testing.T) {
	t.Helper()
	rep := replayVector("ln_gamma", 64, func(args []string) ([]T, error) {
		y, err := LnGamma(NewComplex(argT[T](args[0]), argT[T](args[1])))
		return []T{y.Re, y.Im}, err
	})
	if rep.Rows != 72 {
		t.Errorf("rows %d, want 72", rep.Rows)
	}
	rep.finish(t)
}

// TestReplayLnGamma is the replay of the 72 ln_gamma rows in both precisions.
func TestReplayLnGamma(t *testing.T) {
	replayLnGamma[float64](t)
	replayLnGamma[float32](t)
}

// TestLnGammaConjugate checks that the conjugate gives the conjugate.
func TestLnGammaConjugate(t *testing.T) {
	a, err1 := LnGamma(NewComplex(1.25, 3.5))
	b, err2 := LnGamma(NewComplex(1.25, -3.5))
	if err1 != nil || err2 != nil || a.Re != b.Re || a.Im != -b.Im {
		t.Errorf("%v %v", a, b)
	}
}

// TestLnGammaInputRules checks the inputs that give an error named z.
func TestLnGammaInputRules(t *testing.T) {
	for _, c := range [][2]float64{{0, 1}, {-1, 0}, {math.NaN(), 0}, {1, math.NaN()}, {2e6, 0}} {
		_, err := LnGamma(NewComplex(c[0], c[1]))
		namedErr(t, err, "z")
	}
	y, err := LnGamma(NewComplex(5.0, 0.0))
	if err != nil || math.Abs(y.Re-math.Log(24)) > 1e-14 || y.Im != 0 {
		t.Errorf("gamma(5): %v %v", y, err)
	}
}
