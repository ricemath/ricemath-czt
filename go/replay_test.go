package czt

// The replay helper: the Go port of tests/common/mod.rs and of the replay
// functions of tests/direct.rs and tests/fast.rs. The tolerance of a row is
//
//	limit = factor * (len(x) + 1) * epsilon * scale
//
// with the factor 8 for CztDirect and 16 for Czt, as in the Rust tests.

import (
	"errors"
	"fmt"
	"math"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-czt/go/internal/fixture"
)

// fixtureRow is one row of tests/fixtures/values.tsv.
type fixtureRow struct {
	args  []string // the arguments
	err   string   // empty, or the kind of the error
	value string   // the expected value
	scale string   // the size for an error limit, or empty
}

// fixtureRows gives the rows of one function. It checks the rules of
// `rows` in tests/common/mod.rs: at least one row; every row has arguments
// and has an empty error or an empty value; no scale holds a semicolon.
func fixtureRows(function string) ([]fixtureRow, error) {
	table, err := fixture.Read(filepath.Join("..", "tests", "fixtures", "values.tsv"))
	if err != nil {
		return nil, err
	}
	var found []fixtureRow
	for _, c := range table.Rows {
		if c[0] == function {
			found = append(found, fixtureRow{strings.Split(c[1], ";"), c[2], c[3], c[4]})
		}
	}
	if len(found) == 0 {
		return nil, fmt.Errorf("no fixture rows for %s", function)
	}
	for _, r := range found {
		if len(r.args) == 0 || (r.err != "" && r.value != "") || strings.Contains(r.scale, ";") {
			return nil, fmt.Errorf("bad fixture row of %s: %+v", function, r)
		}
	}
	return found, nil
}

// fixtureList gives the items of a list with commas; empty items are skipped.
func fixtureList(text string) ([]float64, error) {
	var items []float64
	for _, part := range strings.Split(text, ",") {
		if part == "" {
			continue
		}
		v, err := strconv.ParseFloat(part, 64)
		if err != nil {
			return nil, err
		}
		items = append(items, v)
	}
	return items, nil
}

// pairs reads a list of re,im numbers as complex numbers.
func pairs[T Float](text string) ([]Complex[T], error) {
	list, err := fixtureList(text)
	if err != nil {
		return nil, err
	}
	if len(list)%2 != 0 {
		return nil, fmt.Errorf("odd number of items in %q", text)
	}
	x := make([]Complex[T], 0, len(list)/2)
	for i := 0; i < len(list); i += 2 {
		x = append(x, NewComplex(fromF64[T](list[i]), fromF64[T](list[i+1])))
	}
	return x, nil
}

// replayReport is the result of a replay.
type replayReport struct {
	Rows      int      // the number of rows
	ErrorRows int      // the number of rows that expect an error
	Worst     float64  // the largest absolute error of a value row
	Failed    []string // one message for each failed row
}

// message is the text of the failure: it starts with "failed rows".
func (r replayReport) message() string {
	return fmt.Sprintf("failed rows %d of %d: %s", len(r.Failed), r.Rows, strings.Join(r.Failed, "; "))
}

// errorKind gives the kind and the input name of a typed error, as
// "kind" or "kind:name" (the form of the error column of the fixtures).
func errorKind(err error) string {
	var in *InvalidInputError
	var ln *LengthError
	var ov *OverflowError
	switch {
	case errors.As(err, &in):
		return "invalid_input:" + in.Name
	case errors.As(err, &ln):
		return "length:" + ln.Name
	case errors.As(err, &ov):
		return "overflow"
	case errors.Is(err, ErrWrite):
		return "write"
	}
	return "other"
}

// matchesError is true when the error is of the expected kind (and of the
// expected input name, when the fixture gives one).
func matchesError(err error, expected string) bool {
	if err == nil {
		return false
	}
	got := errorKind(err)
	return got == expected || strings.SplitN(got, ":", 2)[0] == expected
}

// spectrumFunc is the shape of a function that gives the spectrum of x at
// start, step and m frequencies: the arguments of the rows of `czt`.
type spectrumFunc[T Float] func(x []Complex[T], start, step T, m int) ([]Complex[T], error)

// replaySpectrum replays the rows of function with fn and checks each row
// with the tolerance factor*(len(x)+1)*epsilon*scale. It fails on a
// fixture problem and reports in the result what failed.
func replaySpectrum[T Float](function string, factor float64, fn spectrumFunc[T]) (replayReport, error) {
	rows, err := fixtureRows(function)
	if err != nil {
		return replayReport{}, err
	}
	report := replayReport{Rows: len(rows)}
	for i, r := range rows {
		if r.err != "" {
			report.ErrorRows++
		}
		if msg := replayRow(r, factor, fn, &report); msg != "" {
			report.Failed = append(report.Failed, fmt.Sprintf("row %d: %s", i, msg))
		}
	}
	return report, nil
}

// replayRow checks one row; it gives "" when the row passes.
func replayRow[T Float](r fixtureRow, factor float64, fn spectrumFunc[T], report *replayReport) string {
	start, e1 := strconv.ParseFloat(r.args[0], 64)
	step, e2 := strconv.ParseFloat(r.args[1], 64)
	m, e3 := strconv.Atoi(r.args[2])
	x, e4 := pairs[T](r.args[3])
	if err := errors.Join(e1, e2, e3, e4); err != nil {
		return "bad arguments: " + err.Error()
	}
	out, err := fn(x, fromF64[T](start), fromF64[T](step), m)
	if r.err != "" {
		if !matchesError(err, r.err) {
			return fmt.Sprintf("expected error %s, got %v", r.err, err)
		}
		return ""
	}
	if err != nil {
		return "unexpected error: " + err.Error()
	}
	size, perr := strconv.ParseFloat(r.scale, 64)
	expected, lerr := fixtureList(r.value)
	if err := errors.Join(perr, lerr); err != nil {
		return "bad fixture: " + err.Error()
	}
	if len(out)*2 != len(expected) {
		return fmt.Sprintf("%d values, expected %d", len(out)*2, len(expected))
	}
	// Each term has a phase error of at most a few epsilon for each turn.
	limit := factor * (float64(len(x)) + 1.0) * float64(epsilon[T]()) * size
	for k, v := range out {
		for j, g := range [2]float64{float64(v.Re), float64(v.Im)} {
			d := math.Abs(g - expected[2*k+j])
			report.Worst = math.Max(report.Worst, d)
			if !(d <= limit) {
				return fmt.Sprintf("%v %v %v", g, expected[2*k+j], limit)
			}
		}
	}
	return ""
}

// runReplay replays a function for a test: it logs the report, fails when
// the function has no row or has too few rows, and reports all failed rows
// in one t.Errorf that starts with "failed rows". It returns the report.
func runReplay[T Float](t *testing.T, function string, factor float64, fn spectrumFunc[T]) replayReport {
	t.Helper()
	report, err := replaySpectrum(function, factor, fn)
	if err != nil {
		t.Fatalf("replay of %s: %v", function, err)
	}
	t.Logf("replay of %s: %d rows, %d error rows, worst error %g", function, report.Rows, report.ErrorRows, report.Worst)
	if report.Rows <= 25 {
		t.Fatalf("only %d rows for %s, expected more than 25", report.Rows, function)
	}
	if len(report.Failed) > 0 {
		t.Errorf("%s", report.message())
	}
	return report
}

// TestReplayHelpers checks the helpers of this file against their rules.
func TestReplayHelpers(t *testing.T) {
	if _, err := fixtureRows("no_such_function"); err == nil {
		t.Error("a function with no row must fail")
	}
	rows, err := fixtureRows("czt")
	if err != nil || len(rows) != 32 {
		t.Fatalf("czt rows %d, err %v", len(rows), err)
	}
	list, err := fixtureList("1.5,,-2,")
	if err != nil || len(list) != 2 || list[0] != 1.5 || list[1] != -2 {
		t.Errorf("list %v, err %v", list, err)
	}
	if _, err := fixtureList("1,x"); err == nil {
		t.Error("a bad number must fail")
	}
	if !matchesError(&LengthError{Name: "x"}, "length") || !matchesError(&LengthError{Name: "x"}, "length:x") ||
		matchesError(&LengthError{Name: "x"}, "length:out") || matchesError(nil, "length") {
		t.Error("matchesError")
	}
}
