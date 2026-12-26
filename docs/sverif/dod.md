SVERIF definitions of done, written from the inputs only, 2026-12-26, base c7cde15b8b488f721097b3ba6da1e5a52c9752af

## Input limits

Read: PLAN.md, PROVENANCE.md, AGENTS.md, all 8 files of spec/, the `pub use` lines of src/lib.rs, the C header names (`rm_czt_*`, `RM_CZT_STATUS_*`), the signature lines of go/*.go and go/cgo/cztcgo.go, the `def`/`class` lines of python/pyrmathczt/__init__.py, and wasm/js/index.d.ts.
Not read: function bodies in src/, tests/, capi/tests/, go/*_test.go, python/*/tests/, tools/oracle/. No test was run.
SKIPPED: upstream source of scipy `scipy.signal.czt` at a pinned version. PROVENANCE.md names it (documentation only, BSD-3-Clause) but pins no version and no copy is on the machine. The only upstream name that the spec fields and PLAN.md give is `scipy.signal.czt`. No download was tried. D1.9 therefore cannot list the other public names of the upstream module. SVERIF-2 must list them if it has a copy.
PLAN.md has one scope paragraph ("Limits of the scope": no general FFT, no batches, no 2-D transform, no threads) and no list of items "not in 0.1" or "later". Where PLAN.md says "no batches" but `czt_batch` is public and in spec/czt.yaml, this is a doc finding (PLAN.md is outdated), not a code finding.
The spec files give no numeric tolerance. Routes: O = oracle (mpmath, 50 digits), S = defining sum, P = property. "Spec tolerance" below means the `scale` column of tests/fixtures/values.tsv and the roundoff words of the spec `range_note` fields. SVERIF-2 reports each tolerance that it uses. A spec without a number is itself a D7 finding.
Fresh points: SVERIF-2 draws them with `python3 -I tools/oracle/gen_fixtures.py` logic at a new seed into a folder under target/, never into tests/fixtures/.

Public Rust names (src/lib.rs): `Complex`, `czt_direct`, `Error`, `czt_scratch_len`, `czt`, `czt_batch`, `Float`, `czt_spiral`, `band_frequencies`, `zoom_fft`, `Sample`, `dtft_band`, `frft`, `frft_inverse`, `Variance`, `amplitude_phase_u`, `czt_u`, `dtft_band_u`, `frft_u`, `zoom_fft_u`.
Error variants: `InvalidInput{name,reason}`, `Length{name,expected,found}`, `Overflow{function}`, `Write` (non-exhaustive).

## D1 Scope complete

| id | statement | input | check |
|---|---|---|---|
| D1.1 | Each of these items is exported from src/lib.rs: Complex, czt_direct, Error, czt_scratch_len, czt, czt_batch, Float, czt_spiral, band_frequencies, zoom_fft, Sample, dtft_band, frft, frft_inverse, Variance, amplitude_phase_u, czt_u, dtft_band_u, frft_u, zoom_fft_u. | PLAN.md "Functions"; spec/*.yaml `functions` | `grep -n 'pub use' src/lib.rs`; yes if all 20 names appear |
| D1.2 | Every function named in the `functions` field of the 8 spec files (new, czt, czt_scratch_len, czt_batch, czt_direct, czt_spiral, band_frequencies, zoom_fft, frft, frft_inverse, dtft_band, czt_u, frft_u, dtft_band_u, zoom_fft_u, amplitude_phase_u) has a `pub fn` with the spec signature. | spec `signatures` | read of `grep -n 'pub fn\|pub const fn' src/*.rs` against the spec text; names, argument order, types and result types equal |
| D1.3 | Each generic function of the spec is generic over `Float` and works for f64 and f32 (spec `types`: f64, f32). | spec `types` | `cargo test` compile of one call per function with `f32` and `f64` in a scratch crate under target/ |
| D1.4 | `Complex::new` is a `const fn`, and `Complex` is a C-layout struct with `re` first, then `im`. | spec/complex.yaml summary, signatures | read of the struct attributes; `size_of::<Complex<f64>>() == 16` and `offset_of!(re) == 0` in a scratch test |
| D1.5 | `Float` is sealed: a downstream crate cannot implement it. | PLAN.md "Design" (sealed trait) | scratch crate that implements `Float` fails to compile |
| D1.6 | `Sample<T>` is implemented for `T` and for `Complex<T>` (real and complex samples for `dtft_band`). | spec/frft.yaml summary | scratch call of `dtft_band` with `&[f64]` and `&[Complex<f64>]` compiles |
| D1.7 | No `todo!`, `unimplemented!`, `unreachable!` stub, "not implemented" error or `status: planned` remains. | task D1 text; spec `status` | `grep -rn 'todo!\|unimplemented!' src/ capi/src wasm/src`; `grep -L 'status: implemented' spec/*.yaml`; both give no line |
| D1.8 | The crate is `no_std`, has no allocation, no `unsafe` in src/, and its only dependency is `libm`. | PLAN.md "Design"; AGENTS.md 4.3 | `grep -n 'no_std' src/lib.rs`; `grep -rn 'unsafe\|alloc::\|Vec<\|Box<' src/`; `cargo tree -p ricemath-czt --depth 1` lists only libm |
| D1.9 | Each public function of the upstream module is in scope or named in a PLAN.md list of exclusions; upstream names in neither are listed. SKIPPED here: no upstream copy; PLAN.md has no exclusion list. Known: `scipy.signal.czt` is in scope as `czt`. | PROVENANCE.md "Methods"; PLAN.md | SVERIF-2 lists the upstream public names if it has a copy, and each one outside D1.1 is a finding for SVERIF-3 or a PLAN.md gap |
| D1.10 | Each spec file has all fields: name, module, status, functions, signatures, summary, fixture, formula, range_note, citations, validation, types. | task text (spec fields) | script that loads each spec/*.yaml and tests the 12 keys; yes if none is missing |
| D1.11 | Each `fixture:` path in spec exists and each fixture function name (czt, czt_spiral, zoom_fft, band_frequencies) has rows in tests/fixtures/values.tsv. | spec `fixture`; fixture header | `cut -f1 tests/fixtures/values.tsv \| sort \| uniq -c` shows all 4 names; `fixture: none` specs (complex, frft, uncertainty) are checked in D2 by fresh points |
| D1.12 | Each module of src/ named in a spec `module` field exists: complex, direct, fast, zoom, spiral, band, uncertainty. | spec `module` | `ls src/` |
| D1.13 | The private FFT is not public: no FFT item is in the public surface of src/lib.rs. | PLAN.md "Limits of the scope" | `cargo doc` item list has no `fft`; `grep -n 'fft' src/lib.rs` has no `pub use` |
| D1.14 | Each function has an entry in docs/bibliography/functions.toml and a method section in docs/methods/. | AGENTS.md section 2 | `python3 -I tools/bibliography.py --check` exits 0; each of the 16 function names is in functions.toml |
| D1.15 | The README function list and CHANGELOG name each public function. | AGENTS.md 3.1 | `grep -c` of each function name in README.md and CHANGELOG.md is at least 1 |

## D2 Formula correct

Fresh points: at least 20 per function and type, not in tests/fixtures/, with sizes that are not powers of two and some that are, and with start/step values in -1..=1.

| id | statement | input | check |
|---|---|---|---|
| D2.1 | `czt_direct` equals out[k] = sum x[n] e^(-2 pi i n (start + k step)) at fresh points (route O), f64 and f32. | spec/czt_direct.yaml formula | fresh oracle points replayed; error within the fixture `scale` rule |
| D2.2 | `czt_direct` with start = 0 and step = 1/N equals the DFT. | spec/czt_direct.yaml formula | compare to the DFT sum of mpmath at N = 1..40 |
| D2.3 | `czt` equals `czt_direct` for random input, lengths 1 to 200, and equals the oracle at fresh points (route O). | spec/czt.yaml formula | fresh oracle points; max error / scale reported |
| D2.4 | `czt` with m not equal to n, with m < n and with m > n, is right. | spec/czt.yaml formula | fresh points with (n,m) in {(5,17),(17,5),(64,64),(65,64),(1,1),(1,9),(9,1)} |
| D2.5 | `czt` keeps the phase at large n: n = 4096 and n = 65536 with step near 1 give correct phase (the chirp phase is reduced modulo 2 in fixed point). | spec/czt.yaml range_note | oracle at n = 4096 and n = 65536 for one start/step; relative error stated |
| D2.6 | `czt_scratch_len(n, m)` = 2 * next_power_of_two(n + m - 1); `None` when n = 0, m = 0 or on overflow. | spec/czt.yaml formula | table n,m in 1..64 against the formula; `czt_scratch_len(0,5)`, `(5,0)`, `(usize::MAX,2)` are `None` |
| D2.7 | `czt_batch` row r has exactly the bits of `czt` on row r. | spec/czt.yaml formula | fresh data, `to_bits` equality for each row, f64 and f32 |
| D2.8 | `czt_spiral` equals sum x[n] a^(-n) w^(kn) at fresh complex a, w (route O), with |w| = 1, |w| < 1 and |w| > 1. | spec/czt_spiral.yaml formula | fresh oracle points |
| D2.9 | `czt_spiral` with a = e^(2 pi i start) and w = e^(-2 pi i step)... gives the same values as `czt` within the stated tolerance. The sign convention is fixed by the spec formula z_k = a w^(-k) and the sum x[n] z_k^(-n); SVERIF-2 states the mapping it derived from the spec. | spec/czt_spiral.yaml summary, formula | compare at 20 points |
| D2.10 | `band_frequencies` gives out[k] = low + (high - low) k / d with d = m - 1 if include_high else m, and the last value is exactly `high` when include_high and m > 1. | spec/band_frequencies.yaml formula | fresh points; `out[m-1].to_bits() == high.to_bits()` |
| D2.11 | `band_frequencies` with m = 1 and include_high = true uses d = 1 (d at least 1) and gives `low`. | spec/band_frequencies.yaml formula | call with m = 1 |
| D2.12 | `zoom_fft` equals sum x[n] exp(-2 pi i n f[k] / rate) with f from `band_frequencies` (route O). | spec/zoom_fft.yaml formula | fresh oracle points, both include_high values |
| D2.13 | `zoom_fft` over 0..rate with include_high = false and m = len(x) equals the real DFT. | spec/zoom_fft.yaml formula | fresh points |
| D2.14 | `frft` equals sum x[j] exp(-2 pi i j k alpha), the same as `czt` with start 0 and step alpha. | spec/frft.yaml formula | fresh oracle points; bit equality with `czt` as the spec says "that is czt" |
| D2.15 | `frft_inverse` equals `czt` with step -1/n, times 1/n, and `frft_inverse(frft(x))` with alpha = 1/n returns x. | spec/frft.yaml formula | fresh data, round trip max error stated |
| D2.16 | `dtft_band` equals sum x[j] exp(-2 pi i j (start + k step)) for real and for complex samples. | spec/frft.yaml formula | fresh oracle points, both `Sample` types |
| D2.17 | `czt_u`, `frft_u`, `dtft_band_u`, `zoom_fft_u` return values with the bits of `czt`, `frft`, `dtft_band`, `zoom_fft`. | spec/uncertainty.yaml formula | `to_bits` equality at fresh data |
| D2.18 | The variances of the four `_u` functions equal the exact sum over n of sigma^2 times the squared kernel, per component, for independent components. | spec/uncertainty.yaml formula | oracle sum at fresh points; also one `std_dev` per sample and one for all |
| D2.19 | `amplitude_phase_u` equals the first-order result: amplitude uncertainty and phase uncertainty (radians) from the first derivatives. | spec/uncertainty.yaml formula | oracle derivative formula at fresh points; Monte Carlo with fixed seed agrees within 3 sigma of its own error |
| D2.20 | `amplitude_phase_u` fails when |value|^2 is not greater than the total component variance, and succeeds when it is greater. | spec/uncertainty.yaml range_note | points on both sides of the border |
| D2.21 | The fast results for f32 are not worse than the f32 tolerance of the fixture `scale` rule for the same fresh points. | spec `types`; D45 text | f32 replay of fresh points |

## D3 Edges

| id | statement | input | check |
|---|---|---|---|
| D3.1 | Each of these functions returns `InvalidInput` for NaN and for +/-infinity in each float input (start, step, alpha, low, high, rate, a, w parts, x parts): czt_direct, czt, czt_batch, czt_spiral, band_frequencies, zoom_fft, frft, dtft_band, and the 4 `_u` functions. | spec `range_note` (finite) | one call per function and input, f64 and f32; error variant and `name` printed |
| D3.2 | `start` and `step` outside -1..=1 give `InvalidInput`; exactly -1 and 1 are accepted; the next float beyond is rejected. | spec/czt.yaml, czt_direct.yaml range_note | calls at -1, 1, nextafter(1), nextafter(-1) |
| D3.3 | Empty `x` gives an error for czt_direct, czt, zoom_fft; the rule for each other function is stated in its doc comment and followed. | spec range_note ("x is not empty") | calls with `x = []` |
| D3.4 | An empty `out` does nothing and returns `Ok` for band_frequencies; its behavior for each other function follows the doc comment. | spec/band_frequencies.yaml range_note; extensions spec | calls with empty `out` |
| D3.5 | After any error, `out` is unchanged (compare to a sentinel pattern), for each function. | spec range_note ("out is unchanged on error"); PLAN.md "Design" | fill `out` with a sentinel, force each error, compare bits |
| D3.6 | `scratch` that is one item too short gives `Length` with `expected` equal to the stated minimum and `found` the real length, for czt, czt_batch (czt_scratch_len + n + m), czt_spiral (out.len()), zoom_fft, frft, dtft_band (x.len() + czt_scratch_len), and `_u` functions (n + m + czt_scratch_len). | spec range_note | calls with `scratch.len() = need - 1` and `need` |
| D3.7 | `czt_spiral` rejects a = 0, w = 0 and non-finite a or w with `InvalidInput`. | spec/czt_spiral.yaml range_note | calls |
| D3.8 | `czt_spiral` reports `Overflow` (not inf output, not panic) when |w|^(kn) leaves the range, in f64 and f32. | spec/czt_spiral.yaml range_note | w = 1e3 + 0i with n = 200 for f64; w = 10 + 0i with n = 50 for f32 |
| D3.9 | `czt_spiral` with |w| < 1 and large k n (underflow to 0 or to subnormal) does not give NaN. | spec/czt_spiral.yaml range_note | calls; no NaN in output |
| D3.10 | `zoom_fft` rejects low < 0, low >= high, high > rate, rate <= 0, and accepts low = 0 and high = rate. | spec/zoom_fft.yaml range_note | boundary calls |
| D3.11 | `band_frequencies` rejects low < 0 and low >= high and accepts low = 0; `out` is unchanged on error. | spec/band_frequencies.yaml range_note | boundary calls |
| D3.12 | `frft` rejects alpha outside -1..=1; `frft_inverse` rejects `out.len() != x.len()` with `Length`. | spec/frft.yaml range_note | boundary calls |
| D3.13 | `czt_batch` rejects x.len() not a multiple of n, n = 0 and an `out` of the wrong size. | spec/czt.yaml signatures | calls; error names the argument |
| D3.14 | `_u` functions reject negative or non-finite `std_dev`, and a `std_dev` length that is neither 1 nor the sample count; the error names `std_dev`. | spec/uncertainty.yaml range_note | calls with -0.0 (accepted: it is not negative), -1, NaN, inf, length 2 |
| D3.15 | `_u` functions with all-zero `std_dev` give zero variances. | spec/uncertainty.yaml formula | call |
| D3.16 | The largest finite input values (`f64::MAX`, `f32::MAX`) in x give `Overflow` where the sum cannot fit, or a finite exact result; never inf or NaN output with `Ok`. | PLAN.md "Design" (overflow error) | calls with x = [MAX, MAX] for each type and function |
| D3.17 | Subnormal values in x, start, step, a, w are accepted and give a finite result that matches the oracle. | task D3 text | fresh oracle at 5e-324 and 1e-45 |
| D3.18 | x = 0 everywhere gives out = 0 exactly (no NaN) for every function. | spec formulas (linear) | calls |
| D3.19 | An f32 input where f64 is fine: x of 1e30 and n = 1000 gives `Overflow` in f32 and a result in f64; the error is `Overflow` and not wrong numbers. | task D3 text; PLAN.md "Design" | calls in both types |
| D3.20 | Each `Error` variant is reachable by a public call: `InvalidInput` (NaN start), `Length` (short scratch), `Overflow` (D3.8). `Write` is reachable by a public call or the doc says it is only for `Display`. | src/lib.rs `pub use Error`; PLAN.md "Design" | one call each; for `Write` read the doc comment and `grep -rn 'Error::Write' src/` |
| D3.21 | `Display` of each variant names the argument and the rule (InvalidInput), the expected and found length (Length) and the function (Overflow). | PLAN.md "Design" | format each variant into a stack buffer and read |
| D3.22 | Regime change at the Bluestein size: results are right for n + m - 1 just below, equal to and just above a power of two (n + m - 1 in 15, 16, 17, 31, 32, 33, 1023, 1024, 1025). | spec/czt.yaml formula (power-of-two FFT) | oracle at each size |
| D3.23 | n = 1 and m = 1 give out[0] = x[0] for any start and step. | spec/czt.yaml formula | calls |
| D3.24 | No function panics for any input in the table above (no `unwrap`, no index out of range, no overflow of integer arithmetic in sizes such as n * m with huge lengths). | PLAN.md "Design" | `cargo test` of a scratch fuzz loop with 1e5 random argument tuples under `catch_unwind` counting 0 panics; `grep -rn 'unwrap\|expect(\|panic!\|\[' ` is a read, not a proof |

## D4 Properties

| id | statement | input | check |
|---|---|---|---|
| D4.1 | Linearity: czt(a x + b y) = a czt(x) + b czt(y) within roundoff, for czt, czt_direct, czt_spiral, zoom_fft, frft, dtft_band. | spec formulas (sums linear in x) | random pairs; error / scale reported |
| D4.2 | Parseval for the DFT case: with start 0, step 1/n, m = n: sum |out|^2 = n sum |x|^2. | spec/czt_direct.yaml (DFT case) | random x, relative error stated |
| D4.3 | Impulse: x = delta at index j gives out[k] = e^(-2 pi i j (start + k step)), unit modulus. | spec formula | calls at j in {0, 1, n-1} |
| D4.4 | Shift: shifting x by one sample multiplies out[k] by e^(-2 pi i (start + k step)). | spec formula | random x |
| D4.5 | Conjugate symmetry: for real x, czt(start, step)[k] = conj(czt(-start, -step)[k]). | spec formula | random real x |
| D4.6 | Periodicity: start and start + 1 give the same output (for start in -1..0, so that start + 1 is allowed). | spec formula (e^(-2 pi i n 1) = 1) | random x; error stated |
| D4.7 | Output k of `czt` at (start, step, m) equals output 0 of `czt` at (start + k step, step, 1). | spec formula | random x |
| D4.8 | Concatenation: two `zoom_fft` calls on adjacent bands equal the one call on the union when the grids are the same. | spec/zoom_fft.yaml formula | grid with a step equal on both |
| D4.9 | `band_frequencies` is strictly increasing, in [low, high], and its step is constant within the roundoff of low + (high-low) k / d. | spec/band_frequencies.yaml formula | random low, high, m; check `out[k+1] > out[k]` |
| D4.10 | `band_frequencies` with include_high = false never reaches `high`. | spec/band_frequencies.yaml formula | random points |
| D4.11 | Round trip: `frft_inverse(frft(x, 1/n)) = x` for n = 1..64 and for n not a power of two. | spec/frft.yaml formula | max error stated, f64 and f32 |
| D4.12 | Round trip: czt with (0, 1/n) then czt with (0, -1/n) times 1/n returns x. | spec/czt_direct.yaml (DFT case) | random x |
| D4.13 | Unit-circle `czt_spiral` (|a| = |w| = 1) equals `czt` at the matching frequencies. | spec/czt_spiral.yaml formula | fresh points |
| D4.14 | Uncertainty is nonnegative and monotone: variances are >= 0; scaling `std_dev` by c scales variances by c^2 (exactly, up to rounding). | spec/uncertainty.yaml formula | random data |
| D4.15 | Uncertainty is additive: variance from `std_dev` s equals the sum of variances from single-sample impulses of s (independence). | spec/uncertainty.yaml formula | per-sample decomposition |
| D4.16 | A broadcast `std_dev` (one item) equals the same value repeated n times, with the same bits. | spec/uncertainty.yaml range_note | `to_bits` equality |
| D4.17 | Amplitude uncertainty of `amplitude_phase_u` is >= 0 and phase uncertainty is >= 0; both go to 0 as variance goes to 0. | spec/uncertainty.yaml formula | variance = 1e-30 .. 0 |
| D4.18 | For a pure real-axis value (im = 0) with equal variances, the phase uncertainty is about sqrt(var_im) / |re| (first order). | spec/uncertainty.yaml formula | fresh point; compare to the derivative formula |
| D4.19 | Determinism: the same input gives the same bits in two calls and with a dirty (non-zero) `scratch`. | PLAN.md "Design" (bit-identical) | two calls with scratch filled with 1.0 and with NaN; `to_bits` equality |
| D4.20 | Zero-padding monotone closure: `czt` of x with extra zero samples at the end equals the `czt` of x (same start, step). | spec formula | random x |

## D5 Bindings agree

Surfaces on the base: C (capi/), wasm (wasm/), Go pure (go/), Go cgo (go/cgo/), Python ctypes (python/pyrmathczt/). A surface or function that an open binding row will add is not a finding. pyo3 and SIMD were not seen on the base by these inputs.

| id | statement | input | check |
|---|---|---|---|
| D5.1 | C header capi/include/ricemath_czt.h exposes each f64 function: rm_czt_czt_direct, rm_czt_czt, rm_czt_czt_batch, rm_czt_czt_spiral, rm_czt_band_frequencies, rm_czt_zoom_fft, rm_czt_frft, rm_czt_frft_inverse, rm_czt_dtft_band, rm_czt_dtft_band_real, rm_czt_czt_u, rm_czt_frft_u, rm_czt_dtft_band_u, rm_czt_dtft_band_real_u, rm_czt_zoom_fft_u, rm_czt_amplitude_phase_u, plus rm_czt_czt_scratch_len. | D1.2 list; header | `python3 -I tools/check_language_functions.py`; `grep -c` of each name |
| D5.2 | The header has an `_f32` twin of each f64 function above except `rm_czt_czt_scratch_len` (type free): 16 twins. | spec `types` f64, f32 | `grep -o 'rm_czt_[a-z0-9_]*_f32' capi/include/ricemath_czt.h \| sort -u \| wc -l` equals 16 |
| D5.3 | The C status codes map the Rust errors: OK = 0, INVALID_INPUT, LENGTH, OVERFLOW, NULL_POINTER, INTERNAL; `Error::InvalidInput` -> INVALID_INPUT, `Length` -> LENGTH, `Overflow` -> OVERFLOW, `Write` -> INTERNAL. | header `RM_CZT_STATUS_*` | one failing call per code in a C program; `rm_czt_status_message` gives a text; `rm_czt_detail` gives name and reason |
| D5.4 | A null pointer for a non-empty buffer gives `RM_CZT_STATUS_NULL_POINTER` and never a crash, for each C function. | header; D3.24 | C program with each pointer null |
| D5.5 | The C library replays all rows of tests/fixtures/values.tsv for f64 and f32 within the route tolerance (the same as D5 Rust). | PLAN.md "Rows" 4; fixture | the capi test target; fresh points in addition |
| D5.6 | C results equal the Rust results bit for bit at 20 fresh points per function. | PLAN.md "Design" (bit-identical) | C program and Rust program print `to_bits`; diff |
| D5.7 | wasm (wasm/js/index.d.ts, class `CztApi`) exposes complex, cztDirect, czt, cztU, frft, frftU, frftInverse, dtftBand, dtftBandU, cztBatch, amplitudePhaseU, cztScratchLen, cztSpiral, zoomFft, zoomFftU, bandFrequencies. | D1.2 list | `grep -n '^  [a-zA-Z]*(' wasm/js/index.d.ts`; each of the 16 names present, or the gap is a finding |
| D5.8 | wasm maps each error to a `CztError` with kind, name and reason; `cztScratchLen` returns `null` for the `None` cases. | wasm/js/index.d.ts `CztError`; D2.6 | node script: one failing call per variant; D2.6 table |
| D5.9 | wasm supports f32 and f64 (`Float32Array` and `Float64Array` results) and replays the fixtures within tolerance for both. | index.d.ts types | node script over tests/fixtures/values.tsv |
| D5.10 | Go pure (go/): Czt, Direct, Batch, ScratchLen, Spiral, BandFrequencies, ZoomFft, Frft, FrftInverse, DtftBand, U, FrftU, DtftBandU, ZoomFftU, AmplitudePhaseU and NewComplex exist, are generic over `Float`, and work for float32 and float64. | `grep -n '^func [A-Z]' go/*.go` | `cd go && go vet ./... && go doc -all .` lists all 16 |
| D5.11 | Go pure returns errors as `error` values for each variant (invalid input, length, overflow), with `errors.Is` or `errors.As` access to the kind and name. | go/errors.go | read of `go doc` for errors.go; one failing call each |
| D5.12 | Go pure replays the fixtures and agrees with Rust bit for bit where the C library does (no FMA: `T(x*y) + z`). | AGENTS.md section 9 | `go test ./...` replay result; bit diff at 20 fresh points |
| D5.13 | Go cgo (go/cgo/): Direct, Czt, Batch, ScratchLen, Spiral, BandFrequencies, ZoomFft, Frft, FrftInverse, DtftBand, DtftBandReal, U, FrftU, DtftBandU, DtftBandRealU, ZoomFftU, AmplitudePhaseU each exist, with an `F32` twin; `StatusError` carries the C status. | `grep -n '^func' go/cgo/cztcgo.go` | list against D5.1 and D5.2 |
| D5.14 | Go cgo and Go pure return the same bits for the same input. | D5.6 | 20 fresh points, bit diff |
| D5.15 | Python ctypes (python/pyrmathczt/): czt_scratch_len, czt_direct, czt, czt_spiral, band_frequencies, zoom_fft, czt_u, frft, frft_inverse, frft_u, czt_batch, dtft_band, dtft_band_u, zoom_fft_u, amplitude_phase_u are in `__all__` and callable, with `precision=32` and `precision=64`. | `grep -n '^def ' python/pyrmathczt/__init__.py` | `python3 -I -c 'import pyrmathczt'` with the library path; `__all__` against the list |
| D5.16 | Python maps errors: `CztInvalidInputError` (ValueError), `CztLengthError` (ValueError), `CztOverflowError` (OverflowError), `CztInternalError` (ValueError); each has `kind`, `name`, `reason`. Null pointer maps to `CztInternalError`. | python/pyrmathczt/__init__.py classes | one failing call per class |
| D5.17 | `czt_scratch_len` in Python returns `None` for the `None` cases of D2.6. | D2.6 | calls |
| D5.18 | Python replays the fixtures and agrees with C within the route tolerance (bits for f64). | fixture | script over values.tsv; 20 fresh points |
| D5.19 | `python3 -I tools/check_language_functions.py` exits 0, so the other language folders (perl, matlab, excel, excel-xll, cobol, ada, java, csharp, r, fortran) agree with the header, or each exception is in docs/language-coverage.md with a reason. These folders are not in the D5 bar of this row; only this script is run. | AGENTS.md 4.12 | exit code |
| D5.20 | Every binding returns the same error kind for the same bad input (NaN start, short scratch, overflow spiral). | D3.1, D3.6, D3.8 | table of 5 surfaces by 3 inputs |

## D6 Docs

The f32 rule (owner decision D45): formulas with published f64 coefficients compute in f64 and round once; general algorithms and types use the caller's number type; the doc of each function says which. Whether a function uses a published f64 coefficient is not known from these inputs; SVERIF-2 reads the doc comments for it.

| id | statement | input | check |
|---|---|---|---|
| D6.1 | Each public function (16 functions plus `Complex::new`) has a doc comment with its rule, its errors and a tested example. | AGENTS.md 4.2 | `cargo test --doc` passes; each doc has a `# Errors` text and an example block; count of examples >= 17 |
| D6.2 | Each doc comment states units (cycles per sample for `start`, `step`, `dtft_band`; same unit as `rate` for `zoom_fft` bands; radians for phase uncertainty; squared sample units for variance). | spec range_note; spec/uncertainty.yaml | read each doc for the unit words |
| D6.3 | Each doc comment states the valid range (the spec `range_note` of the same function). | spec range_note | text compare by read |
| D6.4 | Each doc comment names its citation (source and locator) as the spec `citations` field does. | spec `citations` | read; D6.5 notes the gap |
| D6.5 | Spec `citations` with `locator: "missing"` and `read: none` are listed as a finding: no source was read for the formulas (PROVENANCE.md says "as recalled"). Zero such entries is the bar for grade A. | spec/*.yaml citations; AGENTS.md 1.1 | `grep -c 'locator: "missing"' spec/*.yaml` |
| D6.6 | Each doc comment states the f32 rule: the function computes in the caller's type, or in f64 with one rounding, and says which. | D45 text | read each doc for "f32" or "f64" |
| D6.7 | The doc of each error-returning function says that `out` is unchanged on error when that is true (checked in D3.5). | PLAN.md "Design" | read; D3.5 result |
| D6.8 | The doc of each function that needs `scratch` states the size (`czt_scratch_len` or the formula of D3.6). | spec range_note | read |
| D6.9 | PLAN.md, README.md and the spec files agree on the function list; outdated sentences (for example "no batches" with a public `czt_batch`) are listed as doc findings. | PLAN.md "Limits of the scope"; spec/czt.yaml | read |
| D6.10 | Documents name no build machine, no development branch, no person other than the copyright holder and cited authors, and no absolute machine path. | AGENTS.md 1.4 | grep for the user-home path prefixes of Linux and macOS in .md, .rs and .yaml files gives no line |
| D6.11 | Each binding has a README or doc that lists its functions and its error mapping (docs/c-api.md, wasm/js/README.md, go/README.md, python/README.md). | D5 | `ls`; `grep -c` of each function name |
| D6.12 | Each doc example of the bindings compiles or runs in the binding's tests. | D5 | `go test` examples; node check of README sample; python doctest if present |

## D7 Tests mean what they say

| id | statement | input | check |
|---|---|---|---|
| D7.1 | Each value in tests/fixtures/values.tsv is made by tools/oracle/gen_fixtures.py and no value was typed by hand: the file header names the generator and mpmath 1.3.0 at 50 digits; MANIFEST matches. | AGENTS.md section 2; PLAN.md "Fixtures" | `sha256sum` against tests/fixtures/MANIFEST; the gate check passes; SVERIF-2 reads the generator only after D1 to D6 are graded |
| D7.2 | The generator does not call the crate (no `ricemath`, no `cargo` in tools/oracle/). | AGENTS.md 2.3 | `grep -n 'ricemath\|cargo\|subprocess' tools/oracle/gen_fixtures.py` gives no line |
| D7.3 | No test tolerance is wider than the fixture `scale` rule or the spec allows; each tolerance in tests/ is listed with its source. | spec range_note; fixture `scale` | `grep -rn 'tol\|eps\|1e-' tests/ capi/tests go/*_test.go python/*/tests` listed; each compared to the spec; one wider than the spec is a finding |
| D7.4 | No test is ignored without a reason: `#[ignore` has a reason string; `t.Skip`, `pytest.mark.skip` and `xfail` have a reason. | task D7 text | `grep -rn '#\[ignore\|t.Skip\|pytest.mark.skip\|xfail' tests/ capi go python wasm` |
| D7.5 | Every spec `validation[].test` path names a test that exists. | spec `validation` | script: for each `file::name`, `grep -n "fn name" file` finds it |
| D7.6 | Each of the 16 functions has at least one test that runs it on f32 and on f64. | spec `types` | `cargo test -- --list`; names map to functions |
| D7.7 | Mutation check: a one-line change in each formula (sign of the exponent, an off-by-one in d, a swapped start/step) makes at least one test fail. | task D7 text | `cargo mutants -f src/direct.rs -f src/zoom.rs` if the tool exists; otherwise SKIPPED and a manual sample of 5 edits |
| D7.8 | Tests run in under 1 minute each and `tools/gate.sh` needs no network. | standing rules; AGENTS.md 4.4 | `time cargo test --release` per test binary |
| D7.9 | The 4 fixture functions (czt, czt_spiral, zoom_fft, band_frequencies) cover the edges D3.2, D3.10 and D3.22 or a test covers them; the three functions without fixtures (frft family, uncertainty) have an oracle or defining-sum test (routes S and P in the spec). | fixture counts: czt 32, czt_spiral 18, zoom_fft 24, band_frequencies 24 rows | list the covered edges by reading fixture args |
| D7.10 | No test compares the crate to the crate as its only reference, except where the spec names route S (defining sum by `czt_direct`) and D2.3 shows that `czt_direct` itself matches the oracle. | spec `validation` routes | read of each test's reference |
| D7.11 | The gate: `tools/gate.sh` exits 0 and the last line is `GATE GREEN`, with run-local TMPDIR and XDG_CACHE_HOME. | task text | `mkdir -p target/sverif-tmp target/sverif-cache && TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh \| tail -1` |
