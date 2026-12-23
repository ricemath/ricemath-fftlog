package fftlog

import (
	"math"
	"strconv"
	"testing"
)

// transformFunc is the type of Fht and Ifht for float64.
type transformFunc func(a []float64, mu, dln, offset, bias float64, out []float64, scratch []Complex[float64]) error

// fhtCall runs Fht on the fields mu;bias;dln;offset;a of a fixture row.
func fhtCall[T Float](args []string) ([]T, error) {
	a := listT[T](args[4])
	out := make([]T, len(a))
	n, ok := FhtScratchLen(len(a))
	if !ok {
		return nil, &OverflowError{Function: "fht"}
	}
	err := Fht(a, argT[T](args[0]), argT[T](args[2]), argT[T](args[3]), argT[T](args[1]), out, make([]Complex[T], n))
	return out, err
}

// gaussianPair replays the gaussian_pair rows: the transform of a Gaussian against the exact one.
func gaussianPair[T Float](t *testing.T) {
	t.Helper()
	rows, err := fixtureRows("gaussian_pair")
	if err != nil || len(rows) != 2 {
		t.Fatalf("rows %v %v", len(rows), err)
	}
	for _, row := range rows {
		mu, dln := argT[T](row.args[0]), argT[T](row.args[1])
		a := listT[T](row.args[2])
		out := make([]T, len(a))
		n, _ := FhtScratchLen(len(a))
		if err := Fht(a, mu, fromF64[T](float64(dln)), 0, 0, out, make([]Complex[T], n)); err != nil {
			t.Fatal(err)
		}
		x := -127.5 * float64(dln)
		var selected []float64
		for _, v := range out {
			k := math.Exp(x)
			x += float64(dln)
			if k > 0.1 && k < 5.0 {
				selected = append(selected, float64(v))
			}
		}
		want, _ := fixtureList(row.value)
		if len(selected) != len(want) {
			t.Fatalf("selected %d, want %d", len(selected), len(want))
		}
		scale, _ := strconv.ParseFloat(row.scale, 64)
		worst := 0.0
		for i := range want {
			worst = math.Max(worst, math.Abs(selected[i]-want[i]))
		}
		t.Logf("Gaussian mu=%v, epsilon=%v, max error=%g", mu, epsilon[T](), worst)
		if !(worst <= (1.6e-6+8.0*float64(epsilon[T]()))*scale) {
			t.Errorf("worst %g", worst)
		}
	}
}

// replayFht replays the fht rows (and the Gaussian pair) in precision T.
func replayFht[T Float](t *testing.T) {
	t.Helper()
	rep := replayVector("fht", 512, fhtCall[T])
	if rep.Rows != 18 {
		t.Errorf("rows %d, want 18", rep.Rows)
	}
	rep.finish(t)
	gaussianPair[T](t)
}

// TestReplayFht is the replay of the fht rows in both precisions.
func TestReplayFht(t *testing.T) {
	replayFht[float64](t)
	replayFht[float32](t)
}

// roundTrips checks that Ifht undoes Fht at sizes that the fixtures do not list.
func roundTrips[T Float](t *testing.T) {
	t.Helper()
	eps := float64(epsilon[T]())
	for _, n := range []int{1, 2, 3, 5, 7, 16, 31, 97, 127, 257} {
		for _, bias := range []float64{-0.25, 0, 0.25} {
			a := make([]T, n)
			phase := 0.0
			for i := range a {
				phase += 0.37
				a[i] = fromF64[T](math.Sin(phase))
			}
			mu, dln, b := fromF64[T](0.5), fromF64[T](0.03125), fromF64[T](bias)
			low, err := LowRingingOffset(mu, b, dln, 0)
			if err != nil {
				t.Fatal(err)
			}
			for _, offset := range []T{0, low} {
				out := make([]T, n+1)
				back := make([]T, n+1)
				out[n], back[n] = 17, 17
				length, _ := FhtScratchLen(n)
				sentinel := NewComplex[T](13, 19)
				scratch := make([]Complex[T], length+1)
				scratch[length] = sentinel
				if err := Fht(a, mu, dln, offset, b, out, scratch); err != nil {
					t.Fatal(err)
				}
				if err := Ifht(out[:n], mu, dln, offset, b, back, scratch); err != nil {
					t.Fatal(err)
				}
				if out[n] != 17 || back[n] != 17 || scratch[length] != sentinel {
					t.Errorf("n=%d wrote past the end", n)
				}
				for i := range a {
					if math.Abs(float64(back[i])-float64(a[i])) > 4096*eps {
						t.Errorf("n=%d i=%d got %v want %v", n, i, back[i], a[i])
					}
				}
			}
		}
	}
}

// TestFhtInverseRecoversInputAtUnlistedSizes runs the round trips in both precisions.
func TestFhtInverseRecoversInputAtUnlistedSizes(t *testing.T) {
	roundTrips[float64](t)
	roundTrips[float32](t)
}

// both gives Fht and Ifht as values, for the loops over the direction.
func both() []transformFunc {
	return []transformFunc{Fht[float64], Ifht[float64]}
}

// TestFhtInvalidArgumentsAndShortBuffersDoNotWrite checks the names of the errors.
func TestFhtInvalidArgumentsAndShortBuffersDoNotWrite(t *testing.T) {
	nan, inf := math.NaN(), math.Inf(1)
	for _, transform := range both() {
		for _, c := range []struct {
			mu, dln, offset, bias float64
			name                  string
		}{
			{nan, 0.25, 0, 0, "mu"},
			{0, 0, 0, 0, "dln"},
			{0, -1, 0, 0, "dln"},
			{0, nan, 0, 0, "dln"},
			{0, 0x1p-1022, 0, 0, "dln"},
			{0, 0.25, inf, 0, "offset"},
			{0, 0.25, 0, nan, "bias"},
			{0, 0.25, 0, 1, "bias"},
		} {
			length, _ := FhtScratchLen(3)
			out := []float64{7, 7, 7}
			namedErr(t, transform([]float64{1, 1, 1}, c.mu, c.dln, c.offset, c.bias, out, make([]Complex[float64], length)), c.name)
			if out[0] != 7 || out[1] != 7 || out[2] != 7 {
				t.Errorf("%s wrote", c.name)
			}
		}
		namedErr(t, transform(nil, 0, 0.25, 0, 0, nil, nil), "a")
		namedErr(t, transform([]float64{nan}, 0, 0.25, 0, 0, []float64{7}, make([]Complex[float64], 2)), "a")
		namedErr(t, transform([]float64{1, 1, 1}, 0, 0.25, 0, 0, []float64{7, 7}, nil), "out")
		namedErr(t, transform([]float64{1, 1, 1}, 0, 0.25, 0, 0, []float64{7, 7, 7}, nil), "scratch")
	}
	if _, ok := FhtScratchLen(0); ok {
		t.Error("FhtScratchLen(0)")
	}
	if _, ok := FhtScratchLen(math.MaxInt); ok {
		t.Error("FhtScratchLen(MaxInt)")
	}
	if l, ok := FhtScratchLen(3); !ok || l != 3+2+16 {
		t.Errorf("FhtScratchLen(3) = %d", l)
	}
}

// extremeTransform runs the extreme inputs in precision T.
func extremeTransform[T Float](t *testing.T, inverse bool) {
	t.Helper()
	for _, n := range []int{1, 2, 3, 8} {
		length, _ := FhtScratchLen(n)
		scratch := make([]Complex[T], length)
		for _, value := range extremeValues() {
			for arg := 0; arg < 5; arg++ {
				p := []T{0, 0.25, 0, 0}
				a := make([]T, n)
				for i := range a {
					a[i] = 1
				}
				if arg == 4 {
					a[0] = fromF64[T](value)
				}
				for i := range p {
					if i == arg {
						p[i] = fromF64[T](value)
					}
				}
				out := make([]T, n)
				for i := range out {
					out[i] = 7
				}
				var err error
				if inverse {
					err = Ifht(a, p[0], p[1], p[2], p[3], out, scratch)
				} else {
					err = Fht(a, p[0], p[1], p[2], p[3], out, scratch)
				}
				for _, v := range out {
					if (err == nil && !isFinite(v)) || (err != nil && v != 7) {
						t.Errorf("n=%d arg=%d value=%g err=%v out=%v", n, arg, value, err, out)
					}
				}
			}
		}
	}
}

// TestFhtExtremeInputsReturnWithoutPanicsInBothPrecisions covers the extreme inputs.
func TestFhtExtremeInputsReturnWithoutPanicsInBothPrecisions(t *testing.T) {
	for _, inverse := range []bool{false, true} {
		extremeTransform[float64](t, inverse)
		extremeTransform[float32](t, inverse)
	}
}

// TestFhtEveryShortBufferIsRejected tries every length below the minimum.
func TestFhtEveryShortBufferIsRejected(t *testing.T) {
	for _, n := range []int{1, 2, 3, 8, 17} {
		for _, transform := range both() {
			a := make([]float64, n)
			for i := range a {
				a[i] = 1
			}
			needed, _ := FhtScratchLen(n)
			scratch := make([]Complex[float64], needed)
			for short := 0; short < n; short++ {
				namedErr(t, transform(a, 0, 0.25, 0, 0, make([]float64, short), scratch), "out")
			}
			out := make([]float64, n)
			for i := range out {
				out[i] = 7
			}
			for short := 0; short < needed; short++ {
				namedErr(t, transform(a, 0, 0.25, 0, 0, out, scratch[:short]), "scratch")
			}
			for _, v := range out {
				if v != 7 {
					t.Error("wrote")
				}
			}
		}
	}
}
