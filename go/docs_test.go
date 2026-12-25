package fftlog

import (
	"os"
	"strings"
	"testing"
)

// docsMarker is the line of docs/go.md that comes before the expected output block.
const docsMarker = "<!-- expected output of go/example_test.go -->"

// fenceBody gives the text of the first block in text that ends at a closing fence.
func fenceBody(text string) (string, bool) {
	before, _, found := strings.Cut(text, "```")
	return before, found
}

// goBlocks gives the text of each go block of a document.
func goBlocks(doc string) []string {
	var blocks []string
	for _, part := range strings.Split(doc, "```go\n")[1:] {
		if body, ok := fenceBody(part); ok {
			blocks = append(blocks, body)
		}
	}
	return blocks
}

// markedExample is the marked code and the Output lines of the examples of example_test.go.
type markedExample struct {
	code   []string
	output []string
}

// parseExamples reads the marked parts of the text of example_test.go.
func parseExamples(source string) []markedExample {
	var found []markedExample
	var cur markedExample
	inCode, marked, inOutput := false, false, false
	flush := func() {
		if marked {
			found = append(found, cur)
		}
		cur, inCode, marked, inOutput = markedExample{}, false, false, false
	}
	for _, line := range strings.Split(source, "\n") {
		trim := strings.TrimSpace(line)
		switch {
		case strings.HasPrefix(line, "func "):
			flush()
		case trim == "// docs:start":
			inCode, marked = true, true
		case trim == "// docs:end":
			inCode = false
		case inCode:
			cur.code = append(cur.code, strings.TrimPrefix(line, "\t"))
		case trim == "// Output:":
			inOutput = true
		case inOutput && strings.HasPrefix(trim, "// "):
			cur.output = append(cur.output, strings.TrimPrefix(trim, "// "))
		}
	}
	flush()
	return found
}

// docsOutput gives the lines of the text block after the marker line.
func docsOutput(t *testing.T, doc string) []string {
	t.Helper()
	_, rest, found := strings.Cut(doc, docsMarker)
	if !found {
		t.Fatal("docs/go.md has no expected output marker")
	}
	_, rest, found = strings.Cut(rest, "```text\n")
	if !found {
		t.Fatal("no text block after the marker")
	}
	body, _ := fenceBody(rest)
	return strings.Split(strings.TrimSuffix(body, "\n"), "\n")
}

// TestDocsGoHoldsTheExample checks that the marked code of example_test.go is in a go block of
// docs/go.md and that the Output lines of the marked examples equal the text block.
func TestDocsGoHoldsTheExample(t *testing.T) {
	rawDoc, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	rawSource, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	doc := string(rawDoc)
	blocks := goBlocks(doc)
	var want []string
	for _, ex := range parseExamples(string(rawSource)) {
		text := strings.Join(ex.code, "\n") + "\n"
		found := false
		for _, b := range blocks {
			found = found || strings.Contains(b, text)
		}
		if !found {
			t.Errorf("docs/go.md has no go block with the marked code:\n%s", text)
		}
		want = append(want, ex.output...)
	}
	got := docsOutput(t, doc)
	for i := 0; i < len(want) || i < len(got); i++ {
		var w, g string
		if i < len(want) {
			w = want[i]
		}
		if i < len(got) {
			g = got[i]
		}
		if w != g {
			t.Errorf("output line %d: example has %q, docs/go.md has %q", i+1, w, g)
		}
	}
}

// TestDocsGoNamesEveryFunction checks that docs/go.md names each of the 21 Go functions.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	raw, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	doc := string(raw)
	names := []string{
		"LnGamma", "Coefficients", "LowRingingOffset", "LogGrid", "ReciprocalCenter",
		"Fht", "Ifht", "FhtScratchLen", "Mellin", "InverseMellin", "MellinScratchLen",
		"HankelOgata", "SphericalBessel", "IsphericalBessel", "FhtU", "IfhtU",
		"SphericalBesselU", "IsphericalBesselU", "MellinU", "FhtUScratchLen", "AmplitudePhaseStd",
	}
	if len(names) != 21 {
		t.Fatalf("the list has %d names, want 21", len(names))
	}
	for _, name := range names {
		if !strings.Contains(doc, "`"+name+"`") {
			t.Errorf("docs/go.md does not name %s", name)
		}
	}
	if strings.Contains(doc, "TODO") {
		t.Error("docs/go.md has a TODO")
	}
}
