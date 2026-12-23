package fftlog

import (
	"errors"
	"fmt"
	"math"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fftlog/go/internal/fixture"
)

// fixtureRow is one row of tests/fixtures/values.tsv, as the Row of tests/common/mod.rs.
type fixtureRow struct {
	// args are the arguments, split at ';'.
	args []string
	// errText is empty, or the kind of the error ("kind" or "kind:name").
	errText string
	// value is the expected value, or empty for an error row.
	value string
	// scale is the size for an error limit, or empty.
	scale string
}

// fixtureRows gives the rows of one function. As rows of tests/common/mod.rs it fails when
// the function has no row, when a row has no arguments, when a row has both an error and a
// value (or neither), and when a scale holds a ';'.
func fixtureRows(function string) ([]fixtureRow, error) {
	tab, err := fixture.Read(filepath.Join("..", "tests", "fixtures", "values.tsv"))
	if err != nil {
		return nil, err
	}
	var found []fixtureRow
	for _, c := range tab.Rows {
		if c[0] == function {
			found = append(found, fixtureRow{strings.Split(c[1], ";"), c[2], c[3], c[4]})
		}
	}
	if len(found) == 0 {
		return nil, fmt.Errorf("no fixture rows for %s", function)
	}
	for _, r := range found {
		whole := len(r.args) > 0 && r.args[0] != "" && (r.errText == "" || r.value == "")
		if !whole || strings.Contains(r.scale, ";") {
			return nil, fmt.Errorf("%s: row %v is not whole", function, r.args)
		}
	}
	return found, nil
}

// fixtureList gives the items of a list with commas; empty items are dropped.
func fixtureList(text string) ([]float64, error) {
	var out []float64
	for _, item := range strings.Split(text, ",") {
		if item == "" {
			continue
		}
		v, err := strconv.ParseFloat(item, 64)
		if err != nil {
			return nil, err
		}
		out = append(out, v)
	}
	return out, nil
}

// argT parses one argument of a row and rounds it to T.
func argT[T Float](s string) T {
	v, _, err := fixture.Float(s)
	if err != nil {
		panic(err)
	}
	return fromF64[T](v)
}

// listT parses a list argument (items split at ',') and rounds each to T.
func listT[T Float](s string) []T {
	vs, err := fixtureList(s)
	if err != nil {
		panic(err)
	}
	out := make([]T, len(vs))
	for i, v := range vs {
		out[i] = fromF64[T](v)
	}
	return out
}

// replayReport is the result of one replay: the row count, the error rows, the worst error.
type replayReport struct {
	Function  string
	Rows      int
	ErrorRows int
	Worst     float64
	Failed    []string
}

// Message is empty when all rows passed, else it starts with "failed rows".
func (r replayReport) Message() string {
	if len(r.Failed) == 0 {
		return ""
	}
	return fmt.Sprintf("failed rows (%d of %d) of %s:\n%s", len(r.Failed), r.Rows, r.Function,
		strings.Join(r.Failed, "\n"))
}

// finish logs the report and reports all failures in one t.Errorf.
func (r replayReport) finish(t *testing.T) {
	t.Helper()
	t.Logf("%s: rows %d, error rows %d, worst error %g", r.Function, r.Rows, r.ErrorRows, r.Worst)
	if m := r.Message(); m != "" {
		t.Errorf("%s", m)
	}
}

// errorMatches checks an error row: the kind, and the input name when the row gives one.
func errorMatches(err error, spec string) bool {
	kind, name, _ := strings.Cut(spec, ":")
	var ii *InvalidInputError
	var le *LengthError
	switch {
	case err == nil:
		return false
	case kind == "invalid_input" && errors.As(err, &ii):
		return name == "" || ii.Name == name
	case kind == "length" && errors.As(err, &le):
		return name == "" || le.Name == name
	case kind == "overflow":
		return errors.Is(err, ErrOverflow)
	case kind == "write":
		return errors.Is(err, ErrWrite)
	}
	return false
}

// replayVector replays all rows of function. f gets the argument fields of a row and gives
// the values; they must be within factor * epsilon * scale of the expected list (the limit
// of the Rust replay of the function). A row that is an error row must give that error.
func replayVector[T Float](function string, factor float64, f func(args []string) ([]T, error)) replayReport {
	rep := replayReport{Function: function}
	rows, err := fixtureRows(function)
	if err != nil {
		rep.Failed = append(rep.Failed, err.Error())
		return rep
	}
	rep.Rows = len(rows)
	for _, r := range rows {
		got, err := f(r.args)
		if r.errText != "" {
			rep.ErrorRows++
			if !errorMatches(err, r.errText) {
				rep.Failed = append(rep.Failed, fmt.Sprintf("%v: error %v, want %s", r.args, err, r.errText))
			}
			continue
		}
		if err != nil {
			rep.Failed = append(rep.Failed, fmt.Sprintf("%v: %v", r.args, err))
			continue
		}
		rep.compare(r, got, factor)
	}
	return rep
}

// compare checks the values of one row against the limit and records the worst error.
func (r *replayReport) compare(row fixtureRow, got any, factor float64) {
	want, werr := fixtureList(row.value)
	scale, serr := strconv.ParseFloat(row.scale, 64)
	if werr != nil || serr != nil {
		r.Failed = append(r.Failed, fmt.Sprintf("%v: bad value or scale", row.args))
		return
	}
	var vals []float64
	var eps float64
	switch g := got.(type) {
	case []float64:
		vals, eps = g, epsilon[float64]()
	case []float32:
		eps = float64(epsilon[float32]())
		for _, v := range g {
			vals = append(vals, float64(v))
		}
	}
	limit := factor * eps * scale
	if len(vals) != len(want) {
		r.Failed = append(r.Failed, fmt.Sprintf("%v: %d values, want %d", row.args, len(vals), len(want)))
		return
	}
	for i := range vals {
		d := math.Abs(vals[i] - want[i])
		r.Worst = math.Max(r.Worst, d)
		if !(d <= limit) {
			r.Failed = append(r.Failed, fmt.Sprintf("%v: got %g want %g (limit %g)", row.args, vals[i], want[i], limit))
			return
		}
	}
}

// replayScalar is replayVector for a function that gives one value.
func replayScalar[T Float](function string, factor float64, f func(args []string) (T, error)) replayReport {
	return replayVector(function, factor, func(args []string) ([]T, error) {
		v, err := f(args)
		return []T{v}, err
	})
}

// TestReplayFixtureRows checks the row rules of the helper.
func TestReplayFixtureRows(t *testing.T) {
	if _, err := fixtureRows("no_such_function"); err == nil {
		t.Error("a function with no row must fail")
	}
	rep := replayScalar("no_such_function", 1, func([]string) (float64, error) { return 0, nil })
	if m := rep.Message(); !strings.HasPrefix(m, "failed rows") {
		t.Errorf("message %q", m)
	}
	l, err := fixtureList("1,,2.5,")
	if err != nil || len(l) != 2 || l[1] != 2.5 {
		t.Errorf("list %v %v", l, err)
	}
	if _, err := fixtureList("1,x"); err == nil {
		t.Error("bad item")
	}
}

// TestReplayRejectsWrongValue checks that a function that gives o*(1+1e-6) fails, and that a
// function that gives the right value passes.
func TestReplayRejectsWrongValue(t *testing.T) {
	right := func(args []string) (float64, error) {
		return LowRingingOffset(argT[float64](args[0]), argT[float64](args[1]), argT[float64](args[2]), argT[float64](args[3]))
	}
	good := replayScalar("low_ringing_offset", 128, right)
	if good.Message() != "" || good.Rows != 18 {
		t.Fatalf("right function: %q rows %d", good.Message(), good.Rows)
	}
	bad := replayScalar("low_ringing_offset", 128, func(args []string) (float64, error) {
		o, err := right(args)
		return o * (1 + 1e-6), err
	})
	if !strings.HasPrefix(bad.Message(), "failed rows") {
		t.Errorf("message %q", bad.Message())
	}
}

// TestReplayCatchesLnGammaScaledBy2ToMinus40 is the mutation check: LnGamma times 1+2^-40
// must fail the float64 replay.
func TestReplayCatchesLnGammaScaledBy2ToMinus40(t *testing.T) {
	scale := 1 + math.Ldexp(1, -40)
	rep := replayVector("ln_gamma", 64, func(args []string) ([]float64, error) {
		y, err := LnGamma(NewComplex(argT[float64](args[0]), argT[float64](args[1])))
		return []float64{y.Re * scale, y.Im * scale}, err
	})
	if !strings.HasPrefix(rep.Message(), "failed rows") {
		t.Errorf("the mutation was not found: %q", rep.Message())
	}
}
