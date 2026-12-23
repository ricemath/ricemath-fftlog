package fftlog

import (
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"testing"

	"github.com/ricemath/ricemath-fftlog/go/internal/fixture"
)

func TestVersionMatchesCargo(t *testing.T) {
	b, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	m := regexp.MustCompile(`(?m)^version\s*=\s*"([^"]+)"`).FindSubmatch(b)
	if m == nil || string(m[1]) != Version {
		t.Fatalf("Version %q does not match Cargo.toml", Version)
	}
}

func TestErrors(t *testing.T) {
	sentinels := []error{ErrInvalidInput, ErrLength, ErrOverflow, ErrWrite}
	cases := []struct {
		err  error
		own  error
		text string
	}{
		{&InvalidInputError{Name: "n", Reason: "must be positive"}, ErrInvalidInput, "n: must be positive"},
		{&LengthError{Name: "x", Expected: 4, Found: 3}, ErrLength, "x: length 3, expected 4"},
		{&OverflowError{Function: "f"}, ErrOverflow, "f: the value does not fit"},
		{&WriteError{}, ErrWrite, "the writer reported an error"},
	}
	for _, c := range cases {
		wrapped := fmt.Errorf("ctx: %w", c.err)
		for _, s := range sentinels {
			if got, want := errors.Is(wrapped, s), errors.Is(c.own, s); got != want {
				t.Errorf("%v: Is(%v) = %v", c.err, s, got)
			}
		}
		if c.err.Error() != c.text {
			t.Errorf("text %q, want %q", c.err.Error(), c.text)
		}
	}
	var ii *InvalidInputError
	if !errors.As(fmt.Errorf("w: %w", cases[0].err), &ii) || ii.Name != "n" || ii.Reason != "must be positive" {
		t.Error("As InvalidInputError")
	}
	var le *LengthError
	if !errors.As(fmt.Errorf("w: %w", cases[1].err), &le) || le.Expected != 4 || le.Found != 3 {
		t.Error("As LengthError")
	}
	var oe *OverflowError
	if !errors.As(fmt.Errorf("w: %w", cases[2].err), &oe) || oe.Function != "f" {
		t.Error("As OverflowError")
	}
	var we *WriteError
	if !errors.As(fmt.Errorf("w: %w", cases[3].err), &we) {
		t.Error("As WriteError")
	}
}

func TestFixtureReader(t *testing.T) {
	tab, err := fixture.Read(filepath.Join("..", "tests", "fixtures", "values.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	if len(tab.Rows) != 146 {
		t.Errorf("rows %d, want 146", len(tab.Rows))
	}
	want := []string{"function", "args", "error", "value", "scale"}
	if fmt.Sprint(tab.Columns) != fmt.Sprint(want) {
		t.Errorf("columns %v", tab.Columns)
	}
	if tab.Col("value") != 3 || tab.Col("nope") != -1 {
		t.Error("Col")
	}

	dir := t.TempDir()
	good := filepath.Join(dir, "a.tsv")
	if err := os.WriteFile(good, []byte("# c\na\tb\n1\t2\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	tb, err := fixture.Read(good)
	if err != nil || fmt.Sprint(tb.Columns) != "[a b]" || len(tb.Rows) != 1 {
		t.Fatalf("small table: %v %v", tb, err)
	}
	bad := filepath.Join(dir, "b.tsv")
	if err := os.WriteFile(bad, []byte("a\tb\n1\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := fixture.Read(bad); err == nil {
		t.Error("a row with a missing field must fail")
	}
}

func TestFixtureFloats(t *testing.T) {
	type pair struct {
		s  string
		ok bool
	}
	for _, c := range []pair{{"-", false}, {"nan", true}, {"inf", true}, {"-inf", true}, {"1.5", true}} {
		_, ok, err := fixture.Float(c.s)
		if err != nil || ok != c.ok {
			t.Errorf("%q: ok %v err %v", c.s, ok, err)
		}
	}
	if _, _, err := fixture.Float("x"); err == nil {
		t.Error("bad float")
	}
	v, err := fixture.Floats("1;2;3", ";")
	if err != nil || len(v) != 3 {
		t.Error("list")
	}
	if v, err := fixture.Floats("-", ";"); err != nil || len(v) != 0 {
		t.Error("dash list")
	}
}
