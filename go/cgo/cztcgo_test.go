//go:build cgo

package cztcgo

// The agreement test: for each wrapped function and each row of
// tests/fixtures/values.tsv, the cgo function and the pure Go function of
// package czt both give a value or both give the same error kind. The row
// helpers are a short copy of go/replay_test.go (a test package cannot import it).

import (
	"errors"
	"fmt"
	"math"
	"path/filepath"
	"strconv"
	"strings"
	"sync"
	"testing"
	"unsafe"

	czt "github.com/ricemath/ricemath-czt/go"
	"github.com/ricemath/ricemath-czt/go/internal/fixture"
)

type fixtureRow struct {
	args  []string
	err   string
	value string
	scale string
}

// fixtureRows gives the rows of one function of values.tsv.
func fixtureRows(t testing.TB, function string) []fixtureRow {
	t.Helper()
	table, err := fixture.Read(filepath.Join("..", "..", "tests", "fixtures", "values.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	var found []fixtureRow
	for _, c := range table.Rows {
		if c[0] == function {
			found = append(found, fixtureRow{strings.Split(c[1], ";"), c[2], c[3], c[4]})
		}
	}
	if len(found) == 0 {
		t.Fatalf("no fixture rows for %s", function)
	}
	return found
}

// fixtureList gives the items of a list with commas; empty items are skipped.
func fixtureList(text string) []float64 {
	var items []float64
	for _, part := range strings.Split(text, ",") {
		if part == "" {
			continue
		}
		v, err := strconv.ParseFloat(part, 64)
		if err != nil {
			panic(err)
		}
		items = append(items, v)
	}
	return items
}

func num(s string) float64 {
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		panic(err)
	}
	return v
}

func epsilon[T czt.Float]() float64 {
	if unsafe.Sizeof(T(0)) == 4 {
		return math.Pow(2, -23)
	}
	return math.Pow(2, -52)
}

// errorKind gives the kind and the input name of a typed error.
func errorKind(err error) string {
	var in *czt.InvalidInputError
	var ln *czt.LengthError
	var ov *czt.OverflowError
	switch {
	case errors.As(err, &in):
		return "invalid_input:" + in.Name
	case errors.As(err, &ln):
		return "length:" + ln.Name
	case errors.As(err, &ov):
		return "overflow"
	}
	return "other"
}

// matchesError is true when the error is of the expected kind of the fixture.
func matchesError(err error, expected string) bool {
	if err == nil {
		return false
	}
	got := errorKind(err)
	return got == expected || strings.SplitN(got, ":", 2)[0] == expected
}

// data is the arguments of one row, for every function family.
type data[T czt.Float] struct {
	x           []czt.Complex[T]
	xr          []T
	start, step T
	m           int
	a, w        czt.Complex[T]
	low, high   T
	rate        T
	include     bool
}

func cvt[T czt.Float](list []float64) []T {
	out := make([]T, len(list))
	for i, v := range list {
		out[i] = T(v)
	}
	return out
}

func pairs[T czt.Float](text string) []czt.Complex[T] {
	list := cvt[T](fixtureList(text))
	x := make([]czt.Complex[T], len(list)/2)
	for i := range x {
		x[i] = czt.NewComplex(list[2*i], list[2*i+1])
	}
	return x
}

func (d *data[T]) fill() {
	for _, c := range d.x {
		d.xr = append(d.xr, c.Re)
	}
}

func (d *data[T]) reals() []czt.Real[T] {
	out := make([]czt.Real[T], len(d.xr))
	for i, v := range d.xr {
		out[i] = czt.Real[T]{Value: v}
	}
	return out
}

func (d *data[T]) stdC() []czt.Complex[T] {
	return []czt.Complex[T]{czt.NewComplex(T(0.01), T(0.02))}
}

func (d *data[T]) stdR() []czt.Real[T] { return []czt.Real[T]{{Value: T(0.01)}} }

// scratch gives a scratch slice that is long enough for every function.
func (d *data[T]) scratch() []czt.Complex[T] {
	n, _ := czt.ScratchLen(len(d.x), d.m)
	return make([]czt.Complex[T], n+2*(len(d.x)+d.m)+16)
}

func (d *data[T]) out() []czt.Complex[T] { return make([]czt.Complex[T], d.m) }

// impl is one implementation: the functions of package czt or of this package.
type impl[T czt.Float] struct {
	direct   func(x []czt.Complex[T], start, step T, out []czt.Complex[T]) error
	czt      func(x []czt.Complex[T], start, step T, out, scratch []czt.Complex[T]) error
	batch    func(x []czt.Complex[T], n int, start, step T, out, scratch []czt.Complex[T]) error
	spiral   func(x []czt.Complex[T], a, w czt.Complex[T], out, scratch []czt.Complex[T]) error
	band     func(low, high T, include bool, out []T) error
	zoom     func(x []T, low, high, rate T, include bool, out, scratch []czt.Complex[T]) error
	frft     func(x []czt.Complex[T], alpha T, out, scratch []czt.Complex[T]) error
	frftInv  func(x, out, scratch []czt.Complex[T]) error
	dtft     func(x []czt.Complex[T], start, step T, out, scratch []czt.Complex[T]) error
	dtftReal func(x []czt.Real[T], start, step T, out, scratch []czt.Complex[T]) error
	u        func(x, sd []czt.Complex[T], start, step T, out []czt.Complex[T], v []czt.Variance[T], scratch []czt.Complex[T]) error
	frftU    func(x, sd []czt.Complex[T], alpha T, out []czt.Complex[T], v []czt.Variance[T], scratch []czt.Complex[T]) error
	dtftU    func(x, sd []czt.Complex[T], start, step T, out []czt.Complex[T], v []czt.Variance[T], scratch []czt.Complex[T]) error
	dtftRU   func(x, sd []czt.Real[T], start, step T, out []czt.Complex[T], v []czt.Variance[T], scratch []czt.Complex[T]) error
	zoomU    func(x, sd []T, low, high, rate T, include bool, out []czt.Complex[T], v []czt.Variance[T], scratch []czt.Complex[T]) error
	ampPhase func(v czt.Complex[T], variance czt.Variance[T]) (T, T, error)
	scratchN func(n, m int) (int, bool)
}

func pureImpl[T czt.Float]() *impl[T] {
	return &impl[T]{
		direct: czt.Direct[T], czt: czt.Czt[T], batch: czt.Batch[T], spiral: czt.Spiral[T],
		band: czt.BandFrequencies[T], zoom: czt.ZoomFft[T], frft: czt.Frft[T], frftInv: czt.FrftInverse[T],
		dtft:     czt.DtftBand[T, czt.Complex[T]],
		dtftReal: czt.DtftBand[T, czt.Real[T]],
		u:        czt.U[T], frftU: czt.FrftU[T],
		dtftU:  czt.DtftBandU[T, czt.Complex[T]],
		dtftRU: czt.DtftBandU[T, czt.Real[T]],
		zoomU:  czt.ZoomFftU[T], ampPhase: czt.AmplitudePhaseU[T], scratchN: czt.ScratchLen,
	}
}

func cgoImpl64() *impl[float64] {
	return &impl[float64]{
		direct: Direct, czt: Czt, batch: Batch, spiral: Spiral, band: BandFrequencies, zoom: ZoomFft,
		frft: Frft, frftInv: FrftInverse, dtft: DtftBand, dtftReal: DtftBandReal, u: U, frftU: FrftU,
		dtftU: DtftBandU, dtftRU: DtftBandRealU, zoomU: ZoomFftU, ampPhase: AmplitudePhaseU, scratchN: ScratchLen,
	}
}

func cgoImpl32() *impl[float32] {
	return &impl[float32]{
		direct: DirectF32, czt: CztF32, batch: BatchF32, spiral: SpiralF32, band: BandFrequenciesF32,
		zoom: ZoomFftF32, frft: FrftF32, frftInv: FrftInverseF32, dtft: DtftBandF32, dtftReal: DtftBandRealF32,
		u: UF32, frftU: FrftUF32, dtftU: DtftBandUF32, dtftRU: DtftBandRealUF32, zoomU: ZoomFftUF32,
		ampPhase: AmplitudePhaseUF32, scratchN: ScratchLen,
	}
}

func flat[T czt.Float](out []czt.Complex[T], v []czt.Variance[T]) []float64 {
	r := make([]float64, 0, 2*len(out)+3*len(v))
	for _, c := range out {
		r = append(r, float64(c.Re), float64(c.Im))
	}
	for _, c := range v {
		r = append(r, float64(c.Re), float64(c.Im), float64(c.Cov))
	}
	return r
}

// op is one function: the fixture rows it uses, its tolerance factor, and a
// call that gives the flat result. exact is true when the row values are the
// expected result of this function.
type op[T czt.Float] struct {
	name   string
	fn     string
	factor float64
	exact  bool
	run    func(a *impl[T], d *data[T]) ([]float64, error)
}

func ops[T czt.Float]() []op[T] {
	spec := func(f func(a *impl[T], d *data[T], out []czt.Complex[T]) error) func(a *impl[T], d *data[T]) ([]float64, error) {
		return func(a *impl[T], d *data[T]) ([]float64, error) {
			out := d.out()
			err := f(a, d, out)
			return flat(out, nil), err
		}
	}
	unc := func(f func(a *impl[T], d *data[T], out []czt.Complex[T], v []czt.Variance[T]) error) func(a *impl[T], d *data[T]) ([]float64, error) {
		return func(a *impl[T], d *data[T]) ([]float64, error) {
			out, v := d.out(), make([]czt.Variance[T], d.m)
			err := f(a, d, out, v)
			return flat(out, v), err
		}
	}
	return []op[T]{
		{"Direct", "czt", 8, true, spec(func(a *impl[T], d *data[T], o []czt.Complex[T]) error {
			return a.direct(d.x, d.start, d.step, o)
		})},
		{"Czt", "czt", 16, true, spec(func(a *impl[T], d *data[T], o []czt.Complex[T]) error {
			return a.czt(d.x, d.start, d.step, o, d.scratch())
		})},
		{"Batch", "czt", 16, false, spec(func(a *impl[T], d *data[T], o []czt.Complex[T]) error {
			return a.batch(d.x, len(d.x), d.start, d.step, o, d.scratch())
		})},
		{"Frft", "czt", 16, false, spec(func(a *impl[T], d *data[T], o []czt.Complex[T]) error {
			return a.frft(d.x, d.step, o, d.scratch())
		})},
		{"FrftInverse", "czt", 16, false, func(a *impl[T], d *data[T]) ([]float64, error) {
			out := make([]czt.Complex[T], len(d.x))
			err := a.frftInv(d.x, out, d.scratch())
			return flat(out, nil), err
		}},
		{"DtftBand", "czt", 16, false, spec(func(a *impl[T], d *data[T], o []czt.Complex[T]) error {
			return a.dtft(d.x, d.start, d.step, o, d.scratch())
		})},
		{"DtftBandReal", "czt", 16, false, spec(func(a *impl[T], d *data[T], o []czt.Complex[T]) error {
			return a.dtftReal(d.reals(), d.start, d.step, o, d.scratch())
		})},
		{"U", "czt", 16, false, unc(func(a *impl[T], d *data[T], o []czt.Complex[T], v []czt.Variance[T]) error {
			return a.u(d.x, d.stdC(), d.start, d.step, o, v, d.scratch())
		})},
		{"FrftU", "czt", 16, false, unc(func(a *impl[T], d *data[T], o []czt.Complex[T], v []czt.Variance[T]) error {
			return a.frftU(d.x, d.stdC(), d.step, o, v, d.scratch())
		})},
		{"DtftBandU", "czt", 16, false, unc(func(a *impl[T], d *data[T], o []czt.Complex[T], v []czt.Variance[T]) error {
			return a.dtftU(d.x, d.stdC(), d.start, d.step, o, v, d.scratch())
		})},
		{"DtftBandRealU", "czt", 16, false, unc(func(a *impl[T], d *data[T], o []czt.Complex[T], v []czt.Variance[T]) error {
			return a.dtftRU(d.reals(), d.stdR(), d.start, d.step, o, v, d.scratch())
		})},
		{"Spiral", "czt_spiral", 16, true, spec(func(a *impl[T], d *data[T], o []czt.Complex[T]) error {
			return a.spiral(d.x, d.a, d.w, o, d.scratch())
		})},
		{"ZoomFft", "zoom_fft", 32, true, spec(func(a *impl[T], d *data[T], o []czt.Complex[T]) error {
			return a.zoom(d.xr, d.low, d.high, d.rate, d.include, o, d.scratch())
		})},
		{"ZoomFftU", "zoom_fft", 32, false, unc(func(a *impl[T], d *data[T], o []czt.Complex[T], v []czt.Variance[T]) error {
			return a.zoomU(d.xr, []T{T(0.01)}, d.low, d.high, d.rate, d.include, o, v, d.scratch())
		})},
		{"BandFrequencies", "band_frequencies", 4, true, func(a *impl[T], d *data[T]) ([]float64, error) {
			out := make([]T, d.m)
			err := a.band(d.low, d.high, d.include, out)
			return cvtBack(out), err
		}},
	}
}

func cvtBack[T czt.Float](v []T) []float64 {
	out := make([]float64, len(v))
	for i, f := range v {
		out[i] = float64(f)
	}
	return out
}

// parse gives the arguments of a row of a fixture function.
func parse[T czt.Float](fn string, r fixtureRow) *data[T] {
	d := &data[T]{}
	a := r.args
	switch fn {
	case "czt":
		d.start, d.step, d.m, d.x = T(num(a[0])), T(num(a[1])), int(num(a[2])), pairs[T](a[3])
	case "czt_spiral":
		d.a, d.w = czt.NewComplex(T(num(a[0])), T(num(a[1]))), czt.NewComplex(T(num(a[2])), T(num(a[3])))
		d.m, d.x = int(num(a[4])), pairs[T](a[5])
	case "zoom_fft":
		d.low, d.high, d.rate, d.m = T(num(a[0])), T(num(a[1])), T(num(a[2])), int(num(a[3]))
		d.include, d.x = a[4] == "1", pairs[T](a[5])
	case "band_frequencies":
		d.low, d.high, d.m, d.include = T(num(a[0])), T(num(a[1])), int(num(a[2])), a[3] == "1"
	}
	d.fill()
	return d
}

// agreement runs every function on every row with both implementations.
func agreement[T czt.Float](t *testing.T, pure, cgo *impl[T]) {
	t.Helper()
	total, equal := 0, 0
	for _, o := range ops[T]() {
		rows := fixtureRows(t, o.fn)
		values, errRows := 0, 0
		for i, r := range rows {
			d := parse[T](o.fn, r)
			gotC, errC := o.run(cgo, d)
			gotG, errG := o.run(pure, d)
			where := fmt.Sprintf("%s row %d", o.name, i)
			if (errC == nil) != (errG == nil) {
				t.Errorf("%s: cgo error %v, pure Go error %v", where, errC, errG)
				continue
			}
			if errC != nil {
				errRows++
				if errorKind(errC) != errorKind(errG) {
					t.Errorf("%s: cgo error %q, pure Go error %q", where, errC, errG)
				}
				if o.exact && r.err != "" && !matchesError(errC, r.err) {
					t.Errorf("%s: cgo error %q, expected %s", where, errC, r.err)
				}
				continue
			}
			if o.exact && r.err != "" {
				t.Errorf("%s: expected error %s, got a value", where, r.err)
				continue
			}
			n, ok := compareRow(t, where, o, r, d, gotC, gotG)
			if !ok {
				continue
			}
			values++
			total += len(gotC)
			equal += n
		}
		if values == 0 {
			t.Errorf("%s: no row gave a value", o.name)
		}
		t.Logf("%s: %d rows, %d values, %d errors", o.name, len(rows), values, errRows)
	}
	t.Logf("rows with equal bits: %d of %d result numbers", equal, total)
}

// compareRow checks one value row; it gives the count of equal bits and
// false when the row fails.
func compareRow[T czt.Float](t *testing.T, where string, o op[T], r fixtureRow, d *data[T], gotC, gotG []float64) (int, bool) {
	t.Helper()
	scale, _ := strconv.ParseFloat(r.scale, 64)
	limit := o.factor * (float64(len(d.x)) + 1) * epsilon[T]() * math.Max(scale, 1)
	if len(gotC) != len(gotG) {
		t.Errorf("%s: %d values, expected %d", where, len(gotC), len(gotG))
		return 0, false
	}
	var want []float64
	if o.exact {
		want = fixtureList(r.value)
		if len(want) != len(gotG) {
			t.Errorf("%s: %d values, fixture has %d", where, len(gotG), len(want))
			return 0, false
		}
	}
	return compareValues(t, where, gotC, gotG, want, limit), true
}

// compareValues checks the two results against each other (twice the limit)
// and against the fixture values (the limit). It gives the count of equal bits.
func compareValues(t *testing.T, where string, gotC, gotG, want []float64, limit float64) int {
	t.Helper()
	equal := 0
	for k := range gotC {
		if math.Float64bits(gotC[k]) == math.Float64bits(gotG[k]) {
			equal++
		}
		if !(math.Abs(gotC[k]-gotG[k]) <= 2*limit) {
			t.Errorf("%s item %d: cgo %v, pure Go %v, limit %v", where, k, gotC[k], gotG[k], 2*limit)
		}
		if want != nil && !(math.Abs(gotC[k]-want[k]) <= limit && math.Abs(gotG[k]-want[k]) <= limit) {
			t.Errorf("%s item %d: cgo %v, pure Go %v, fixture %v, limit %v", where, k, gotC[k], gotG[k], want[k], limit)
		}
	}
	return equal
}

func TestAgreementFloat64(t *testing.T) { agreement(t, pureImpl[float64](), cgoImpl64()) }

func TestAgreementFloat32(t *testing.T) { agreement(t, pureImpl[float32](), cgoImpl32()) }

// TestScratchLenAndAmplitudePhaseAgree checks the two functions with no fixture rows.
func TestScratchLenAndAmplitudePhaseAgree(t *testing.T) {
	for _, nm := range [][2]int{{0, 0}, {1, 1}, {5, 9}, {64, 100}, {1000, 17}, {-1, 3}} {
		gl, gok := czt.ScratchLen(nm[0], nm[1])
		cl, cok := ScratchLen(nm[0], nm[1])
		if gl != cl || gok != cok {
			t.Errorf("ScratchLen%v: cgo %d %v, pure Go %d %v", nm, cl, cok, gl, gok)
		}
	}
	v := czt.NewComplex(3.0, 4.0)
	for _, variance := range []czt.Variance[float64]{{Re: 0.1, Im: 0.2, Cov: 0.05}, {Re: -1, Im: 0, Cov: 0}, {}} {
		ga, gp, gerr := czt.AmplitudePhaseU(v, variance)
		ca, cp, cerr := AmplitudePhaseU(v, variance)
		if (gerr == nil) != (cerr == nil) || (gerr != nil && errorKind(gerr) != errorKind(cerr)) {
			t.Errorf("AmplitudePhaseU %v: cgo %v, pure Go %v", variance, cerr, gerr)
		}
		if gerr == nil && (math.Abs(ga-ca) > 1e-12 || math.Abs(gp-cp) > 1e-12) {
			t.Errorf("AmplitudePhaseU %v: cgo %v %v, pure Go %v %v", variance, ca, cp, ga, gp)
		}
	}
	_, _, err := AmplitudePhaseUF32(czt.NewComplex[float32](0, 0), czt.Variance[float32]{})
	if err == nil || errorKind(err) != "invalid_input:value" {
		t.Errorf("a zero value gives %v, expected invalid input of value", err)
	}
}

// TestLayoutAndErrorTypes checks the layout the wrappers rely on and the error mapping.
func TestLayoutAndErrorTypes(t *testing.T) {
	if unsafe.Sizeof(czt.Complex[float64]{}) != 16 || unsafe.Sizeof(czt.Complex[float32]{}) != 8 ||
		unsafe.Sizeof(czt.Variance[float64]{}) != 24 || unsafe.Sizeof(czt.Variance[float32]{}) != 12 {
		t.Fatal("a Go type does not have the layout of its C type")
	}
	out := make([]czt.Complex[float64], 2)
	x := []czt.Complex[float64]{czt.NewComplex(1.0, 0.0)}
	var bad *czt.InvalidInputError
	err := Direct(x, 2.0, 0.5, out)
	if !errors.As(err, &bad) || bad.Name != "start" || !errors.Is(err, czt.ErrInvalidInput) {
		t.Errorf("invalid start gives %v", err)
	}
	var short *czt.LengthError
	if err := Direct(nil, 0.0, 0.5, out); !errors.As(err, &short) || short.Name != "x" {
		t.Errorf("empty x gives %v", err)
	}
	var se *StatusError
	err = error(&StatusError{Status: 4, Name: "x", Reason: "the pointer is null"})
	if !errors.As(err, &se) || !strings.Contains(err.Error(), "RM_CZT_STATUS_NULL_POINTER") {
		t.Errorf("null pointer status gives %v", err)
	}
}

// TestEightGoroutinesKeepTheirOwnResults calls the cgo functions from 8
// goroutines at once with valid and invalid inputs. Each call must give the
// value or the error of its own inputs.
func TestEightGoroutinesKeepTheirOwnResults(t *testing.T) {
	const goroutines, rounds = 8, 300
	var wg sync.WaitGroup
	fails := make(chan string, goroutines*rounds)
	for g := 0; g < goroutines; g++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			x := make([]czt.Complex[float64], 8+g)
			for i := range x {
				x[i] = czt.NewComplex(float64(i+g), float64(g-i))
			}
			start := float64(g) / 16
			want := make([]czt.Complex[float64], 5)
			if err := czt.Direct(x, start, 0.03125, want); err != nil {
				fails <- err.Error()
				return
			}
			for r := 0; r < rounds; r++ {
				out := make([]czt.Complex[float64], 5)
				scratch := make([]czt.Complex[float64], 4096)
				switch g % 4 {
				case 0, 1: // valid
					if err := Czt(x, start, 0.03125, out, scratch); err != nil {
						fails <- fmt.Sprintf("goroutine %d: valid call gave %v", g, err)
					}
					for k := range out {
						if math.Abs(out[k].Re-want[k].Re) > 1e-9 || math.Abs(out[k].Im-want[k].Im) > 1e-9 {
							fails <- fmt.Sprintf("goroutine %d: wrong value %v, expected %v", g, out[k], want[k])
						}
					}
				case 2: // start outside -1..1
					if got := errorKind(Czt(x, 2+float64(g), 0.5, out, scratch)); got != "invalid_input:start" {
						fails <- fmt.Sprintf("goroutine %d: got %s", g, got)
					}
				default: // empty x
					if got := errorKind(Direct(nil, 0, 0.5, out)); got != "length:x" {
						fails <- fmt.Sprintf("goroutine %d: got %s", g, got)
					}
				}
			}
		}()
	}
	wg.Wait()
	close(fails)
	for msg := range fails {
		t.Error(msg)
	}
}

// firstGood gives the arguments of the first row of czt that is not an error.
func firstGood[T czt.Float](b *testing.B) *data[T] {
	for _, r := range fixtureRows(b, "czt") {
		if r.err == "" {
			return parse[T]("czt", r)
		}
	}
	b.Fatal("no good row")
	return nil
}

func benchFrft(b *testing.B, f func(x []czt.Complex[float64], alpha float64, out, scratch []czt.Complex[float64]) error) {
	d := firstGood[float64](b)
	out, scratch := d.out(), d.scratch()
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		if err := f(d.x, d.step, out, scratch); err != nil {
			b.Fatal(err)
		}
	}
}

func benchDirect(b *testing.B, f func(x []czt.Complex[float64], start, step float64, out []czt.Complex[float64]) error) {
	d := firstGood[float64](b)
	out := d.out()
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		if err := f(d.x, d.start, d.step, out); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkFrftGo(b *testing.B)       { benchFrft(b, czt.Frft[float64]) }
func BenchmarkFrftCgo(b *testing.B)      { benchFrft(b, Frft) }
func BenchmarkCztDirectGo(b *testing.B)  { benchDirect(b, czt.Direct[float64]) }
func BenchmarkCztDirectCgo(b *testing.B) { benchDirect(b, Direct) }
