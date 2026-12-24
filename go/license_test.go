package fftlog_test

import (
	"bytes"
	"os"
	"testing"
)

// TestLicenceFilesEqualTheRoot checks that go/ carries the licence files of the repository root,
// so that pkg.go.dev shows the module and its licence.
func TestLicenceFilesEqualTheRoot(t *testing.T) {
	for _, name := range []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"} {
		mine, err := os.ReadFile(name) //nolint:gosec // fixed names in this test
		if err != nil {
			t.Fatalf("go/%s: %v", name, err)
		}
		root, err := os.ReadFile("../" + name) //nolint:gosec // fixed names in this test
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		if len(mine) == 0 || !bytes.Equal(mine, root) {
			t.Errorf("go/%s differs from the file of the root", name)
		}
	}
}

// TestModulePath checks the module path of go.mod.
func TestModulePath(t *testing.T) {
	data, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.HasPrefix(data, []byte("module ricemath.com/fftlog\n")) {
		t.Errorf("go.mod has the wrong module path")
	}
}
