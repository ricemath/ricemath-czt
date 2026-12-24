package czt

import (
	"bytes"
	"os"
	"strings"
	"testing"
)

// Given the Go module, when its files are read, then the licence files equal those of the root.
func TestLicenceFilesEqualRoot(t *testing.T) {
	for _, name := range []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"} {
		root, err := os.ReadFile("../" + name) //nolint:gosec // fixed file names of this test
		if err != nil {
			t.Fatal(err)
		}
		here, err := os.ReadFile(name) //nolint:gosec // fixed file names of this test
		if err != nil {
			t.Fatalf("go/%s is missing: %v", name, err)
		}
		if !bytes.Equal(root, here) {
			t.Errorf("go/%s differs from %s", name, name)
		}
	}
}

// Given go.mod, when it is read, then the module path is ricemath.com/czt.
func TestModulePath(t *testing.T) {
	b, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.HasPrefix(string(b), "module ricemath.com/czt\n") {
		t.Errorf("unexpected go.mod: %q", b)
	}
}

// Given the Go module, when its folder is read, then CHANGELOG.md and INSTALL.md exist.
func TestChangelogAndInstallExist(t *testing.T) {
	for _, name := range []string{"CHANGELOG.md", "INSTALL.md"} {
		if _, err := os.Stat(name); err != nil {
			t.Errorf("go/%s is missing: %v", name, err)
		}
	}
}
