package czt

import (
	"os"
	"regexp"
	"strings"
	"testing"
)

const outputMarker = "<!-- expected output of go/example_test.go -->"

func readDoc(t *testing.T) string {
	t.Helper()
	b, err := os.ReadFile("README.md")
	if err != nil {
		t.Fatal(err)
	}
	return string(b)
}

func readExample(t *testing.T) string {
	t.Helper()
	b, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	return string(b)
}

// dedent removes the leading tabs and spaces of every line.
func dedent(lines []string) string {
	out := make([]string, len(lines))
	for i, l := range lines {
		out[i] = strings.TrimLeft(l, " \t")
	}
	return strings.Join(out, "\n")
}

// markedParts gives the code between each docs:start and docs:end, and the
// Output lines of each example that has such a part.
func markedParts(t *testing.T, src string) (code []string, output []string) {
	t.Helper()
	cur, outs := make([]string, 0, 16), make([]string, 0, 16)
	marked, inCode, inOutput := false, false, false
	flush := func() {
		if marked {
			output = append(output, outs...)
		}
		cur, outs, marked, inCode, inOutput = cur[:0], outs[:0], false, false, false
	}
	for _, line := range strings.Split(src, "\n") {
		trimmed := strings.TrimSpace(line)
		switch {
		case strings.HasPrefix(line, "func "):
			flush()
		case trimmed == "// docs:start":
			inCode, marked = true, true
			cur = cur[:0]
		case trimmed == "// docs:end":
			inCode = false
			code = append(code, dedent(cur))
		case inCode:
			cur = append(cur, line)
		case trimmed == "// Output:":
			inOutput = true
		case inOutput && !strings.HasPrefix(trimmed, "//"):
			inOutput = false
		case inOutput:
			outs = append(outs, strings.TrimPrefix(strings.TrimPrefix(trimmed, "//"), " "))
		}
	}
	flush()
	return code, output
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := readDoc(t)
	code, output := markedParts(t, readExample(t))
	if len(code) != 2 {
		t.Fatalf("marked parts %d, want 2", len(code))
	}
	matches := regexp.MustCompile("(?s)```go\n(.*?)```").FindAllStringSubmatch(doc, -1)
	blocks := make([]string, 0, len(matches))
	for _, m := range matches {
		blocks = append(blocks, dedent(strings.Split(strings.TrimRight(m[1], "\n"), "\n")))
	}
	for _, c := range code {
		found := false
		for _, b := range blocks {
			if strings.Contains(b, c) {
				found = true
			}
		}
		if !found {
			t.Errorf("go/README.md has no go block with this code:\n%s", c)
		}
	}
	i := strings.Index(doc, outputMarker)
	if i < 0 {
		t.Fatalf("go/README.md has no line %q", outputMarker)
	}
	m := regexp.MustCompile("(?s)```text\n(.*?)```").FindStringSubmatch(doc[i+len(outputMarker):])
	if m == nil {
		t.Fatal("no text block after the marker line")
	}
	got := strings.Split(strings.TrimRight(m[1], "\n"), "\n")
	for j := 0; j < len(output) || j < len(got); j++ {
		var w, g string
		if j < len(output) {
			w = output[j]
		}
		if j < len(got) {
			g = got[j]
		}
		if w != g {
			t.Errorf("output line %d: go/README.md has %q, example has %q", j+1, g, w)
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := readDoc(t)
	names := []string{
		"Direct", "ScratchLen", "Czt", "Batch", "Spiral", "BandFrequencies",
		"ZoomFft", "Frft", "FrftInverse", "DtftBand", "U", "FrftU",
		"DtftBandU", "ZoomFftU", "AmplitudePhaseU",
	}
	for _, n := range names {
		if !strings.Contains(doc, "`"+n+"`") {
			t.Errorf("go/README.md does not name `%s`", n)
		}
	}
}
