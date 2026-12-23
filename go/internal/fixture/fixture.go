// Package fixture reads the tab separated files of tests/fixtures.
package fixture

import (
	"bufio"
	"fmt"
	"math"
	"os"
	"strconv"
	"strings"
)

// Table is a fixture file: column names and rows of text fields.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read reads a fixture file. Lines that start with # are skipped.
func Read(path string) (*Table, error) {
	f, err := os.Open(path) //nolint:gosec // the path comes from the test code
	if err != nil {
		return nil, err
	}
	defer func() { _ = f.Close() }()
	t := &Table{}
	sc := bufio.NewScanner(f)
	sc.Buffer(make([]byte, 1<<20), 1<<26)
	for n := 1; sc.Scan(); n++ {
		line := strings.TrimRight(sc.Text(), "\r")
		if strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		if t.Columns == nil {
			t.Columns = fields
			continue
		}
		if len(fields) != len(t.Columns) {
			return nil, fmt.Errorf("%s:%d: %d fields, expected %d", path, n, len(fields), len(t.Columns))
		}
		t.Rows = append(t.Rows, fields)
	}
	if err := sc.Err(); err != nil {
		return nil, err
	}
	return t, nil
}

// Col gives the index of a column, or -1.
func (t *Table) Col(name string) int {
	for i, c := range t.Columns {
		if c == name {
			return i
		}
	}
	return -1
}

// Float parses a field. A "-" gives ok false.
func Float(field string) (v float64, ok bool, err error) {
	switch field {
	case "-":
		return 0, false, nil
	case "nan":
		return math.NaN(), true, nil
	case "inf":
		return math.Inf(1), true, nil
	case "-inf":
		return math.Inf(-1), true, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	if err != nil {
		return 0, false, err
	}
	return v, true, nil
}

// Floats parses a list field. A "-" gives no values.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" || field == "" {
		return nil, nil
	}
	parts := strings.Split(field, sep)
	out := make([]float64, 0, len(parts))
	for _, p := range parts {
		v, ok, err := Float(p)
		if err != nil {
			return nil, err
		}
		if !ok {
			return nil, fmt.Errorf("fixture: unexpected - in list %q", field)
		}
		out = append(out, v)
	}
	return out, nil
}
