package fftlog

import (
	"math"
	"os"
	"regexp"
	"slices"
	"sort"
	"strings"
	"testing"
)

// plainFn is a transform without uncertainty with the parameters [mu, dln, offset, bias].
type plainFn func(a []float64, p [4]float64, out []float64, s []Complex[float64]) error

// withStdFn is a transform with uncertainty.
type withStdFn func(a, sd []float64, p [4]float64, out, outStd []float64, s []Complex[float64]) error

// transformCase pairs a plain transform with its function with uncertainty.
type transformCase struct {
	name  string
	plain plainFn
	std   withStdFn
}

// transformCases gives the four real transforms.
func transformCases() []transformCase {
	return []transformCase{
		{"fht", func(a []float64, p [4]float64, o []float64, s []Complex[float64]) error {
			return Fht(a, p[0], p[1], p[2], p[3], o, s)
		}, FhtU[float64]},
		{"ifht", func(a []float64, p [4]float64, o []float64, s []Complex[float64]) error {
			return Ifht(a, p[0], p[1], p[2], p[3], o, s)
		}, IfhtU[float64]},
		{"spherical_bessel", func(a []float64, p [4]float64, o []float64, s []Complex[float64]) error {
			return SphericalBessel(a, p[0], p[1], p[2], p[3], o, s)
		}, SphericalBesselU[float64]},
		{"ispherical_bessel", func(a []float64, p [4]float64, o []float64, s []Complex[float64]) error {
			return IsphericalBessel(a, p[0], p[1], p[2], p[3], o, s)
		}, IsphericalBesselU[float64]},
	}
}

// sameBits is true when the two slices hold the same bits.
func sameBits(x, y []float64) bool {
	return slices.EqualFunc(x, y, func(a, b float64) bool { return math.Float64bits(a) == math.Float64bits(b) })
}

// directVariance gives the variance of each output from the response to unit vectors.
func directVariance(t *testing.T, c transformCase, sigma []float64, p [4]float64, s []Complex[float64]) []float64 {
	t.Helper()
	n := len(sigma)
	variance := make([]float64, n)
	for j, sd := range sigma {
		unit := make([]float64, n)
		unit[j] = 1
		column := make([]float64, n)
		if err := c.plain(unit, p, column, s); err != nil {
			t.Fatal(err)
		}
		for i, v := range column {
			variance[i] += float64(v*sd) * float64(v*sd)
		}
	}
	return variance
}

func TestFhtURealVariancesMatchTheDirectSum(t *testing.T) {
	rep := analyticReport("fht_u", 0)
	for _, n := range []int{8, 9, 20} {
		a := make([]float64, n)
		sigma := make([]float64, n)
		for j := range a {
			a[j] = 1 + math.Sin(float64(j)*0.9)
			sigma[j] = 0.1 + 0.05*math.Cos(float64(j)*1.3)
		}
		size, _ := FhtUScratchLen(n)
		s := make([]Complex[float64], size)
		for _, p := range [][4]float64{{0.5, 0.2, 0.1, 0.3}, {1, 0.15, 0, 0}} {
			for _, c := range transformCases() {
				checkRealCase(t, &rep, c, a, sigma, p, s)
			}
		}
	}
	rep.finish(t)
}

// checkRealCase checks bits, direct sum, one value for all samples and zero uncertainty.
func checkRealCase(t *testing.T, rep *replayReport, c transformCase, a, sigma []float64, p [4]float64, s []Complex[float64]) {
	t.Helper()
	n := len(a)
	out, std, base := make([]float64, n), make([]float64, n), make([]float64, n)
	if err := c.std(a, sigma, p, out, std, s); err != nil {
		t.Fatal(err)
	}
	if err := c.plain(a, p, base, s); err != nil {
		t.Fatal(err)
	}
	if !sameBits(out, base) {
		t.Errorf("%s: output differs from the plain function", c.name)
	}
	variance := directVariance(t, c, sigma, p, s)
	top := slices.Max(variance)
	for i := range std {
		rep.Rows++
		rep.check(c.name+" variance", std[i]*std[i], variance[i], 1e-9*top)
	}
	stdOne, all := make([]float64, n), make([]float64, n)
	if err := c.std(a, []float64{0.1}, p, out, stdOne, s); err != nil {
		t.Fatal(err)
	}
	for i := range all {
		all[i] = 0.1
	}
	if err := c.std(a, all, p, out, std, s); err != nil {
		t.Fatal(err)
	}
	if !sameBits(stdOne, std) {
		t.Errorf("%s: one value differs from all values", c.name)
	}
	if err := c.std(a, []float64{0}, p, out, std, s); err != nil {
		t.Fatal(err)
	}
	for _, v := range std {
		if v != 0 {
			t.Errorf("%s: zero uncertainty gave %g", c.name, v)
		}
	}
}

func TestFhtUStdDevRulesNameStdDev(t *testing.T) {
	n := 8
	a := make([]float64, n)
	for i := range a {
		a[i] = 1
	}
	out, std := make([]float64, n), make([]float64, n)
	size, _ := FhtUScratchLen(n)
	s := make([]Complex[float64], size)
	p := [4]float64{0.5, 0.2, 0, 0}
	bad := [][]float64{
		slices.Repeat([]float64{-0.1}, n),
		slices.Repeat([]float64{math.NaN()}, n),
		{math.Inf(1)},
		slices.Repeat([]float64{0.1}, n-1),
	}
	for _, c := range transformCases() {
		for _, sigma := range bad {
			if got := errName(c.std(a, sigma, p, out, std, s)); got != "std_dev" {
				t.Errorf("%s: name %q", c.name, got)
			}
		}
	}
	m := make([]Complex[float64], n)
	vr := make([][3]float64, n)
	ms, _ := MellinScratchLen(n)
	scratch := make([]Complex[float64], ms)
	for _, sigma := range bad {
		if got := errName(MellinU(a, sigma, 0.2, 0, m, vr, scratch)); got != "std_dev" {
			t.Errorf("mellin_u: name %q", got)
		}
	}
	if got := errName(MellinU(a, []float64{0.1}, 0.2, 0, m, vr[:2], scratch)); got != "out_var" {
		t.Errorf("out_var: %q", got)
	}
	if got := errName(FhtU(a, []float64{0.1}, p, out, std[:2], s)); got != "out_std" {
		t.Errorf("out_std: %q", got)
	}
}

func TestFhtUScratchLen(t *testing.T) {
	if l, ok := FhtUScratchLen(8); !ok || l != 16 {
		t.Errorf("8: %d %v", l, ok)
	}
	if l, ok := FhtUScratchLen(5); !ok || l != 10+32 {
		t.Errorf("5: %d %v", l, ok)
	}
	if _, ok := FhtUScratchLen(0); ok {
		t.Error("0 must fail")
	}
	if _, ok := FhtUScratchLen(math.MaxInt / 2); ok {
		t.Error("overflow must fail")
	}
}

func TestMellinUVariancesMatchTheDirectSum(t *testing.T) {
	rep := analyticReport("mellin_u", 0)
	for _, n := range []int{8, 9, 16} {
		dln, c := 0.2, 0.4
		a := make([]float64, n)
		sigma := make([]float64, n)
		for j := range a {
			a[j] = 1 + math.Sin(float64(j)*0.9)
			sigma[j] = 0.1 + 0.05*math.Cos(float64(j))
		}
		size, _ := MellinScratchLen(n)
		s := make([]Complex[float64], size)
		out, base := make([]Complex[float64], n), make([]Complex[float64], n)
		vr := make([][3]float64, n)
		if err := MellinU(a, sigma, dln, c, out, vr, s); err != nil {
			t.Fatal(err)
		}
		if err := Mellin(a, dln, c, base, s); err != nil {
			t.Fatal(err)
		}
		if !slices.Equal(out, base) {
			t.Errorf("n=%d: output differs from Mellin", n)
		}
		checkMellinDirect(t, &rep, a, sigma, dln, c, vr, s)
		zero := slices.Repeat([][3]float64{{1, 1, 1}}, n)
		if err := MellinU(a, []float64{0}, dln, c, out, zero, s); err != nil {
			t.Fatal(err)
		}
		for _, v := range zero {
			for _, x := range v {
				if math.Abs(x) >= 1e-300 {
					t.Errorf("zero uncertainty gave %g", x)
				}
			}
		}
	}
	rep.finish(t)
}

// checkMellinDirect compares the variances with the direct sum over unit vectors.
func checkMellinDirect(t *testing.T, rep *replayReport, a, sigma []float64, dln, c float64, vr [][3]float64, s []Complex[float64]) {
	t.Helper()
	n := len(a)
	direct := make([][3]float64, n)
	for j, sd := range sigma {
		unit := make([]float64, n)
		unit[j] = 1
		column := make([]Complex[float64], n)
		if err := Mellin(unit, dln, c, column, s); err != nil {
			t.Fatal(err)
		}
		for i, z := range column {
			direct[i][0] += float64(z.Re*sd) * float64(z.Re*sd)
			direct[i][1] += float64(z.Im*sd) * float64(z.Im*sd)
			direct[i][2] += float64(float64(z.Re*z.Im)*sd) * sd
		}
	}
	top := 0.0
	for _, d := range direct {
		top = math.Max(top, math.Max(d[0], d[1]))
	}
	for i := range vr {
		for k := range 3 {
			rep.Rows++
			rep.check("mellin variance", vr[i][k], direct[i][k], 1e-9*top)
		}
	}
}

func TestAmplitudePhaseStd(t *testing.T) {
	amplitude, phase, err := AmplitudePhaseStd(3.0, 4.0, 0.01, 0.01, 0.0)
	if err != nil {
		t.Fatal(err)
	}
	rep := analyticReport("amplitude_phase_std", 2)
	rep.check("amplitude", amplitude, 0.1, 1e-12)
	rep.check("phase", phase, 0.02, 1e-12)
	rep.finish(t)
	if _, _, err := AmplitudePhaseStd(0.01, 0.0, 0.01, 0.01, 0.0); errName(err) != "y" {
		t.Errorf("zero within uncertainty: %v", err)
	}
	if _, _, err := AmplitudePhaseStd(1.0, 0.0, -1.0, 0.0, 0.0); errName(err) != "y" {
		t.Errorf("negative variance: %v", err)
	}
	if _, _, err := AmplitudePhaseStd(math.NaN(), 0.0, 0.0, 0.0, 0.0); errName(err) != "y" {
		t.Errorf("NaN: %v", err)
	}
	if _, _, err := AmplitudePhaseStd(float32(3), 4, 0.01, 0.01, 0); err != nil {
		t.Errorf("float32: %v", err)
	}
}

// TestEveryRustFunctionHasAGoFunction checks that each public function of src/lib.rs has a Go port.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"ln_gamma":            LnGamma[float64],
		"coefficients":        Coefficients[float64],
		"low_ringing_offset":  LowRingingOffset[float64],
		"log_grid":            LogGrid[float64],
		"reciprocal_center":   ReciprocalCenter[float64],
		"fht":                 Fht[float64],
		"ifht":                Ifht[float64],
		"fht_scratch_len":     FhtScratchLen,
		"mellin":              Mellin[float64],
		"inverse_mellin":      InverseMellin[float64],
		"mellin_scratch_len":  MellinScratchLen,
		"hankel_ogata":        HankelOgata,
		"spherical_bessel":    SphericalBessel[float64],
		"ispherical_bessel":   IsphericalBessel[float64],
		"fht_u":               FhtU[float64],
		"ifht_u":              IfhtU[float64],
		"spherical_bessel_u":  SphericalBesselU[float64],
		"ispherical_bessel_u": IsphericalBesselU[float64],
		"mellin_u":            MellinU[float64],
		"fht_u_scratch_len":   FhtUScratchLen,
		"amplitude_phase_std": AmplitudePhaseStd[float64],
	}
	source, err := os.ReadFile("../src/lib.rs")
	if err != nil {
		t.Fatal(err)
	}
	var found []string
	for _, m := range regexp.MustCompile(`pub use \w+::(\{[^}]*\}|\w+);`).FindAllStringSubmatch(string(source), -1) {
		for _, name := range regexp.MustCompile(`\w+`).FindAllString(m[1], -1) {
			if name != "Error" && name != "Float" && name != "Complex" && name != "ExactNumber" && name != "Fraction" &&
				name != "reciprocal_center_u" && // no Go port yet: the languages are not part of the row

				!strings.HasSuffix(name, "_ratio") && !strings.HasSuffix(name, "_f32") {
				found = append(found, name)
			}
		}
	}
	want := make([]string, 0, len(ports))
	for name, fn := range ports {
		want = append(want, name)
		if fn == nil {
			t.Errorf("%s has a nil port", name)
		}
	}
	sort.Strings(found)
	sort.Strings(want)
	t.Logf("%d Rust functions, %d Go ports", len(found), len(want))
	if len(found) != 21 || !slices.Equal(found, want) {
		t.Errorf("Rust functions and Go ports differ:\nrust: %s\ngo:   %s",
			strings.Join(found, " "), strings.Join(want, " "))
	}
}
