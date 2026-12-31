package czt

import (
	"math"
	"os"
	"reflect"
	"regexp"
	"sort"
	"strings"
	"testing"
)

func uncertaintyScratch(n, m int) []Complex[float64] {
	sl, _ := ScratchLen(n, m)
	return make([]Complex[float64], sl+2*n+2*m+8)
}

func TestCztUVarianceMatchesMonteCarloFreeFormula(t *testing.T) {
	// A single sample with std (3, 4): every output has variances 9 and 16.
	x := []Complex[float64]{NewComplex(1.0, 2.0)}
	std := []Complex[float64]{NewComplex(3.0, 4.0)}
	out := make([]Complex[float64], 3)
	v := make([]Variance[float64], 3)
	if err := U(x, std, 0.1, 0.2, out, v, uncertaintyScratch(1, 3)); err != nil {
		t.Fatal(err)
	}
	for k, w := range v {
		if math.Abs(w.Re-9) > 1e-12 || math.Abs(w.Im-16) > 1e-12 || math.Abs(w.Cov) > 1e-12 {
			t.Errorf("k=%d: %+v", k, w)
		}
	}
	// One shared std_dev equals a full list.
	x = rampSignal[float64](5)
	one := []Complex[float64]{NewComplex(0.5, 0.25)}
	full := make([]Complex[float64], 5)
	for i := range full {
		full[i] = one[0]
	}
	out2 := make([]Complex[float64], 4)
	v1, v2 := make([]Variance[float64], 4), make([]Variance[float64], 4)
	if err := U(x, one, 0.0, 0.3, out, v1[:3], uncertaintyScratch(5, 3)); err != nil {
		t.Fatal(err)
	}
	if err := U(x, one, 0.0, 0.3, out2, v1, uncertaintyScratch(5, 4)); err != nil {
		t.Fatal(err)
	}
	if err := U(x, full, 0.0, 0.3, out2, v2, uncertaintyScratch(5, 4)); err != nil {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(v1, v2) {
		t.Errorf("%v %v", v1, v2)
	}
}

func TestCztUErrorsKeepTheirOrder(t *testing.T) {
	x := rampSignal[float64](3)
	out := make([]Complex[float64], 2)
	v := make([]Variance[float64], 2)
	ok := []Complex[float64]{{Re: 1, Im: 1}}
	s := uncertaintyScratch(3, 2)
	asErrKind(t, U(x, make([]Complex[float64], 2), 0, 0.1, out, v, s), "length:std_dev")
	asErrKind(t, U(x, []Complex[float64]{{Re: -1}}, 0, 0.1, out, v, s), "invalid_input:std_dev")
	asErrKind(t, U(x, []Complex[float64]{{Re: math.NaN()}}, 0, 0.1, out, v, s), "invalid_input:std_dev")
	asErrKind(t, U(x, ok, 0, 0.1, out, v[:1], s), "length:variance")
	asErrKind(t, U(x, ok, 0, 0.1, out, v, s[:3]), "length:scratch")
	asErrKind(t, U(x, ok, 2, 0.1, out, v, s), "invalid_input:start")
}

func TestFrftUAndDtftBandUAndZoomFftUAgreeWithCztU(t *testing.T) {
	x := rampSignal[float64](6)
	std := make([]Complex[float64], 6)
	for i := range std {
		std[i] = NewComplex(0.1*float64(i+1), 0.05)
	}
	m := 5
	base := func() ([]Complex[float64], []Variance[float64]) {
		return make([]Complex[float64], m), make([]Variance[float64], m)
	}
	o1, v1 := base()
	if err := U(x, std, 0, 0.1, o1, v1, uncertaintyScratch(6, m)); err != nil {
		t.Fatal(err)
	}
	o2, v2 := base()
	if err := FrftU(x, std, 0.1, o2, v2, uncertaintyScratch(6, m)); err != nil {
		t.Fatal(err)
	}
	o3, v3 := base()
	if err := DtftBandU(x, std, 0.0, 0.1, o3, v3, uncertaintyScratch(6, m)); err != nil {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(v1, v2) || !reflect.DeepEqual(v1, v3) || !reflect.DeepEqual(o1, o2) {
		t.Errorf("variances differ\n%v\n%v\n%v", v1, v2, v3)
	}
	asErrKind(t, FrftU(x, std, 2, o2, v2, uncertaintyScratch(6, m)), "invalid_input:alpha")
	// Real input through ZoomFftU: low/rate = 0.25, step 0.5/8/4.
	xr := []float64{1, 2, 3, 4}
	sr := []float64{0.5}
	o4, v4 := make([]Complex[float64], 4), make([]Variance[float64], 4)
	if err := ZoomFftU(xr, sr, 2, 4, 8, false, o4, v4, uncertaintyScratch(4, 4)); err != nil {
		t.Fatal(err)
	}
	cx := []Complex[float64]{{Re: 1}, {Re: 2}, {Re: 3}, {Re: 4}}
	o5, v5 := make([]Complex[float64], 4), make([]Variance[float64], 4)
	if err := U(cx, []Complex[float64]{{Re: 0.5}}, 0.25, 0.0625, o5, v5, uncertaintyScratch(4, 4)); err != nil {
		t.Fatal(err)
	}
	for k := range v4 {
		if math.Abs(v4[k].Re-v5[k].Re) > 1e-12 || math.Abs(v4[k].Im-v5[k].Im) > 1e-12 {
			t.Errorf("k=%d %v %v", k, v4[k], v5[k])
		}
	}
	asErrKind(t, ZoomFftU(xr, sr, 2, 4, 1, false, o4, v4, uncertaintyScratch(4, 4)), "invalid_input:high")
}

func TestAmplitudePhaseURules(t *testing.T) {
	a, p, err := AmplitudePhaseU(NewComplex(3.0, 4.0), Variance[float64]{Re: 0.01, Im: 0.01})
	if err != nil || math.Abs(a-0.1) > 1e-12 || math.Abs(p-0.02) > 1e-12 {
		t.Errorf("%v %v %v", a, p, err)
	}
	good := Variance[float64]{Re: 1, Im: 1}
	asErrKind(t, errOf(AmplitudePhaseU(NewComplex(math.NaN(), 0), good)), "invalid_input:value")
	asErrKind(t, errOf(AmplitudePhaseU(NewComplex(1.0, 0), Variance[float64]{Re: -1, Im: 1})), "invalid_input:variance")
	asErrKind(t, errOf(AmplitudePhaseU(NewComplex(1.0, 0), Variance[float64]{Re: 1, Im: 1, Cov: 2})), "invalid_input:variance")
	asErrKind(t, errOf(AmplitudePhaseU(NewComplex(1.0, 0), Variance[float64]{Re: math.Inf(1), Im: 1})), "invalid_input:variance")
	asErrKind(t, errOf(AmplitudePhaseU(NewComplex(1.0, 0), good)), "invalid_input:value")
}

func errOf[T Float](_, _ T, err error) error { return err }

// rustPublicFunctions reads the function names of the pub use lines of
// ../src/lib.rs, without the types.
func rustPublicFunctions(t *testing.T) []string {
	data, err := os.ReadFile("../src/lib.rs")
	if err != nil {
		t.Fatal(err)
	}
	skip := map[string]bool{"Error": true, "Float": true, "Complex": true, "Sample": true, "Variance": true, "ExactNumber": true, "Fraction": true}
	var names []string
	for _, line := range strings.Split(string(data), "\n") {
		line = strings.TrimSpace(line)
		if !strings.HasPrefix(line, "pub use ") {
			continue
		}
		body := strings.TrimSuffix(strings.TrimPrefix(line, "pub use "), ";")
		if i := strings.LastIndex(body, "::"); i >= 0 {
			body = body[i+2:]
		}
		for _, n := range regexp.MustCompile(`[A-Za-z_][A-Za-z0-9_]*`).FindAllString(body, -1) {
			// The tool writes the `_f32` and `_ratio` forms; the Go ports do not name them.
			if !skip[n] && !strings.HasSuffix(n, "_ratio") && !strings.HasSuffix(n, "_f32") {
				names = append(names, n)
			}
		}
	}
	sort.Strings(names)
	return names
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"czt_direct":        Direct[float64],
		"czt_scratch_len":   ScratchLen,
		"czt":               Czt[float64],
		"czt_batch":         Batch[float64],
		"czt_spiral":        Spiral[float64],
		"band_frequencies":  BandFrequencies[float64],
		"zoom_fft":          ZoomFft[float64],
		"frft":              Frft[float64],
		"frft_inverse":      FrftInverse[float64],
		"dtft_band":         DtftBand[float64, Complex[float64]],
		"czt_u":             U[float64],
		"frft_u":            FrftU[float64],
		"dtft_band_u":       DtftBandU[float64, Complex[float64]],
		"zoom_fft_u":        ZoomFftU[float64],
		"amplitude_phase_u": AmplitudePhaseU[float64],
	}
	keys := make([]string, 0, len(ports))
	for k, f := range ports {
		keys = append(keys, k)
		if reflect.ValueOf(f).Kind() != reflect.Func {
			t.Errorf("%s is not a function", k)
		}
	}
	sort.Strings(keys)
	if rust := rustPublicFunctions(t); !reflect.DeepEqual(rust, keys) || len(keys) != 15 {
		t.Errorf("Rust functions %v, Go ports %v", rust, keys)
	}
}
