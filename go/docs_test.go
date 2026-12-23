package fftlog

import (
	"os"
	"strings"
	"testing"
)

// docsMarker is the line of docs/go.md that comes before the expected output block.
const docsMarker = "<!-- expected output of go/example_test.go -->"

// readText reads a file of the repository as text.
func readText(t *testing.T, path string) string {
	t.Helper()
	raw, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	return string(raw)
}

// goBlocks gives the text of each go block of a document.
func goBlocks(doc string) []string {
	var blocks []string
	for _, part := range strings.Split(doc, "```go\n")[1:] {
		if end := strings.Index(part, "```"); end >= 0 {
			blocks = append(blocks, part[:end])
		}
	}
	return blocks
}

// TestDocsGoHoldsTheExample checks that the marked code of example_test.go is in a go block of
// docs/go.md and that the Output lines of the marked examples equal the text block.
func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := readText(t, "../docs/go.md")
	lines := strings.Split(readText(t, "example_test.go"), "\n")
	blocks := goBlocks(doc)
	var want []string
	var code []string
	inCode, marked := false, false
	inOutput := false
	flush := func() {
		if marked && len(code) > 0 {
			text := strings.Join(code, "\n") + "\n"
			found := false
			for _, b := range blocks {
				if strings.Contains(b, text) {
					found = true
				}
			}
			if !found {
				t.Errorf("docs/go.md has no go block with the marked code:\n%s", text)
			}
		}
		code, marked, inCode, inOutput = nil, false, false, false
	}
	for _, line := range lines {
		trim := strings.TrimSpace(line)
		switch {
		case strings.HasPrefix(line, "func "):
			flush()
		case trim == "// docs:start":
			inCode, marked = true, true
			code = nil
		case trim == "// docs:end":
			inCode = false
		case inCode:
			code = append(code, strings.TrimPrefix(line, "\t"))
		case trim == "// Output:":
			inOutput = true
		case inOutput && strings.HasPrefix(trim, "// ") && marked:
			want = append(want, strings.TrimPrefix(trim, "// "))
		}
	}
	flush()
	index := strings.Index(doc, docsMarker)
	if index < 0 {
		t.Fatal("docs/go.md has no expected output marker")
	}
	rest := doc[index+len(docsMarker):]
	start := strings.Index(rest, "```text\n")
	if start < 0 {
		t.Fatal("no text block after the marker")
	}
	rest = rest[start+len("```text\n"):]
	got := strings.Split(strings.TrimSuffix(rest[:strings.Index(rest, "```")], "\n"), "\n")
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
	doc := readText(t, "../docs/go.md")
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
