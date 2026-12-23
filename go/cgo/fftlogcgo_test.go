//go:build cgo

package fftlogcgo

import (
	"errors"
	"math"
	"path/filepath"
	"strconv"
	"strings"
	"sync"
	"testing"

	fftlog "github.com/ricemath/ricemath-fftlog/go"
	"github.com/ricemath/ricemath-fftlog/go/internal/fixture"
)

// api holds the functions of one implementation (cgo or pure Go) in one precision.
type api[T fftlog.Float] struct {
	lnGamma   func(fftlog.Complex[T]) (fftlog.Complex[T], error)
	recip     func(center, offset T) (T, error)
	lowRing   func(mu, bias, dln, initial T) (T, error)
	logGrid   func(center, dln T, out []T) error
	coeff     func(mu, bias T, n int, dln, offset T, out []fftlog.Complex[T]) error
	fhtLen    func(n int) (int, bool)
	mellinLen func(n int) (int, bool)
	fhtULen   func(n int) (int, bool)
	fht       func(a []T, mu, dln, offset, bias T, out []T, work []fftlog.Complex[T]) error
	ifht      func(a []T, mu, dln, offset, bias T, out []T, work []fftlog.Complex[T]) error
	sph       func(a []T, l, dln, offset, bias T, out []T, work []fftlog.Complex[T]) error
	isph      func(a []T, l, dln, offset, bias T, out []T, work []fftlog.Complex[T]) error
	fhtU      func(a, sd []T, p [4]T, out, outStd []T, work []fftlog.Complex[T]) error
	ifhtU     func(a, sd []T, p [4]T, out, outStd []T, work []fftlog.Complex[T]) error
	sphU      func(a, sd []T, p [4]T, out, outStd []T, work []fftlog.Complex[T]) error
	isphU     func(a, sd []T, p [4]T, out, outStd []T, work []fftlog.Complex[T]) error
	mellin    func(a []T, dln, c T, out, work []fftlog.Complex[T]) error
	invMellin func(m []fftlog.Complex[T], dln, c T, out []T, work []fftlog.Complex[T]) error
	mellinU   func(a, sd []T, dln, c T, out []fftlog.Complex[T], ov [][3]T, work []fftlog.Complex[T]) error
	ampPhase  func(re, im, vr, vi, cov T) (T, T, error)
}

// pure gives the functions of package fftlog.
func pure[T fftlog.Float]() api[T] {
	return api[T]{
		fftlog.LnGamma[T], fftlog.ReciprocalCenter[T], fftlog.LowRingingOffset[T], fftlog.LogGrid[T],
		fftlog.Coefficients[T], fftlog.FhtScratchLen, fftlog.MellinScratchLen, fftlog.FhtUScratchLen,
		fftlog.Fht[T], fftlog.Ifht[T], fftlog.SphericalBessel[T], fftlog.IsphericalBessel[T],
		fftlog.FhtU[T], fftlog.IfhtU[T], fftlog.SphericalBesselU[T], fftlog.IsphericalBesselU[T],
		fftlog.Mellin[T], fftlog.InverseMellin[T], fftlog.MellinU[T], fftlog.AmplitudePhaseStd[T],
	}
}

var cgo64 = api[float64]{
	LnGamma, ReciprocalCenter, LowRingingOffset, LogGrid, Coefficients, FhtScratchLen, MellinScratchLen,
	FhtUScratchLen, Fht, Ifht, SphericalBessel, IsphericalBessel, FhtU, IfhtU, SphericalBesselU,
	IsphericalBesselU, Mellin, InverseMellin, MellinU, AmplitudePhaseStd,
}

var cgo32 = api[float32]{
	LnGammaF32, ReciprocalCenterF32, LowRingingOffsetF32, LogGridF32, CoefficientsF32, FhtScratchLenF32,
	MellinScratchLenF32, FhtUScratchLenF32, FhtF32, IfhtF32, SphericalBesselF32, IsphericalBesselF32, FhtUF32,
	IfhtUF32, SphericalBesselUF32, IsphericalBesselUF32, MellinF32, InverseMellinF32, MellinUF32,
	AmplitudePhaseStdF32,
}

// row is one row of tests/fixtures/values.tsv.
type row struct {
	args    []string
	errText string
	value   []float64
	scale   float64
}

// rows gives the rows of one function.
func rows(tb testing.TB, function string) []row {
	tb.Helper()
	tab, err := fixture.Read(filepath.Join("..", "..", "tests", "fixtures", "values.tsv"))
	if err != nil {
		tb.Fatal(err)
	}
	var found []row
	for _, c := range tab.Rows {
		if c[0] != function {
			continue
		}
		r := row{args: strings.Split(c[1], ";"), errText: c[2]}
		for _, item := range strings.Split(c[3], ",") {
			if item == "" {
				continue
			}
			v, perr := strconv.ParseFloat(item, 64)
			if perr != nil {
				tb.Fatal(perr)
			}
			r.value = append(r.value, v)
		}
		r.scale, _ = strconv.ParseFloat(c[4], 64)
		found = append(found, r)
	}
	if len(found) == 0 {
		tb.Fatalf("no fixture rows for %s", function)
	}
	return found
}

// goodRow gives the first row of a function that is not an error row.
func goodRow(tb testing.TB, function string) row {
	tb.Helper()
	for _, r := range rows(tb, function) {
		if r.errText == "" {
			return r
		}
	}
	tb.Fatalf("no good row for %s", function)
	return row{}
}

// argT parses one argument of a row and rounds it to T.
func argT[T fftlog.Float](s string) T {
	v, _, err := fixture.Float(s)
	if err != nil {
		panic(err)
	}
	return T(v)
}

// listT parses a list argument (items split at ',') and rounds each to T.
func listT[T fftlog.Float](s string) []T {
	out := make([]T, 0, strings.Count(s, ",")+1)
	for _, item := range strings.Split(s, ",") {
		v, err := strconv.ParseFloat(item, 64)
		if err != nil {
			panic(err)
		}
		out = append(out, T(v))
	}
	return out
}

// epsilon gives the machine epsilon of T.
func epsilon[T fftlog.Float]() float64 {
	if _, is32 := any(T(0)).(float32); is32 {
		return math.Ldexp(1, -23)
	}
	return math.Ldexp(1, -52)
}

// kind gives the error type and the input name of an error, or "" for nil.
func kind(err error) string {
	var ii *fftlog.InvalidInputError
	var le *fftlog.LengthError
	var oe *fftlog.OverflowError
	switch {
	case err == nil:
		return ""
	case errors.As(err, &ii):
		return "invalid_input:" + ii.Name
	case errors.As(err, &le):
		return "length:" + le.Name
	case errors.As(err, &oe):
		return "overflow"
	}
	return "other:" + err.Error()
}

// scenario is one function called on the fields of a row; it gives the flat values.
type scenario[T fftlog.Float] struct {
	function string
	factor   float64
	call     func(a api[T], args []string) ([]T, error)
}

func flatten[T fftlog.Float](z []fftlog.Complex[T]) []T {
	out := make([]T, 0, 2*len(z))
	for _, v := range z {
		out = append(out, v.Re, v.Im)
	}
	return out
}

// fixtureScenarios are the functions that values.tsv has rows for.
func fixtureScenarios[T fftlog.Float]() []scenario[T] {
	return []scenario[T]{
		{"ln_gamma", 64, func(a api[T], g []string) ([]T, error) {
			z, err := a.lnGamma(fftlog.NewComplex(argT[T](g[0]), argT[T](g[1])))
			return []T{z.Re, z.Im}, err
		}},
		{"low_ringing_offset", 128, func(a api[T], g []string) ([]T, error) {
			v, err := a.lowRing(argT[T](g[0]), argT[T](g[1]), argT[T](g[2]), argT[T](g[3]))
			return []T{v}, err
		}},
		{"coefficients", 128, func(a api[T], g []string) ([]T, error) {
			n, err := strconv.Atoi(g[2])
			if err != nil {
				return nil, err
			}
			out := make([]fftlog.Complex[T], n/2+1)
			err = a.coeff(argT[T](g[0]), argT[T](g[1]), n, argT[T](g[3]), argT[T](g[4]), out)
			return flatten(out), err
		}},
		{"fht", 512, func(a api[T], g []string) ([]T, error) {
			in := listT[T](g[4])
			out := make([]T, len(in))
			n, ok := a.fhtLen(len(in))
			if !ok {
				return nil, &fftlog.OverflowError{Function: "fht"}
			}
			err := a.fht(in, argT[T](g[0]), argT[T](g[2]), argT[T](g[3]), argT[T](g[1]), out, make([]fftlog.Complex[T], n))
			return out, err
		}},
	}
}

// agree checks that the cgo and the pure Go function give a value or the same error kind on
// every row, that both pass the row check, and that they differ by at most twice the limit.
func agree[T fftlog.Float](t *testing.T, c, p api[T], s scenario[T]) (total, same int) {
	t.Helper()
	for _, r := range rows(t, s.function) {
		gc, ce := s.call(c, r.args)
		gp, pe := s.call(p, r.args)
		if kind(ce) != kind(pe) {
			t.Errorf("%s %v: cgo error %v, pure Go error %v", s.function, r.args, ce, pe)
			continue
		}
		total++
		if r.errText != "" {
			if ce == nil || !strings.HasPrefix(r.errText, strings.SplitN(kind(ce), ":", 2)[0]) {
				t.Errorf("%s %v: error %v, want %s", s.function, r.args, ce, r.errText)
			}
			same++
			continue
		}
		if ce != nil {
			t.Errorf("%s %v: %v", s.function, r.args, ce)
			continue
		}
		limit := s.factor * epsilon[T]() * r.scale
		equal := len(gc) == len(gp) && len(gc) == len(r.value)
		if !equal {
			t.Errorf("%s %v: %d cgo values, %d pure Go values, %d expected", s.function, r.args, len(gc), len(gp), len(r.value))
			continue
		}
		for i := range gc {
			ok := math.Abs(float64(gc[i])-r.value[i]) <= limit && math.Abs(float64(gp[i])-r.value[i]) <= limit &&
				math.Abs(float64(gc[i])-float64(gp[i])) <= 2*limit
			if !ok {
				t.Errorf("%s %v: cgo %g pure %g want %g limit %g", s.function, r.args, gc[i], gp[i], r.value[i], limit)
			}
			equal = equal && math.Float64bits(float64(gc[i])) == math.Float64bits(float64(gp[i]))
		}
		if equal {
			same++
		}
	}
	return total, same
}

// TestAgreementFixtureRows is the agreement of cgo and pure Go on all rows of values.tsv.
func TestAgreementFixtureRows(t *testing.T) {
	for _, s := range fixtureScenarios[float64]() {
		total, same := agree(t, cgo64, pure[float64](), s)
		t.Logf("float64 %s: %d rows, %d with equal bits", s.function, total, same)
	}
	for _, s := range fixtureScenarios[float32]() {
		total, same := agree(t, cgo32, pure[float32](), s)
		t.Logf("float32 %s: %d rows, %d with equal bits", s.function, total, same)
	}
}

// derived is the input of the functions that values.tsv has no row for: the first good fht row.
type derived[T fftlog.Float] struct {
	a                  []T
	mu, bias, dln, off T
}

func deriveFrom[T fftlog.Float](t *testing.T) derived[T] {
	t.Helper()
	g := goodRow(t, "fht").args
	return derived[T]{listT[T](g[4]), argT[T](g[0]), argT[T](g[1]), argT[T](g[2]), argT[T](g[3])}
}

// derivedCalls are the other functions on the input of the first good fht row.
func derivedCalls[T fftlog.Float](d derived[T]) map[string]func(a api[T]) ([]T, error) {
	n := len(d.a)
	sd := []T{0.01}
	transform := func(f func(a api[T]) func([]T, T, T, T, T, []T, []fftlog.Complex[T]) error) func(a api[T]) ([]T, error) {
		return func(a api[T]) ([]T, error) {
			w, _ := a.fhtLen(n)
			out := make([]T, n)
			err := f(a)(d.a, d.mu, d.dln, d.off, d.bias, out, make([]fftlog.Complex[T], w))
			return out, err
		}
	}
	withStd := func(f func(a api[T]) func([]T, []T, [4]T, []T, []T, []fftlog.Complex[T]) error) func(a api[T]) ([]T, error) {
		return func(a api[T]) ([]T, error) {
			w, _ := a.fhtULen(n)
			out, std := make([]T, n, 2*n), make([]T, n)
			err := f(a)(d.a, sd, [4]T{d.mu, d.dln, d.off, d.bias}, out, std, make([]fftlog.Complex[T], w))
			return append(out, std...), err
		}
	}
	return map[string]func(a api[T]) ([]T, error){
		"ifht":      transform(func(a api[T]) func([]T, T, T, T, T, []T, []fftlog.Complex[T]) error { return a.ifht }),
		"sph":       transform(func(a api[T]) func([]T, T, T, T, T, []T, []fftlog.Complex[T]) error { return a.sph }),
		"isph":      transform(func(a api[T]) func([]T, T, T, T, T, []T, []fftlog.Complex[T]) error { return a.isph }),
		"fht_u":     withStd(func(a api[T]) func([]T, []T, [4]T, []T, []T, []fftlog.Complex[T]) error { return a.fhtU }),
		"ifht_u":    withStd(func(a api[T]) func([]T, []T, [4]T, []T, []T, []fftlog.Complex[T]) error { return a.ifhtU }),
		"sph_u":     withStd(func(a api[T]) func([]T, []T, [4]T, []T, []T, []fftlog.Complex[T]) error { return a.sphU }),
		"isph_u":    withStd(func(a api[T]) func([]T, []T, [4]T, []T, []T, []fftlog.Complex[T]) error { return a.isphU }),
		"log_grid":  func(a api[T]) ([]T, error) { out := make([]T, n); return out, a.logGrid(1, d.dln, out) },
		"recip":     func(a api[T]) ([]T, error) { v, err := a.recip(d.mu+2, d.off); return []T{v}, err },
		"amp_phase": func(a api[T]) ([]T, error) { x, y, err := a.ampPhase(2, 1, 0.01, 0.02, 0.001); return []T{x, y}, err },
		"scratch": func(a api[T]) ([]T, error) {
			x, _ := a.mellinLen(n)
			y, _ := a.fhtULen(n)
			return []T{T(x), T(y)}, nil
		},
		"mellin_chain": func(a api[T]) ([]T, error) {
			w, _ := a.mellinLen(n)
			m := make([]fftlog.Complex[T], n)
			if err := a.mellin(d.a, d.dln, 0.25, m, make([]fftlog.Complex[T], w)); err != nil {
				return nil, err
			}
			back := make([]T, n)
			err := a.invMellin(m, d.dln, 0.25, back, make([]fftlog.Complex[T], w))
			ov := make([][3]T, n)
			m2 := make([]fftlog.Complex[T], n)
			if err == nil {
				err = a.mellinU(d.a, sd, d.dln, 0.25, m2, ov, make([]fftlog.Complex[T], w))
			}
			flat := append(flatten(m), back...)
			for _, v := range ov {
				flat = append(flat, v[:]...)
			}
			return append(flat, flatten(m2)...), err
		},
	}
}

func agreeDerived[T fftlog.Float](t *testing.T, c api[T]) {
	t.Helper()
	d := deriveFrom[T](t)
	for name, f := range derivedCalls(d) {
		gc, ce := f(c)
		gp, pe := f(pure[T]())
		if ce != nil || pe != nil || len(gc) != len(gp) {
			t.Errorf("%s: cgo %v (%d values), pure Go %v (%d values)", name, ce, len(gc), pe, len(gp))
			continue
		}
		big := 1.0
		for i := range gp {
			big = math.Max(big, math.Abs(float64(gp[i])))
		}
		for i := range gc {
			if diff := math.Abs(float64(gc[i]) - float64(gp[i])); diff > 1024*epsilon[T]()*big {
				t.Errorf("%s[%d]: cgo %g pure %g", name, i, gc[i], gp[i])
				break
			}
		}
	}
}

// TestAgreementOtherFunctions is the agreement on the functions that have no row of their own.
func TestAgreementOtherFunctions(t *testing.T) {
	agreeDerived(t, cgo64)
	agreeDerived(t, cgo32)
}

// TestHankelOgataAgrees checks hankel_ogata on f(x) = exp(-x^2/2), where the integral for nu = 0 is exp(-k^2/2).
func TestHankelOgataAgrees(t *testing.T) {
	f := func(x float64) float64 { return math.Exp(-x * x / 2) }
	vc, ec, err := HankelOgata(f, 0, 1.5, 64, 0.05)
	if err != nil {
		t.Fatal(err)
	}
	vp, ep, err := fftlog.HankelOgata(f, 0, 1.5, 64, 0.05)
	if err != nil {
		t.Fatal(err)
	}
	if math.Abs(vc-vp) > 1e-12 || math.Abs(vc-math.Exp(-1.5*1.5/2)) > 2e-3 || math.Abs(ec-ep) > 1e-12 {
		t.Errorf("cgo %g %g pure %g %g", vc, ec, vp, ep)
	}
	for _, bad := range []struct {
		nu int32
		k  float64
		n  int
		h  float64
	}{{-1, 1, 8, 0.1}, {0, 0, 8, 0.1}, {0, 1, 0, 0.1}, {0, 1, 8, 0}} {
		_, _, ce := HankelOgata(f, bad.nu, bad.k, bad.n, bad.h)
		_, _, pe := fftlog.HankelOgata(f, bad.nu, bad.k, bad.n, bad.h)
		if ce == nil || kind(ce) != kind(pe) {
			t.Errorf("%v: cgo %v pure %v", bad, ce, pe)
		}
	}
	_, _, ce := HankelOgata(func(float64) float64 { return math.NaN() }, 0, 1, 8, 0.1)
	if kind(ce) != "invalid_input:f" {
		t.Errorf("f with NaN: %v", ce)
	}
}

// TestInvalidInputSameError checks that an invalid input gives the error type and input name of package fftlog.
func TestInvalidInputSameError(t *testing.T) {
	a := []float64{1, 2, 3, 4, 5, 6, 7, 8}
	w := make([]fftlog.Complex[float64], 64)
	calls := map[string]func(i api[float64]) error{
		"fht dln":     func(i api[float64]) error { return i.fht(a, 0, math.NaN(), 0, 0, make([]float64, 8), w) },
		"fht a":       func(i api[float64]) error { return i.fht(nil, 0, 0.1, 0, 0, nil, w) },
		"fht out":     func(i api[float64]) error { return i.fht(a, 0, 0.1, 0, 0, make([]float64, 3), w) },
		"fht scratch": func(i api[float64]) error { return i.fht(a, 0, 0.1, 0, 0, make([]float64, 8), w[:1]) },
		"fht_u sd": func(i api[float64]) error {
			return i.fhtU(a, []float64{-1}, [4]float64{0, 0.1, 0, 0}, make([]float64, 8), make([]float64, 8), w)
		},
		"fht_u std": func(i api[float64]) error {
			return i.fhtU(a, []float64{1, 2}, [4]float64{0, 0.1, 0, 0}, make([]float64, 8), make([]float64, 8), w)
		},
		"log_grid": func(i api[float64]) error { return i.logGrid(math.Inf(1), 0.1, make([]float64, 4)) },
		"mellin":   func(i api[float64]) error { return i.mellin(a, 0, 0, make([]fftlog.Complex[float64], 8), w) },
		"coeff n":  func(i api[float64]) error { return i.coeff(0, 0, 0, 0.1, 0, make([]fftlog.Complex[float64], 1)) },
		"ln_gamma": func(i api[float64]) error {
			_, err := i.lnGamma(fftlog.NewComplex(-1.0, 0))
			return err
		},
		"amp_phase": func(i api[float64]) error { _, _, err := i.ampPhase(0, 0, 1, 1, 0); return err },
	}
	for name, f := range calls {
		ce, pe := f(cgo64), f(pure[float64]())
		if ce == nil || kind(ce) != kind(pe) {
			t.Errorf("%s: cgo %v (%s), pure Go %v (%s)", name, ce, kind(ce), pe, kind(pe))
		}
	}
	if _, ok := cgo64.fhtLen(0); ok {
		t.Error("fht scratch length of 0 must fail")
	}
}

// TestConcurrentCalls runs 8 goroutines with different valid and invalid inputs; each gets
// the value or error that its own inputs gave in a serial run.
func TestConcurrentCalls(t *testing.T) {
	type result struct {
		v   float64
		err string
	}
	call := func(g, i int) (result, result) {
		mu := float64(g) * 0.25
		v, err := LowRingingOffset(mu, 0, 0.125, 0.1*float64(i%5))
		good := result{v, kind(err)}
		a := make([]float64, 8)
		for j := range a {
			a[j] = float64(j + g + 1)
		}
		bad := result{}
		switch g % 4 {
		case 0:
			bad.err = kind(Fht(a, 0, math.NaN(), 0, 0, make([]float64, 8), make([]fftlog.Complex[float64], 64)))
		case 1:
			bad.err = kind(Fht(a, 0, 0.1, 0, 0, make([]float64, 3), make([]fftlog.Complex[float64], 64)))
		case 2:
			_, err = LnGamma(fftlog.NewComplex(-float64(g), 0))
			bad.err = kind(err)
		default:
			bad.err = kind(LogGrid(math.Inf(1), 0.1, make([]float64, 4)))
		}
		return good, bad
	}
	// The serial results are the reference for the same inputs.
	var wantGood, wantBad [8][5]result
	for g := range 8 {
		for i := range 5 {
			wantGood[g][i], wantBad[g][i] = call(g, i)
			if wantBad[g][i].err == "" || wantGood[g][i].err != "" {
				t.Fatalf("serial %d %d: %v %v", g, i, wantGood[g][i], wantBad[g][i])
			}
		}
	}
	var wg sync.WaitGroup
	for g := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for i := range 200 {
				good, bad := call(g, i)
				if good != wantGood[g][i%5] || bad != wantBad[g][i%5] {
					t.Errorf("goroutine %d call %d: %v %v, want %v %v", g, i, good, bad, wantGood[g][i%5], wantBad[g][i%5])
					return
				}
			}
		}()
	}
	wg.Wait()
}

func BenchmarkMellinScratchLenGo(b *testing.B) {
	n := len(listT[float64](goodRow(b, "fht").args[4]))
	for range b.N {
		_, _ = fftlog.MellinScratchLen(n)
	}
}

func BenchmarkMellinScratchLenCgo(b *testing.B) {
	n := len(listT[float64](goodRow(b, "fht").args[4]))
	for range b.N {
		_, _ = MellinScratchLen(n)
	}
}

func BenchmarkLnGammaGo(b *testing.B) {
	g := goodRow(b, "ln_gamma").args
	z := fftlog.NewComplex(argT[float64](g[0]), argT[float64](g[1]))
	for range b.N {
		_, _ = fftlog.LnGamma(z)
	}
}

func BenchmarkLnGammaCgo(b *testing.B) {
	g := goodRow(b, "ln_gamma").args
	z := fftlog.NewComplex(argT[float64](g[0]), argT[float64](g[1]))
	for range b.N {
		_, _ = LnGamma(z)
	}
}
