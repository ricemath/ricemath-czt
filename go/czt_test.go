package czt

import (
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"testing"

	"github.com/ricemath/ricemath-czt/go/internal/fixture"
)

func TestVersion(t *testing.T) {
	b, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	m := regexp.MustCompile(`(?m)^version\s*=\s*"([^"]+)"`).FindSubmatch(b)
	if m == nil || string(m[1]) != Version {
		t.Fatalf("Version %q, Cargo.toml %q", Version, m)
	}
}

func TestErrors(t *testing.T) {
	all := []struct {
		err  error
		self error
		text string
	}{
		{&InvalidInputError{Name: "n", Reason: "must be even"}, ErrInvalidInput, "n: must be even"},
		{&LengthError{Name: "x", Expected: 8, Found: 3}, ErrLength, "x: length 3, expected 8"},
		{&OverflowError{Function: "f"}, ErrOverflow, "f: the value does not fit"},
		{&WriteError{}, ErrWrite, "the writer reported an error"},
	}
	sentinels := []error{ErrInvalidInput, ErrLength, ErrOverflow, ErrWrite}
	for _, c := range all {
		w := fmt.Errorf("wrap: %w", c.err)
		if c.err.Error() != c.text {
			t.Errorf("text %q, want %q", c.err.Error(), c.text)
		}
		for _, s := range sentinels {
			if got, want := errors.Is(w, s), errors.Is(c.self, s); got != want {
				t.Errorf("%v Is %v = %v", c.err, s, got)
			}
		}
	}
	var ii *InvalidInputError
	if !errors.As(fmt.Errorf("w: %w", all[0].err), &ii) || ii.Name != "n" || ii.Reason != "must be even" {
		t.Error("As InvalidInputError")
	}
	var le *LengthError
	if !errors.As(fmt.Errorf("w: %w", all[1].err), &le) || le.Expected != 8 || le.Found != 3 {
		t.Error("As LengthError")
	}
	var oe *OverflowError
	if !errors.As(fmt.Errorf("w: %w", all[2].err), &oe) || oe.Function != "f" {
		t.Error("As OverflowError")
	}
	var we *WriteError
	if !errors.As(fmt.Errorf("w: %w", all[3].err), &we) {
		t.Error("As WriteError")
	}
}

func TestFixtureReader(t *testing.T) {
	tb, err := fixture.Read("../tests/fixtures/values.tsv")
	if err != nil {
		t.Fatal(err)
	}
	if len(tb.Rows) != 98 {
		t.Errorf("rows %d, want 98", len(tb.Rows))
	}
	want := []string{"function", "args", "error", "value", "scale"}
	if fmt.Sprint(tb.Columns) != fmt.Sprint(want) {
		t.Errorf("columns %v", tb.Columns)
	}
	if tb.Col("value") != 3 || tb.Col("nope") != -1 {
		t.Error("Col")
	}
	files, _ := filepath.Glob("../tests/fixtures/*.tsv")
	for _, f := range files {
		if _, err := fixture.Read(f); err != nil {
			t.Errorf("%s: %v", f, err)
		}
	}
	bad := filepath.Join(t.TempDir(), "bad.tsv")
	if err := os.WriteFile(bad, []byte("# c\na\tb\n1\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := fixture.Read(bad); err == nil {
		t.Error("short row accepted")
	}
}

func TestFixtureFloat(t *testing.T) {
	if _, ok, err := fixture.Float("-"); ok || err != nil {
		t.Error("dash")
	}
	for _, s := range []string{"nan", "inf", "-inf", "1.5"} {
		if _, ok, err := fixture.Float(s); !ok || err != nil {
			t.Error(s)
		}
	}
	v, err := fixture.Floats("1;2;3", ";")
	if err != nil || len(v) != 3 {
		t.Error("Floats")
	}
	if v, _ := fixture.Floats("-", ";"); len(v) != 0 {
		t.Error("Floats dash")
	}
}
