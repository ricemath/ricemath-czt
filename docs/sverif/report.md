# SVERIF report: ricemath-czt release 0.1

Grade: **B**. Base commit: 60e0fc0801c34c582f103e17b408fa7eebcd610a. Date: 2026-12-26.

This recheck ran after the merged fix rows. No implementation file was edited.
The starting checkout already differed from the task base in PLAN.md and
docs/bibliography/README.md. Those inherited edits were kept.

The test evidence audit below supersedes the old D2 row counts and D7.3,
D7.7, D7.8, D7.10 and D7.11 entries. Other findings keep their original scope.

## Method (initial recheck)

- `python3 -I tools/sverif/fresh_points.py --upstream-src <installed scipy directory>` regenerated the oracle file. It uses mpmath 1.3.0 at 50 digits and SciPy 1.16.3. No source text from SciPy was read.
- The regenerated file has 42 rows, including 12 SciPy comparison rows. The D2 target of at least 20 fresh points per function and type is not met (F6).
- Each input is dyadic and exact in f32 and f64. The generator excludes fixture inputs.
- `cargo test --offline --test sverif` passed: 57 passed, 0 failed, 0 ignored (0.61 s after regeneration). F1, F2 and F3 were already enabled.
- `cargo test --offline -p ricemath-czt-capi` passed: contract 5, extensions 9, fixtures 8, package_workflow 5. No test was ignored.
- `python3 -I tools/bibliography.py --check` -> `bibliography register ok` (exit 0).
- `python3 -I tools/check_language_functions.py` -> exit 0. The lower counts have explicit exceptions in docs/language-coverage.md.
- Grades apply to the original findings. A passing subset does not prove a broader statement. Partial checks remain SKIPPED with the remaining scope named.

## Statements of docs/sverif/dod.md

Words: yes = checked and holds; no = checked and fails; SKIPPED = not checked in this run (see finding F6).

| id | result | evidence |
|---|---|---|
| D1.1 | yes | src/lib.rs lines 18-28 export the 20 names; tests/sverif.rs imports 18 of them and compiles |
| D1.2 | yes | the 16 spec functions are `pub use` in src/lib.rs (`Complex::new` is the 16th) |
| D1.3 | yes | the 57-test SVERIF suite and the C extension tests compile and run the generic transforms for f32 and f64; see also D7.6 |
| D1.4 | yes | scratch rustc program passed: const Complex::new, size_of::<Complex<f64>>() = 16, offsets re = 0 and im = 8 |
| D1.5 | yes | scratch downstream rustc program implemented every public Float requirement; compilation failed with the private::Sealed bound |
| D1.6 | yes | fresh_points_dtft_band and dtft_band_complex_samples_match_the_defining_sum pass; real and complex Sample inputs compile |
| D1.7 | yes | `grep -rnE 'todo!\|unimplemented!\|panic!' src/` -> no line; `grep -L 'status: implemented' spec/*.yaml` -> no file |
| D1.8 | yes | src/lib.rs has no_std; source scan finds no unsafe, alloc::, Vec< or Box< in src/; cargo tree --offline -p ricemath-czt lists only libm v0.2.16 |
| D1.9 | SKIPPED | The permitted surface is SciPy czt documentation only. No upstream source or pinned documentation copy is present in docs/sources/. Public upstream names and exclusions remain unverified; see the documentation recheck below. PLAN.md is fixed. |
| D1.10 | yes | standard-library key scan of all eight spec/*.yaml files found all 12 required fields |
| D1.11 | yes | `cut -f1 tests/fixtures/values.tsv` has band_frequencies 24, czt 32, czt_spiral 18, zoom_fft 24 |
| D1.12 | yes | src/ holds band, complex, direct, error, fast, fft, float, spiral, uncertainty, zoom |
| D1.13 | yes | src/lib.rs has `mod fft;` and no `pub use` of it |
| D1.14 | yes | python3 -I tools/bibliography.py --check -> bibliography register ok, exit 0 |
| D1.15 | yes | standard-library substring scan found all 16 spec function names in both README.md and CHANGELOG.md |
| D2.1 | yes | tests/sverif.rs::fresh_points_czt_direct (6 rows of czt_direct from tools/sverif/fresh_points.py, f64 and f32) |
| D2.2 | yes | direct_dft_case_n_1_to_40 (N = 1..40 against the defining sum) |
| D2.3 | yes | tests/sverif.rs::fresh_points_czt (f64, f32, 6 points) and bluestein_size_boundaries_match_the_direct_sum |
| D2.4 | yes | fresh_points_czt_direct_rows_through_czt and czt_unequal_and_large_shapes_match_the_defining_sum: (5,17), (17,5), (64,64), (65,64), (1,1), (1,9), (9,1) |
| D2.5 | yes | tests/sverif.rs::large_phase_matches_fresh_oracle: mpmath sparse impulses at n = 4096 and 65536, positive and negative steps within 2^-20 of 1 in magnitude, f64 and f32; fixture tolerance |
| D2.6 | yes | tests/sverif.rs::scratch_len_table (n, m in 1..=64, and the None cases) |
| D2.7 | yes | batch_rows_have_the_bits_of_czt_f64_and_f32 |
| D2.8 | yes | tests/sverif.rs::fresh_points_czt_spiral: 6 points with abs(w) = 1, < 1 and > 1, f64 and f32 |
| D2.9 | yes | unit_circle_spiral_equals_czt passes; regenerated czt and czt_spiral upstream columns are checked by fresh_points_agree_with_upstream_when_present |
| D2.10 | yes | tests/sverif.rs::fresh_points_band_frequencies and band_frequencies_single_point_and_grid (`to_bits` of the last value) |
| D2.11 | yes | band_frequencies_single_point_and_grid |
| D2.12 | yes | fresh_points_zoom_fft, both include_high values |
| D2.13 | yes | fresh_points_zoom_fft row 0..16, rate 16, m = n = 16, include_high false |
| D2.14 | yes | fresh_points_frft and frft_is_czt_and_round_trips (bits of the real part equal to czt, n = 1..64) |
| D2.15 | yes | frft_inverse_equals_czt_and_round_trips (f64 and f32, n = 4, 7, 16, 33) |
| D2.16 | yes | dtft_band_complex_samples_match_the_defining_sum; real samples in fresh_points_dtft_band |
| D2.17 | yes | u_functions_have_the_bits_of_the_plain_ones_and_the_oracle_variances (four `_u` functions, `to_bits`) |
| D2.18 | yes | fresh_points_czt_u_variances (f64, f32) and u_functions_have_the_bits_of_the_plain_ones_and_the_oracle_variances; per-sample and one std_dev |
| D2.19 | yes | amplitude_phase_first_order_and_limit (derivative formula and Monte Carlo, 40000 draws, fixed seed) |
| D2.20 | yes | tests/sverif.rs::amplitude_phase_border: value 3+4i, variance total 2 gives Ok; 25 and 60 give an error |
| D2.21 | yes | the replay tests run f32 with the same tolerance rule |
| D3.1 | yes | non_finite_inputs_of_direct_batch_and_u_functions: czt_direct, czt_batch and the four `_u` functions, f64 and f32, each float input; czt, czt_spiral, zoom_fft, frft, band_frequencies, dtft_band in the earlier tests |
| D3.2 | yes | czt_range_ends_of_start_and_step: -1 and 1 accepted, the next float beyond rejected, f64 and f32 |
| D3.3 | yes | empty_x_is_an_error |
| D3.4 | yes | tests/sverif.rs::every_transform_checks_empty_output_before_returning: all 13 slice-output APIs, with real and complex band cases, f64 and f32; zero scratch, valid inputs, empty inputs, nonfinite parameters and samples |
| D3.5 | yes | non_finite_inputs_of_direct_batch_and_u_functions compares out and variance with a sentinel for czt_batch and the `_u` functions; dtft_band was not compared |
| D3.6 | yes | short_scratch_of_batch_and_u_functions: Length with expected = need and found = need - 1 for czt_batch and the four `_u` functions; need itself is Ok |
| D3.7 | yes | spiral_rejects_zero_and_reports_overflow |
| D3.8 | yes | same test: w = 1e3 with n = 200 (f64) and w = 10 with n = 50 (f32) give Overflow |
| D3.9 | yes | spiral_underflow_gives_no_nan |
| D3.10 | yes | zoom_band_boundaries |
| D3.11 | yes | zoom_band_boundaries |
| D3.12 | yes | frft_is_czt_and_round_trips (Length for a short out); out_is_unchanged_after_an_error (alpha 2.0) |
| D3.13 | yes | batch_shape_errors_name_the_argument (names x, n, out) |
| D3.14 | yes | std_dev_rules_of_the_four_u_functions: -1, NaN, inf, length 2 name std_dev; -0.0 is accepted |
| D3.15 | yes | std_dev_rules_of_the_four_u_functions (all four give zero variances) |
| D3.16 | yes | F1-F3 closed: f1_czt_f32_sum_out_of_range_is_overflow, f2_czt_max_samples_overflow and f3_czt_direct_max_samples_overflow all pass, without ignore |
| D3.17 | yes | subnormal_inputs_give_a_finite_result_that_matches_the_sum: czt_direct and czt at 5e-324 (f64) and 1e-45 (f32); the parts of a and w of czt_spiral were not tried |
| D3.18 | yes | zero_input_gives_exact_zero_for_every_function |
| D3.19 | yes | f1_czt_f32_sum_out_of_range_is_overflow and large_sums_that_fit_are_right pass. The DOD example 1e30 times 1000 fits f32; 1e36 times 1000 is the out-of-range check |
| D3.20 | yes | tests/sverif.rs::write_error_display_propagates_a_failing_formatter: Write text and fmt::Error propagation pass; no public transform accepts a writer or returns Error::Write (see numerical recheck) |
| D3.21 | yes | error_display_names_the_parts and display_of_invalid_input_names_the_argument_and_the_rule |
| D3.22 | yes | bluestein_size_boundaries_match_the_direct_sum: n + m - 1 = 15, 16, 17, 1024, 1025 against the direct sum within 16 (n + 1) eps scale |
| D3.23 | yes | n_and_m_of_one_give_the_sample |
| D3.24 | yes | tests/sverif.rs::bounded_fuzz_of_every_transform_has_no_panic: 128 fixed-seed trials per type, 15 call forms per trial; invalid inputs, empty and short buffers; finite success and unchanged error outputs |
| D4.1 | yes | linearity_of_czt_direct_spiral_frft_and_dtft_band and zoom_fft_is_linear: czt, czt_direct, czt_spiral, zoom_fft, frft, dtft_band |
| D4.2 | yes | parseval_impulse_shift_and_round_trip (relative error under 1e-12) |
| D4.3 | yes | same test, j = 0, 1, n-1 |
| D4.4 | yes | same test |
| D4.5 | yes | czt_properties (conjugate symmetry) |
| D4.6 | yes | czt_properties (periodicity) |
| D4.7 | yes | czt_properties (output k equals output 0 at start + k step) |
| D4.8 | yes | adjacent_zoom_bands_equal_the_union |
| D4.9 | yes | band_frequencies_single_point_and_grid (strictly increasing, within [low, high]) |
| D4.10 | yes | same test (include_high false: last value below high) |
| D4.11 | yes | tests/sverif.rs::frft_inverse_equals_czt_and_round_trips: every n = 1..=64, f64 and f32, within the fixture tolerance |
| D4.12 | yes | parseval_impulse_shift_and_round_trip (round trip under 1e-13) |
| D4.13 | yes | unit_circle_spiral_equals_czt |
| D4.14 | yes | variances_scale_with_the_square_and_add_over_samples (c = 2, 0.5, 0.3, 7) |
| D4.15 | yes | same test (per-sample impulses add up to the total) |
| D4.16 | yes | uncertainty_checks (broadcast equals repeated, bits) |
| D4.17 | yes | amplitude_phase_first_order_and_limit (variance 1e-6 down to 0) |
| D4.18 | yes | amplitude_phase_border: phase uncertainty 0.1 / 4 within 1e-3 |
| D4.19 | yes | dirty_scratch_does_not_change_the_bits (scratch of ones and of NaN), czt |
| D4.20 | yes | czt_properties (zero padding) |
| D5.1 | yes | `grep -o 'rm_czt_[a-z0-9_]*(' capi/include/ricemath_czt.h` lists 17 f64 functions and rm_czt_status_message |
| D5.2 | yes | `grep -o 'rm_czt_[a-z0-9_]*_f32' ... \| sort -u \| wc -l` -> 16 |
| D5.3 | yes | read capi/src/lib.rs: status constants 0..5 and From<Error> map InvalidInput, Length, Overflow and fallback Write to the stated statuses; C contract tests pass |
| D5.4 | yes | cargo test --offline -p ricemath-czt-capi --test contract: every_export_gives_null_pointer_for_each_null_buffer_and_writes_nothing passes (32 exports, each required pointer null, output marks unchanged) |
| D5.5 | yes | cargo test --offline -p ricemath-czt-capi: all eight f32/f64 fixture replay tests pass; nine extension tests pass too |
| D5.6 | yes | tests/sverif.rs::fresh_points_bindings_match_rust_and_oracle: direct C ABI calls equal Rust bits for 20 fresh points for each of 16 numeric entry points, f64 and f32 |
| D5.7 | yes | gate Node package run -> WASM public function coverage PASS (15 Rust functions and Complex) |
| D5.8 | yes | gate Node package run -> WASM errors, bigint counts, instance isolation and memory release PASS; package error assertions check kind, argument and reason |
| D5.9 | yes | gate Node package run -> WASM fixtures PASS (260 native comparisons, f32 and f64) |
| D5.10 | yes | GOTOOLCHAIN=local GOPROXY=off GOWORK=off CGO_ENABLED=1 go test -count=1 ./... -> pure Go ok (0.099 s); tests include EveryRustFunctionHasAGoFunction and both-type replay |
| D5.11 | yes | fresh_points_bindings_match_rust_and_oracle triggers invalid start, short scratch and spiral overflow in pure Go and cgo; errors.Is and errors.As check each kind and name. WriteError is checked as a wrapped value because no transform takes a writer |
| D5.12 | SKIPPED | fresh_points_bindings_match_rust_and_oracle compares pure Go with Rust and the oracle at 20 points per entry point and precision within the fresh-point tolerance. Pure Go bit equality is not asserted |
| D5.13 | yes | fresh_points_bindings_match_rust_and_oracle calls each of the 16 numeric cgo functions and each F32 twin on 20 fresh points; all components equal Rust bits. Existing cgo tests cover ScratchLen and StatusError |
| D5.14 | SKIPPED | fresh_points_bindings_match_rust_and_oracle checks cgo bit equality with Rust and pure Go tolerance agreement on all 20 points per entry point and precision. Pure Go/cgo bit equality is not asserted |
| D5.15 | yes | python/pyrmathczt/__init__.py lists 15 names in `__all__` (the 15 of the statement) |
| D5.16 | yes | python3 -I -m unittest discover -s python/tests -p test_czt.py: 16 tests pass, including Errors.test_null_pointer_and_internal_mapping (status 4 NullPointer and 5 or unknown Internal raise CztInternalError, a ValueError) |
| D5.17 | yes | direct Python calls for (0,5), (5,0) and (2^64-1,2) returned None; Fixtures.test_scratch_len also passes |
| D5.18 | yes | fresh_points_bindings_match_rust_and_oracle checks the public Python API against Rust bits and the independent oracle on 20 points per numeric entry point in both precisions |
| D5.19 | yes | python3 -I tools/check_language_functions.py exits 0; docs/language-coverage.md explains each exception |
| D5.20 | SKIPPED | C contract and extension error tests pass; the full five-surface by three-input comparison table is absent |
| D6.1 | yes | tests/documentation_contract.rs::public_functions_state_precision_errors_and_examples covers all 16 public inherent/free functions. cargo test --offline --doc passes 16 examples, including Complex::new. The statement double-counts Complex::new; spec and the source register contain 16 functions total. |
| D6.2 | yes | Read all 16 function doc blocks. Frequency, sample, variance and phase units are explicit; see the per-function audit below. |
| D6.3 | yes | Compared all eight spec range_note fields with their Rust docs. Complex accepts all floats; transforms state ranges or link czt rules; uncertainty docs state broadcast, variance and buffer rules. See the audit below. |
| D6.4 | no | No paper text is available offline. Generated References blocks remain marked not read and locator: missing. They are see-also references, not verified formula citations. The missing source/locator inventory below is exhaustive for the 27 spec entries. |
| D6.5 | no | All 27 spec entries retain locator: missing and read: none. The recheck groups every entry by source and reason below; no locator was guessed. |
| D6.6 | yes | Each of the 16 function doc blocks now states f32 behavior. Read the mixed-precision phase/grid/variance paths as well as the caller-type arithmetic. The documentation contract test checks that every block has an explicit precision rule. |
| D6.7 | yes | Plain transforms document unchanged output on error. The four uncertainty docs restrict that promise to input errors and now explain that a variance error can follow a value write. This is a document check; it does not close the broader numerical proof. |
| D6.8 | yes | Read buffer checks in fast, spiral, band, zoom and uncertainty against their doc formulas. The scratch table below gives every surface and its empty-output exception. |
| D6.9 | yes | PLAN.md Limits of the scope now names czt_batch as repeated transforms and excludes other batch forms; README.md and spec/czt.yaml name czt_batch |
| D6.10 | SKIPPED | The four binding pages pass the machine-path and development-name scan in recheck 3. Manual page review found only the copyright holder and permitted algorithm names. The wider repository name audit remains unverified; see the explicit exclusions below. |
| D6.11 | yes | Compared the four named binding pages with the C header, wasm TypeScript surface, Go exports and Python __all__. Added the C real-band uncertainty name and explicit Python/cgo error mapping. See the surface inventory below. |
| D6.12 | SKIPPED | Recheck 3 extracted and ran C uncertainty, all four Node blocks, and all three Python README blocks; each exited 0. Browser source ran with controlled fetch under Node. Real browser serving and permanent binding-test integration of the extra blocks remain excluded. The requested direct-run check passes; the broader original statement remains open. |
| D7.1 | yes | imported original generator and ran its three GROUPS in memory: all 98 data rows match exactly; tools/check_fixtures.py also passes; no fixture was written |
| D7.2 | yes | rg -n ricemath/cargo/subprocess alternatives in tools/oracle/gen_fixtures.py returns no matches; generator was read and run independently of the crate |
| D7.3 | no | tolerance audit below is complete; fixed property budgets and some binding budgets have no spec upper bound. No numeric spec tolerance is stated |
| D7.4 | yes | rg scan for ignore, t.Skip, pytest.mark.skip and xfail in tests/, capi/, go/, python/ and wasm/ returns no matches |
| D7.5 | yes | standard-library scan resolved every spec validation test path and found its named Rust function |
| D7.6 | yes | 57 SVERIF tests include both-type fresh replay, inverse, batch, four uncertainty variants and amplitude checks; C fixture and extension tests run f32 and f64 |
| D7.7 | yes | isolated sign, grid-denominator and start/step mutations all failed their focused tests; see bounded mutation table below |
| D7.8 | yes | all 26 workspace release test binaries passed below 0.66 s; all 58 SVERIF tests passed alone below 0.083 s; see measured table below |
| D7.9 | yes | SVERIF passes range-end, zoom boundary, Bluestein boundary, fractional and uncertainty defining-sum/oracle tests |
| D7.10 | no | all 14 Rust numeric functions now have independent fresh references in both types. Several binding extension tests only compare related calls; see reference audit below |
| D7.11 | yes | final run-local gate exited 0 and ended with GATE GREEN; extracted package tests passed after workspace isolation. The documentation recheck gate also exits 0 with TMPDIR outside the repository workspace; no gate or manifest edit was needed |

## Findings

### F1 (closed; was grade C): f32 sum outside the range

`f1_czt_f32_sum_out_of_range_is_overflow` passes, without ignore.
`large_sums_that_fit_are_right` also passes for f32 and f64.
The DOD example 1e30 times 1000 fits f32. The overflow test uses 1e36 times 1000.

### F2 (closed; was grade C): czt of two MAX samples

`f2_czt_max_samples_overflow` passes, without ignore.
It rejects Ok with a nonfinite component.

### F3 (closed; was grade C): direct transform of two MAX samples

`f3_czt_direct_max_samples_overflow` passes, without ignore.
It rejects Ok with a nonfinite component.

### F4 (open; grade B): citations and public docs

The batch scope sentence is fixed (D6.9). Citation coverage remains open.
There are still 27 missing locators: band_frequencies 1, complex 1,
czt_direct 4, czt_spiral 4, czt 4, frft 5, uncertainty 4 and zoom_fft 4.
They retain read: none. Public doc comments still name missing locators (D6.4).
No permitted source copy with a verified locator was supplied in this recheck.
The documentation recheck below closes D6.1 and D6.6. It adds the
Complex::new example and explicit precision rules for all 16 functions.
These are document findings; no ignored numerical test applies.

### F5 (closed; was grade B): missing binding tests

`cargo test --offline -p ricemath-czt-capi` passes all nine extension tests.
Six new tests cover complex band, real band and zoom uncertainty in both types.
They check plain-function values and negative std_dev errors.
Python test `Extensions.test_u_functions_match_plain_and_reject_bad_std_dev`
covers frft_u, dtft_band_u and zoom_fft_u at the default f64 precision.
`python3 -I python/tests/test_czt.py` -> 15 tests, OK (0.054 s).

### F6 (open; grade B): incomplete checks

The statements still marked SKIPPED name their remaining checks in the table.
Numerical and binding tests from the fix rows pass. The fresh-point count and bounded mutation audit are now complete.
The tolerance and reference audits below retain specific binding and policy gaps.
The other broad coverage and documentation checks still need proof. No numerical failure was
found, and no ignored failing test remains. Follow-up rows group the remaining
work by numerical tests, binding tests, document/test audits and the gate.
D7.11 is now closed. The test harness sets an independent workspace boundary
for the extracted package. The final run-local gate passes. No implementation fault was fixed.
The earlier D7.11 package failure is closed by the documentation recheck
with an isolated temporary directory outside the repository workspace.
No gate or manifest edit was needed.

## Tools and run status

- mpmath 1.3.0 and SciPy 1.16.3 are importable. The oracle generator ran offline.
- cargo-mutants 27.1.0 is installed. It was not run because implementation edits are outside this row.
- The first gate attempt failed on the npm cache location.
- Retry command: `npm_config_cache="$PWD/target/sverif-cache/npm" TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh` -> exit 1. It passed the wasm, Python, R, Fortran, COBOL, Java and C# checks and all workspace Rust tests. The package test then reported `current package believes it is in a workspace when it is not`. It did not reach GATE GREEN.
- Direct offline Go tests then passed: pure Go 0.099 s, cgo 0.146 s.
- No gate, manifest or implementation change was made to bypass this failure. The remaining gate steps did not run in that invocation.


## Documentation recheck: CZT-SVERIF-FIX-R2-1-CITATIONS-DOCS

This check uses task base 07318608ccdbacff0aa0b2fe0d9cecc8cb6dac63.
Only doc comments changed in Rust source files. No function body changed.
PLAN.md, fixture data and numerical tests are unchanged.
The original numerical findings and grade above remain in force.

### Missing citation inputs (D6.4 and D6.5)

No paper copy exists in docs/sources/. No outside source text was read.
The source register still marks every cited paper unread.
The following inventory accounts for all 27 entries. A row with three
papers denotes three separate unresolved entries in that spec.

| Spec | Unresolved entries | Count | Reason |
|---|---|---|---|
| spec/band_frequencies.yaml | source: none | 1 | The grid is a local definition. No external source is named. |
| spec/complex.yaml | source: none | 1 | The constructor is a local definition. No external source is named. |
| spec/czt.yaml | Rabiner 1969; Bluestein 1970; Bailey 1991 | 3 | All three paper texts are absent. No equation or page was verified. |
| spec/czt.yaml | Wikipedia, Bluestein's FFT algorithm | 1 | The source rule excludes this source. It was not read. |
| spec/czt_direct.yaml | Rabiner 1969; Bluestein 1970; Bailey 1991 | 3 | All three paper texts are absent. No equation or page was verified. |
| spec/czt_direct.yaml | Wikipedia, Chirp Z-transform | 1 | The source rule excludes this source. It was not read. |
| spec/czt_spiral.yaml | Rabiner 1969; Bluestein 1970; Bailey 1991 | 3 | All three paper texts are absent. No equation or page was verified. |
| spec/czt_spiral.yaml | Wikipedia, Z-transform | 1 | The source rule excludes this source. It was not read. |
| spec/frft.yaml | Rabiner 1969; Bluestein 1970; Bailey 1991 | 3 | All three paper texts are absent. No equation or page was verified. |
| spec/frft.yaml | Wikipedia, Discrete Fourier transform; Discrete-time Fourier transform | 2 | The source rule excludes both sources. Neither was read. |
| spec/uncertainty.yaml | Rabiner 1969; Bluestein 1970; Bailey 1991 | 3 | All three paper texts are absent. No equation or page was verified. |
| spec/uncertainty.yaml | Wikipedia, Propagation of uncertainty | 1 | The source rule excludes this source. It was not read. |
| spec/zoom_fft.yaml | Rabiner 1969; Bluestein 1970; Bailey 1991 | 3 | All three paper texts are absent. No equation or page was verified. |
| spec/zoom_fft.yaml | Wikipedia, Bluestein's FFT algorithm | 1 | The source rule excludes this source. It was not read. |

Thus 18 paper entries lack source text, seven entries name an excluded source,
and two entries name no source. No entry became a verified citation.
The bibliography check proves register consistency. It does not prove source reading.
Local method definitions and derivations do not turn unread papers into read papers.

The missing inputs are public copies of the three named papers and pinned,
permitted SciPy documentation. The register gives DOIs for Rabiner 1969 and
Bailey 1991. Bluestein 1970 has no checked DOI or download URL in the register.
Its public paper copy remains a separate missing input. No paid standard is needed.

### Public Rust documentation audit (D6.1 to D6.8)

The audit read all eight spec range notes and every function doc block.
It also read buffer checks and precision conversions in the crate's own source.
No upstream implementation was used. Counts below are complex items, not bytes.
Let `C(n,m) = czt_scratch_len(n,m)`, with `n` inputs and `m` outputs per row.
All floating-point conversion rules below come from src/float.rs and the named function.

| Function | Units and range evidence | Precision rule | Scratch |
|---|---|---|---|
| Complex::new | Components keep caller units; any floats are accepted | f32/f64 component bits are copied | none |
| czt_scratch_len | Counts in complex items; zero or size overflow returns None | integer only, same for both float types | returns C(n,m) |
| czt_direct | cycles per sample; finite samples; start/step in -1..=1 | caller-type sum and trigonometry | none |
| czt | cycles per sample; finite samples; start/step in -1..=1 | caller-type FFT; integer phase reduction with f64 conversion | C(n,m) |
| czt_batch | czt frequency/sample rules; positive n; whole input/output rows | same phase and arithmetic rules as czt | n + m + C(n,m) |
| czt_spiral | dimensionless a/w; finite and nonzero; sample-unit output | caller-type inverse, powers and sums | m |
| band_frequencies | one frequency unit; finite 0 <= low < high | f64 grid, one rounding per f32 output; included endpoint copied | none |
| zoom_fft | one unit for low/high/rate; finite 0 <= low < high <= rate; nonempty finite samples | f64 ratios, then caller-type czt | n + C(n,m) |
| frft | alpha in cycles per sample and output index; finite -1..=1; czt sample rules | same phase and arithmetic rules as czt | C(n,m) |
| frft_inverse | inverse DFT; sample units; equal nonempty slice lengths | f64 reciprocal rounded to caller type, then caller-type czt and scale | C(n,n) |
| dtft_band | cycles per sample; czt ranges; real or complex samples | bit-preserving sample conversion, then czt | n + C(n,m) |
| czt_u | czt units/ranges; sample-unit standard deviations; squared-unit variance/covariance | caller-type variance arithmetic; doubled frequency in f64, then czt | n + m + C(n,m) |
| frft_u | frft units/ranges; same uncertainty rules as czt_u | frft value path and czt_u variance path | n + m + C(n,m) |
| dtft_band_u | dtft_band units/ranges; same uncertainty rules as czt_u | dtft_band value path and czt_u variance path | n + m + C(n,m) |
| zoom_fft_u | zoom_fft units/ranges; same uncertainty rules as czt_u | f64 band ratios; caller-type variance arithmetic | n + m + C(n,m) |
| amplitude_phase_u | sample-unit amplitude uncertainty; radian phase uncertainty; finite positive semidefinite variance; resolved value | f64 computation, one rounding of each f32 result | none |

Empty output needs no scratch. For frft_inverse, empty slices are rejected
because the input must be nonempty. All transform sample inputs must be nonempty.
A single standard deviation broadcasts. Otherwise there must be one per sample.
All standard deviations are finite and nonnegative. The variance length must equal m.
The crate functions above use no published fitted coefficients of their own.

Every function now has an Errors section and a Rust example.
The documentation contract test first failed on the missing constructor example.
After the corrections, that test passes. All 16 Rust doc examples pass.
For uncertainty functions, input errors leave values unchanged. A later error in
variance propagation can occur after the value transform wrote its result.
The Rust and C/Go pages now state that limit. This audit does not claim an
exhaustive proof of every numerical overflow path.

### Initial binding audit (superseded for D6.10 and D6.12 by recheck 3)

| Surface | Function and error audit | Example inventory |
|---|---|---|
| docs/c-api.md | Every C header function is named, including real-band uncertainty and status text. The f32 rule has exactly two type-free exceptions. All six status names agree with the header. Corrected RM_CZT_STATUS_INVALID_INPUT. | The main C program is extracted by tools/gen_capi.py and compiled/run by the gate. The uncertainty snippet is explicitly not gate-tested. Build/link and archive commands need external platform/package inputs and are not all executed. |
| wasm/js/README.md | All 15 numerical/helper methods and complex are named. Real-band methods use a flag, as docs/language-coverage.md states. CztError fields are kind, argument and reason. Documented the three validation kinds. Loader errors retain platform types. | wasm/tests/package.mjs extracts and runs the Node example. It also tests the URL loader. The browser fetch snippet, error-print snippet and uncertainty-print snippet are not individually extracted from the page. Installation commands are outside the snippet replay. |
| go/README.md | The Rust-to-Go table covers all functions, Complex and Variance. Sentinel/type tables cover errors. Added cgo StatusError mapping and corrected scratch sizes and the two functions that do not return error. | go/example_test.go runs ExampleDirect and Example_errors from the page, plus ExampleFrft. The README import/replace setup, benchmark and cross-target command blocks are not executable examples and were not all rerun by this audit. |
| python/README.md | All 15 numerical/helper functions are named. Added the four exception classes and their Python bases; NullPointer maps to CztInternalError. Precision and uncertainty results are described. | python/tests/test_czt.py::Coverage.test_docstring_examples runs module docstrings. It does not extract the README spiral, error or uncertainty snippets. Install commands are outside the snippet replay. |

At that initial check, D6.12 was SKIPPED for the unextracted snippets.
Recheck 3 below runs those blocks directly. A module docstring test alone
does not prove that a separate README snippet was exercised.

D1.9 remains SKIPPED. Only SciPy czt documentation is permitted by PROVENANCE.md.
No pinned upstream source copy or documentation is in docs/sources/.
The public module inventory and its exclusions have not been verified.
No names or exclusions were added to the fixed PLAN.md.
The language coverage exceptions are checked separately by
`python3 -I tools/check_language_functions.py`; it passes for all 13 folders.
Those binding exceptions do not establish the upstream SciPy exclusions.

D6.10 was checked on docs/, spec/, PROVENANCE.md and the four binding pages
for absolute home paths and numbered development names. No such path was found.
A processor model was removed from the Go benchmark caption.
The broader semantic person/name audit remains SKIPPED.

### Recheck commands

- `cargo test --offline --test documentation_contract`: one passed, no ignored test.
- `cargo test --offline --doc`: 16 passed, no ignored test.
- `python3 -I tools/bibliography.py --check`: bibliography register ok.
- `python3 -I tools/check_language_functions.py`: all 13 language folders pass.
- `GOTOOLCHAIN=local GOPROXY=off GOWORK=off CGO_ENABLED=1 go test -count=1 ./...` from go/: pure Go and cgo pass.
- `python3 -I tools/check_pages.py`: user pages: ok, 17 pages.
- Diff against the task base: each added or removed Rust line is a doc comment.
- Spec count check: 27 missing locators and 27 unread entries.

The gate command was:

```sh
TMPDIR=/tmp/czt-sverif-docs-tmp XDG_CACHE_HOME="$PWD/target/sverif-cache" npm_config_cache="$PWD/target/sverif-cache/npm" bash tools/gate.sh
```

It exited 0. Its last line was `GATE GREEN`.
The packaged crate passed 100 tests. Ada proved six checks and passed 20 tests.
XLL replayed 98 rows with no differences and the harness reported zero failures.
The gate passed the MATLAB/Octave checks too. No gate or manifest was changed.

D6.4 and D6.5 remain open pending source text. The missing inputs are the
paper texts named in works.toml and the permitted pinned czt docs.
A DOI landing page alone is not enough: the public paper text is required
before any equation/page locator or read status can change.

### Gate retry: C# compiler output

The later gate failure reported a read-only filesystem when the C# compiler
wrote the XML documentation file under target/csharp/obj/.
A fresh rebuild did not reproduce that error.
csharp/Directory.Build.props now sets UseSharedCompilation to false.
Each build starts its compiler in the current process filesystem context.
It does not use a shared compiler process to write the output files.
XML documentation, warnings as errors and all gate checks remain enabled.
The earlier statement that no manifest changed applies to the first recheck.

Retry verification:

- `dotnet msbuild csharp/src/RiceMath.Czt.csproj -getProperty:UseSharedCompilation -nologo` -> false.
- `dotnet build csharp/tests/RiceMath.Czt.Tests.csproj -c Release --nologo -warnaserror -t:Rebuild` -> build succeeded, zero warnings and errors.
- The gate command above exits 0 with last line `GATE GREEN`.
- Both C# test runs report `ALL TESTS PASSED`, including the local NuGet replay.
- The documentation contract test passes and all 16 Rust examples pass.
- `python3 -I tools/bibliography.py --check` -> bibliography register ok.
- The spec count check still finds 27 missing locators and 27 unread entries.

This retry changes no formula, fixture, source locator or source read status.

## Release binary timings for the test audit

Measured with `cargo test --offline --release --workspace --no-run --message-format=json`.
Each emitted test executable then ran once with a 60 s timeout.
Build time is excluded. Exit 0 means that all tests in the binary passed.

| Binary | Seconds | Exit |
|---|---:|---:|
| `capi/contract` | 0.030 | 0 |
| `capi/extensions` | 0.026 | 0 |
| `capi/fixtures` | 0.029 | 0 |
| `capi/package_workflow` | 0.009 | 0 |
| `capi/ricemath_czt_capi` | 0.004 | 0 |
| `wasm/fixture_results` | 0.090 | 0 |
| `ricemath-czt/platform_alpine_emulator` | 0.014 | 0 |
| `ricemath-czt/direct` | 0.010 | 0 |
| `ricemath-czt/platform_binfmt_version` | 0.427 | 0 |
| `ricemath-czt/nuget_workflow` | 0.007 | 0 |
| `ricemath-czt/spiral` | 0.009 | 0 |
| `ricemath-czt/extensions` | 0.028 | 0 |
| `ricemath-czt/zoom` | 0.033 | 0 |
| `ricemath-czt/missing_name` | 0.009 | 0 |
| `ricemath-czt/wheel_package` | 0.006 | 0 |
| `wasm/ricemath_czt_wasm` | 0.016 | 0 |
| `ricemath-czt/fast` | 0.112 | 0 |
| `ricemath-czt/language_functions` | 0.657 | 0 |
| `ricemath-czt/c_release_workflow` | 0.014 | 0 |
| `ricemath-czt/release_workflows` | 0.006 | 0 |
| `ricemath-czt/validation_report_coverage` | 0.006 | 0 |
| `ricemath-czt/coverage_excel_xll` | 0.006 | 0 |
| `ricemath-czt/user_pages` | 0.148 | 0 |
| `ricemath-czt/platform_workflows` | 0.111 | 0 |
| `ricemath-czt/ricemath_czt` | 0.007 | 0 |
| `ricemath-czt/sverif` | 0.101 | 0 |

All 58 SVERIF tests also ran alone with `--exact` and a 5 s timeout.
The slowest was `bluestein_size_boundaries_match_the_direct_sum` at 0.082 s.

## Test evidence audit (CZT-SVERIF-FIX-R2-4-TEST-AUDIT)

Audit base: `07318608ccdbacff0aa0b2fe0d9cecc8cb6dac63`.
The oracle header records the UTC generation date and tool versions.
The scope is test evidence. Implementation and protected fixtures are unchanged.
No ignored test was added or enabled.

### Fresh references and both-type tests

The generator now writes 280 rows: 20 per numeric function.
Each row is a complete input case, rather than one output component.
Every input number is dyadic and exact in both types.
The Rust replays call every listed function as f32 and f64.
`points` rejects a function with fewer than 20 rows.
`fresh_points_are_not_fixture_rows` compares parsed numeric arguments.
It rejects repeated fresh inputs and fixture inputs after f32 rounding as well.
The comparison covers all generated functions, rather than four string formats.
`Complex::new` is exercised by these replays; it has no rounding tolerance.
`scratch_len_table` checks the integer workspace formula exactly for 4096 shapes.
Those two functions do not need a floating oracle row.

| Functions | Independent reference | Both-type Rust test in tests/sverif.rs |
|---|---|---|
| czt_direct | mpmath 50-digit exponential sum, not a crate call | fresh_points_czt_direct |
| czt | same definition on separate inputs | fresh_points_czt |
| czt_spiral | mpmath sum with points w^k/a | fresh_points_czt_spiral |
| zoom_fft | mpmath exponential sum on the band grid | fresh_points_zoom_fft |
| band_frequencies | mpmath low + k (high-low)/d | fresh_points_band_frequencies |
| frft | mpmath sum with start zero | fresh_points_frft |
| dtft_band | mpmath sum with real samples | fresh_points_dtft_band |
| frft_inverse | positive-exponent mpmath sum divided by n | fresh_points_inverse_batch_and_amplitude |
| czt_batch | mpmath sum for each single-row batch; multi-row isolation also has bit tests | fresh_points_inverse_batch_and_amplitude |
| amplitude_phase_u | mpmath first order derivatives with covariance, both signs of covariance | fresh_points_inverse_batch_and_amplitude |
| czt_u, frft_u, dtft_band_u, zoom_fft_u | mpmath value sum and squared component kernels, with covariance | fresh_points_czt_u_variances |

The four uncertainty replays check values and variances, not just plain-call bits.
Their TSV arguments use start, step, m, samples and standard deviations.
The zoom replay maps these to low=start, high=start+m*step, rate=1,
with include_high=false. Its generated samples and deviations are real.
The fractional replay uses start=0 and m=n.
No inverse reference calls the forward implementation to make its expected value.
Forty czt and spiral rows also have callable SciPy 1.16.3 comparisons.
No upstream source was read. These comparisons supplement the mpmath oracle.
The generator reuses only serialization helpers from the protected generator.
It never calls the crate and writes only tests/sverif/generated/fresh_points.tsv.

### Tolerance inventory and sources

Here n is the input count, m is the output count, e is the tested type epsilon,
and S is the fixture or fresh-row scale. Limits apply to each component unless
stated otherwise. These are executable test rules, not published error bounds.
`docs/sverif/dod.md` introduction states that the specs give no numeric tolerance.
The source of a multiplier is therefore named below as a test rule.
No paper was read to justify a multiplier. No such claim is made.

| Numeric checks | Limit and rule source |
|---|---|
| tests/direct.rs replay | 8(n+1)eS; replay comment budgets phase error per term; spec/czt_direct.yaml defines the sum |
| tests/fast.rs replay | 16(n+1)eS; replay rule over the same fixture scale; spec/czt.yaml |
| tests/fast.rs direct comparisons | 1e-11 for lengths 1..70, 1e-9 for n=4096; local regression budgets, not spec bounds |
| tests/zoom.rs replay and grid | 32(n+1)eS and 4e high; local replay rules for spec/zoom_fft.yaml and spec/band_frequencies.yaml |
| tests/zoom.rs single-bin comparison | 1e-11; local f64 cross-function budget |
| tests/spiral.rs replay | 16n(m+1)eS; local replay rule for spec/czt_spiral.yaml |
| tests/spiral.rs circle and impulse | 32n^2(m+1)e and 8n(m+1)e max(radius,1); local propagation budgets for the circle and single-term identities |
| SVERIF close helper | 32(q+1)eS; q is the caller argument, not always n. Fresh value and variance replays pass n+2, so their effective rule is 32(n+3)eS. This padding predates this audit |
| SVERIF grid and upstream | grid passes q=3, S=max(high,1)/32, hence 4e max(high,1); endpoint is exact. SciPy comparison uses 1e-12 S as a local comparison budget |
| SVERIF defining-sum checks | direct DFT q=n; unequal shapes q=n+m; inverse q=n+2 with S=2; complex dtft q=n; see close helper above |
| SVERIF other close calls | adjacent zoom uses q=9,S=9; unit-circle spiral uses q=4(n+m) and the signal scale; direct rows through czt use q=n+2 |
| SVERIF size boundary and single sample | 16(n+1)eS for Bluestein boundaries; 1e-15 for n=m=1; local phase and single-term regression rules |
| SVERIF fractional round trip and properties | 1e-11 round trip; 1e-10 periodicity, conjugacy, zero padding and single-bin closure; local two-call budgets |
| SVERIF linearity and shift | 64(n+1)e times combined absolute sample sums times 2 for linearity; times 4 for shift; zoom linearity uses n=12. The factors budget multiple calls and arithmetic |
| SVERIF Parseval and impulse | 1e-12 relative energy; 1e-13 absolute component, modulus and normalized round-trip budgets; local f64 property rules |
| SVERIF uncertainty identities | 1e-12 S for direct variances; 1e-12 c^2 times variance trace for scaling; 1e-12 times trace for addition; local budgets for spec/uncertainty.yaml |
| SVERIF amplitude and phase | derivative comparison 1e-14; axis phase 1e-3; small-variance output below 1e-5. Monte Carlo uses 40000 draws and 3/sqrt(2*40000)+0.01 relative spread. These are local statistical and regression rules, not confidence guarantees |
| SVERIF subnormal checks | exact bits for direct f64; at most four minimum subnormal units for fast f64/f32; local underflow regression rule |
| tests/extensions.rs | close helper 2e-11; constant variance/amplitude 1e-14; direct squared-kernel variances 1e-12 f64 and 1e-7 f32; Monte Carlo spread within 0.025 relative over 30000 draws; local regression rules for the fractional, band and uncertainty definitions |
| capi/tests/fixtures.rs and capi/tests/extensions.rs | exact Rust result bits or exact plain-call values; zero extra numeric tolerance. These test the boundary, not an independent algorithm |
| wasm/examples/fixture_results.rs | f64 reference emitter: 16(n+1)eS czt, 16n(m+1)eS spiral, 32(n+1)eS zoom, 4e high grid; same Rust replay rules |
| wasm/tests/package.mjs | fixture factors 32(n+1),16n(m+1),32(n+1),4 times eS; also exact native bits. Extension tolerance is 2e-6 f32 or 1e-12 f64, times 5 for fractional checks; local binding budgets |
| go/replay_test.go, go/direct_test.go, go/fast_test.go | same 8 and 16 replay factors as Rust; direct comparisons 1e-11 and 1e-9; zero-frequency example 1e-15; local ported test rules |
| go/spiral_test.go and go/zoom_test.go | same spiral, impulse, circle, zoom and grid budgets as Rust; zoom single-bin comparison 1e-11 |
| go/band_test.go and go/uncertainty_test.go | 1e-11 fractional comparisons; 1e-12 band example, variance identities and amplitude derivatives; local test budgets |
| go/complex_test.go | epsilon exact; sine/cosine example within 1e-15; local elementary-function regression budget |
| go/cgo/cztcgo_test.go | ops uses factors 8 direct,16 transforms,32 zoom,4 grid times (n+1)e max(S,1), with exact bits where requested; amplitude 1e-12 and complex-band comparison 1e-9. These are local C/Go comparison budgets |
| python/tests/test_czt.py | fixture factors 32(n+1),16n(m+1),32(n+1),4 times eS; complex modulus comparison. Direct/fast 1e-12; fractional round trip 1e-11; variance trace rounded to 9 decimal places. Other value comparisons are exact |

The fresh scale comes from the absolute sum of the kernel-weighted samples.
For spirals it uses the maximum point radius to bound all output sums.
Variance rows use the maximum of that value scale and sum of squared deviations.
This is computed at 50 digits, then written as f64. The generator is the source.
The widest baseline multiplier is not a spec permission to widen every test.
In particular the SVERIF n+2 padding and the fixed absolute property budgets
have no proved upper-bound relation to each per-function fixture rule.
D7.3 therefore remains a policy finding after the audit, with its reason explicit.
No tolerance was increased to pass this row.

Other language replays have the following local rules. They are listed to avoid
mistaking binding agreement for an independent numerical error bound.

| Binding test surface | Rule and reference |
|---|---|
| r/tests/testthat/test-czt.R | f64 fixture factors 32(n+1),16n(m+1),32(n+1),4 times eS; 1e-12 direct, inverse, band and batch comparisons |
| fortran/test/test_fixtures.f90 | both types: 32(n+1)(m+1)e max(S,1); grid 8e max(S,1). These are wider local fixture budgets |
| fortran/test/test_binding.f90 and test_edges.f90 | C-call reference: 1e-12 f64 or 1e-5 f32; page examples use 1e-5, unchanged sentinels use epsilon |
| cobol/tests/test_fixtures.cob and test_binding.cob | both-type fixture budget 32(n+1)(m+1)e max(S,1); binding TOL=1e-5 against the C shim. These are local budgets |
| java/src/test/java/CztTest.java | both-type fixture factors 32(n+1),16n(m+1),32(n+1),4 times eS; direct and variance/amplitude 1e-12 f64, variance/amplitude 1e-5 f32, inverse 1e-9 |
| csharp/tests/Program.cs | same both-type fixture factors; direct, inverse and batch 1e-9; variance/amplitude 1e-12 f64 and amplitude 1e-5 f32 |
| perl/t/10-replay.t and t/lib/Replay.pm | exact f32/f64 native result bits; zero extra tolerance; same-library binding evidence |
| perl/t/02-part2.t | 1e-9 against an independent Perl exponential sum for direct, czt, band and fractional outputs |
| ada/tests/czt_replay.adb and czt_transform_tests.adb | factor(n+1)eS replay rule; grid 4e high; circle 32n^2(m+1)e; direct comparison 1e-11 and long phase 1e-9; Loose uses the f64 budget or that budget times 1e6 for Float; fractional comparison also selects 1e-11 or 1e-4. Local ported regression rules |
| excel/tests/replay.test.ts | f64 fixture factors 16(n+1),16n(m+1),32(n+1),4 times eS; same Rust replay rules |
| excel-xll/tests/replay.c | exact native reference fields and status text; no floating tolerance |

### Independent reference audit and retained gaps

The independent Rust oracle paths are named in the fresh-reference table.
`defining`, `variance_sum`, the impulse formula, Parseval, and the amplitude
Jacobian in tests/sverif.rs provide additional math checks.
`tests/extensions.rs::direct_variance` sums squared kernels independently.
The fixed-seed Monte Carlo checks amplitude/phase spread with a different method.
Bit tests prove repeatability, batch row layout, and wrapper forwarding.
They do not by themselves prove the mathematics.

C fixture and extension tests call the Rust functions for expected bits.
The Rust oracle now anchors every numeric function in that chain in both types.
The Node fixture replay also checks the independent fixture values, and its
extension `varianceSum` uses JavaScript sine and cosine, outside the wasm crate.
Go fixture replay uses the independent fixture file. Its cgo extension comparisons
use the pure Go implementation; fractional and uncertainty wrapper identities
still depend on related implementation paths for their expected values.
Python fixture replay is independent. Python extension plain-call and round-trip
checks do not independently establish every extension variance or phase output.
Fortran and COBOL binding shims call the same C library as the bindings.
Their fixture replays give independent checks of the four fixture functions only.
Java, C#, R and Excel fixture replays use the independent fixture file too.
Perl has a separate defining sum. XLL native bit comparisons establish the ABI.
The Ada tests port the fixture and property rules, not an external algorithm.

D7.10 remains open for the literal requirement that each test have an independent
reference. A related-call property is not reclassified as an oracle test here.
The retained gap is independent extension variance/phase references at each
binding boundary, beyond the Rust checks. This row adds no binding test changes.
The absence of explicit spec tolerance limits also prevents closing D7.3.
These findings do not indicate an observed numeric mismatch.

### Bounded mutation check

A standalone copy under target/sverif-mutation held src, tests, manifests,
workspace wrappers and lint configuration. Cargo output went to
target/sverif-mutation-build. The tracked implementation was never edited.
The unmodified copy passed all 58 SVERIF tests in release mode first.
Each mutation then ran one exact test with a 60 s timeout, including rebuild.
Each was restored before the next mutation. Source bytes were compared with
tracked src after restoration. All matched.

| Formula | Isolated one-line change | Focused test | Result |
|---|---|---|---|
| Exponent sign | src/direct.rs: Complex::new(cos,-sin) to Complex::new(cos,sin) | fresh_points_czt_direct | detected; exit 101, assertion mismatch |
| Grid denominator | src/zoom.rs: m.saturating_sub(1) to m.saturating_sub(0) | fresh_points_band_frequencies | detected; exit 101, assertion mismatch |
| Start/step | first fixed(start),fixed(step) pair in src/fast.rs swapped | fresh_points_czt | detected; exit 101, assertion mismatch |

The command for each was `cargo test --offline --release --test sverif <test> -- --exact`
in the isolated copy, with a separate CARGO_TARGET_DIR.
No timeout or compilation failure was counted as a detected mutation.
This checks three selected changes. It is not an exhaustive mutation score.

### Gate test harness correction

The first full gate retry passed the Rust and binding tests, then failed at
package replay. The run-local TMPDIR was below target. Cargo treated the
extracted package as part of the enclosing workspace and rejected its manifest.
The gate now appends an empty workspace table to the extracted test manifest.
This sets an independent workspace boundary for the package test.
The tracked Cargo manifest and the packaged archive are unchanged.
This correction runs only in the test harness. It does not skip a test.

After the final inverse oracle refinement,
`cargo test --offline --release --test sverif` passed all 58 tests in 0.07 s.
`ruff check --config tools/lint/ruff-baseline.toml tools/sverif/fresh_points.py`
passed. `python3 -I tools/check_fixtures.py` reported `fixtures: OK`.
`python3 -I tools/bibliography.py --check` reported `bibliography register ok`.
The isolated mutation results and binary timings above remain the audit evidence.

Final gate command:

```sh
TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" npm_config_cache="$PWD/target/sverif-cache/npm" GOTOOLCHAIN=local GOPROXY=off GOWORK=off bash tools/gate.sh
```

Result: exit 0. Last line: `GATE GREEN`.
The extracted package passed 99 tests. All language checks ran.
The XLL harness replayed 98 rows with zero differences and zero failures.
Octave replayed 98 rows with zero differences. Ada passed 20 AUnit tests
and proved all six checks. No gate step was removed or weakened.
The gate used no network. Protected fixtures and implementation match the audit base.

## Numerical recheck: R2-2

This row adds tests only. The implementation is unchanged.
The first large-phase replay failed because its oracle rows were absent.
The generator then supplied four rows. No oracle digit was typed by hand.
The file now has 46 rows. The existing 12 upstream comparison rows remain.

`large_phase_matches_fresh_oracle` replays two sparse complex impulses.
Their indices are n/2 - 1 and n - 1. The input lengths are 4096 and 65536.
Each length uses steps 1 - 2^-20 and -1 + 2^-20, with nine output points.
The oracle sums the definition with mpmath at 50 digits.
Both types use the fixture bound of 32 (n + 1) eps scale.

The empty-output table covers czt_direct, czt, czt_batch, czt_spiral,
frft, frft_inverse, dtft_band, zoom_fft, band_frequencies and all four
uncertainty transforms. The band calls cover real and complex samples.
Valid inputs need no scratch for empty output. The inverse instead reports
Length for out, since its output must match the nonempty input length.
Empty inputs report Length for x. Nonfinite inputs still report errors.
The frequency grid has no sample input. Its empty output still checks the band.
The scalar amplitude_phase_u has no output slice. Its existing border and
nonfinite tests cover its value-returning path. czt_scratch_len also has no
output slice; scratch_len_table checks its zero and overflow cases.

Error::Write is declared in src/error.rs. The same file formats it.
No public API takes a writer. No implementation returns this variant.
A failing formatter therefore proves fmt::Error propagation, not a transform
return of Error::Write. This return path is not callable in the current API.
The new test also checks the exact display text of the variant.

The bounded loop makes 3840 calls across f32 and f64. Each type has 128 trials
and 15 call forms. Lengths and output sizes vary with a fixed seed.
Trials cover zero scratch, NaN samples, infinite parameters, negative or
missing standard deviations, and valid calls. Success must be finite.
Input errors must keep output and variance sentinels unchanged.
Every valid trial with sufficient scratch must succeed. A panic fails the test.

The inverse check now covers each length from 1 through 64 in both types.
It checks the scaled negative-step CZT and the forward/inverse round trip.
It retains the existing fixture tolerance. No test is ignored.

Validation: `cargo test --offline --test sverif` passed all 61 tests
with no failure or ignore (3.17 s after the final test edit).
Clippy, the lint register and the bibliography check passed.
The first gate reached package replay after all workspace tests passed.
It failed because TMPDIR put the unpacked crate inside the workspace.
The unchanged gate then passed with TMPDIR=/tmp:
`TMPDIR=/tmp XDG_CACHE_HOME="$PWD/target/sverif-cache" npm_config_cache="$PWD/target/sverif-cache/npm" GOCACHE="$PWD/target/sverif-cache/go-build" bash tools/gate.sh`
exited 0. Its last line was `GATE GREEN`.
The external temporary directory also let all 102 packaged-crate tests pass.
No gate check was changed or skipped for this row.

## Fix: package test isolation (D7.11)

The gate now adds an empty `[workspace]` table to the unpacked manifest before the package tests run. The unpacked crate is then its own workspace root, also when TMPDIR is under `target/sverif-tmp`. The `.crate` payload is unchanged. Every check stays.

## Recheck 2: CZT-SVERIF-4-RECHECK-2

Base commit 3b7e13d7941ac8312694defa2d3da40b27bac932. No line of src/, capi/, wasm/, go/, python/, spec/, tests/fixtures/, tests/common/ or tools/oracle/ was changed in this row.

- `cargo test --offline --test sverif` -> 63 passed; 0 failed; 0 ignored. No ignored test is left, so no `#[ignore]` could be removed.
- `python3 -I -c 'import mpmath'` -> exit 0; the oracle modules under tools/oracle/ run without the fallback environment.
- F1, F2, F3 and F5 stay closed (their tests pass without ignore).
- F4 stays open, grade B: 27 spec locators are still missing (D6.4, D6.5). No permitted source copy with a verified locator is in docs/sources/, so no locator was guessed.
- F6 stays open, grade B: D1.9, D5.6, D5.11 to D5.14, D5.18, D5.20, D6.10 and D6.12 stay SKIPPED. The needed 20-point per-function binding bit comparisons and the upstream documentation copy are still not in the repository; D7.10 stays no (some binding tests only compare related calls).
- D7.11 stays yes. The gate result of this row is in the last gate line below.
- The duplicate D7.10 row left by the merge of two parent heads was reduced to one row.

The grade is the lowest grade of the open findings (F4 and F6, both B).
Follow-up rows with KEY_TAIL `SVERIF-FIX-R3-<n>-...` are in docs/sverif/followups.md.

SVERIF: B 2026-12-26 3b7e13d7941ac8312694defa2d3da40b27bac932

## Recheck 3: binding examples and exclusions

This check uses task base 0b42d1859456b46df974aa7a0b490604df538ffc.
No binding example or implementation was changed.
The C uncertainty block compiled with C99 and warnings as errors.
It exited 0 and printed `amplitude 2.000 +- 0.707`.
The Node main block exited 0 and matched its documented output.
The browser block ran under Node with a controlled fetch response.
An added exact-zero assertion failed on a small finite imaginary component.
That assertion was not in the snippet. It does not show a snippet failure.
The rerun checks successful loading, output length, and finite components.

### Snippet execution evidence (criterion 1)

A standard-library driver extracted fenced blocks from the current pages with
`^```<language>\n(.*?)^````, in multiline and dot-all mode.
It did not retype the snippet bodies. Each subprocess had a 55 s timeout.
No fixture value was added or changed. No test was ignored.

| Page and block | Command and setup | Observed result |
|---|---|---|
| docs/c-api.md, C block 1, uncertainty | `gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -I capi/include target/sverif-doc-examples/uncertainty.c target/release/libricemath_czt_capi.a -ldl -lpthread -lm -o target/sverif-doc-examples/uncertainty`; wrap the exact block with stdio, math, the C header, and main | Compile and executable exit 0; `amplitude 2.000 +- 0.707` |
| wasm/js/README.md, JS block 1, Node main | `node --input-type=module`, from wasm/js; exact block on standard input | Exit 0; `2, 0, 1.5, 0, 1.25, 0` |
| wasm/js/README.md, JS block 2, browser | Same Node command; prepend a fetch replacement that reads the requested local binary into a Response with application/wasm MIME type | Exit 0; one fetch to the default binary URL, four finite output components, first component 2 |
| wasm/js/README.md, JS block 3, errors | Same Node command; prepend createCzt loaded from local bytes | Exit 0; three lines: `InvalidInput`, `low`, `low: must be finite and nonnegative` |
| wasm/js/README.md, JS block 4, uncertainty | Same Node command and local-byte setup | Exit 0; `2.000 +- 0.707` |
| python/README.md, Python block 1, main | `python3 -I -c`, with repository python directory added to sys.path | Exit 0; `[(3+0j), (1.75+0j), (1.3125+0j)]` |
| python/README.md, Python block 2, errors | Same Python command; prepend import pyrmathczt | Exit 0; `InvalidInput step must be from -1 to 1 cycles for each sample` |
| python/README.md, Python block 3, uncertainty | Same Python command and import | Exit 0; `2.000 +- 0.707` |

Printed outputs were compared as exact strings. The browser block has no
printed expected output. Its checks cover loading, shape, and finite values.
The final browser, error, uncertainty, and Python runs took 1.079 s together.
Each individual snippet ran in less than one minute.

### Binding page scan (criterion 2)

The scan read docs/c-api.md, wasm/js/README.md, go/README.md, and
python/README.md. A standard-library assertion scan checked home, root, data,
and temporary absolute paths; Windows drive and UNC paths; and development,
worker, and build-host name forms. Windows drive matching requires a boundary
before the drive letter, so an HTTPS URL does not count as a drive path.
Each page had zero matches. The process exited 0 and printed
`BINDING SCAN PASS: 4 pages`.
Manual review of these four pages found no build machine or development branch.
The person named in each footer is the copyright holder.
The algorithm name in the C page is permitted by the cited-author rule.
`python3 -I tools/check_pages.py` also exited 0:
`user pages: ok, 17 pages`.
`python3 -I tools/check_language_functions.py` exited 0 for all 13 folders.

### Explicit exclusions and retained findings

- Real browser execution is excluded. The browser source ran under Node with a
  controlled fetch response. This does not test HTTP serving, browser MIME
  handling, CORS, or a browser engine.
- Permanent test integration of these extra README blocks is excluded. This row
  records direct runs. Existing gate checks still cover the main C and Node
  examples, Go examples, and Python docstrings. The requested execution check passes.
  The original D6.12 statement about binding-test integration remains SKIPPED.
- The semantic name audit outside the four named binding pages is excluded.
  The 17-page user-page check is a pattern check, not that wider semantic audit.
- D1.9 remains SKIPPED. No permitted pinned SciPy documentation copy is present.
  The upstream public-name inventory and its exclusions remain unverified.
- D5.6, D5.12, D5.14, and D5.18 remain SKIPPED for the absent complete
  20-fresh-point per-function binding comparison tables.
- D5.11 remains SKIPPED for the complete Go error-variant exercise.
- D5.13 remains SKIPPED for the complete per-function cgo F32 twin audit.
- D5.20 remains SKIPPED for the complete five-surface error comparison table.
- D6.4 and D6.5 retain F4: 27 source locators remain unverified.
  D7.3 retains the tolerance-policy finding. D7.10 retains the independent
  binding extension variance and phase reference gap. This row does not
  change those numerical or source findings. F6 and the overall grade stay B.

These results supersede the missing direct-run evidence in recheck 2.
Both task criteria pass. The broader D6.10 and D6.12 statements remain
SKIPPED for the explicit exclusions above. A passing subset does not close
a broader statement.

### Final gate result

The unchanged project gate ran offline with isolated build caches:
`TMPDIR=/tmp XDG_CACHE_HOME="$PWD/target/sverif-cache" npm_config_cache="$PWD/target/sverif-cache/npm" GOCACHE="$PWD/target/sverif-cache/go-build" bash tools/gate.sh`.
It exited 0. Its last line was `GATE GREEN`.
The packaged-crate check passed 106 tests. The final user-page check passed
all 17 pages. No gate step was changed for this row.

## Recheck 3 fix 2: fresh binding comparisons

The test `fresh_points_bindings_match_rust_and_oracle` uses the existing generated
oracle table. It takes 20 distinct rows per numeric entry point. Both precisions
run, for 640 rows on each of four surfaces: direct C ABI, Python API, pure Go,
and cgo. The C calls use an explicit library handle and ABI argument types.
The Python calls use the public functions. The Go calls use the public pure Go
functions and the concrete cgo functions, including each F32 twin.

The 16 entry points include direct, fast, batch, spiral, band frequencies,
zoom, fractional, inverse, real and complex band transforms, four uncertainty
functions, the real band uncertainty entry point, and amplitude/phase uncertainty.
The real band call uses the independent real-signal rows. The complex band
call uses the independent Czt rows with nonzero imaginary samples.
ScratchLen also compares Rust, C, Python, pure Go and cgo for the 20 fresh
Czt shapes. Real band uncertainty uses the real-signal rows of zoom uncertainty, at the
same start and step. Every output component and variance component is checked.
No oracle number or fixture was changed.

Rust first checks each result against the mpmath oracle. Each binding result
then checks against Rust and that oracle. The bound is the existing fresh-point
bound, `32 (n + 3) eps scale`. The band grid uses its existing reduced scale.
Direct C, Python and cgo also require component bit equality with Rust.
Pure Go uses the stated bound. This test does not claim pure Go bit equality.
D5.12 and D5.14 therefore retain that narrower open requirement.

The same test triggers invalid start, short scratch, and spiral overflow in
pure Go and cgo. It checks both `errors.Is` and `errors.As`, including the
argument or function name. It also wraps and checks the public WriteError
value. No numerical function takes a writer, so there is no writer failure
call to trigger. Existing Go tests check negative sentinel matches and text.

D5.20 remains open for the five-surface error table. This test exercises four
surfaces for numerical results, and two for invalid calls. The wasm error
comparison is outside this test. D7.10 now has independent oracle evidence
for these fresh binding outputs, including variance and phase. Its literal
requirement for every other binding test retains the exclusions above.

Validation: the new test first failed with an absent replay assertion.
After implementation, its focused run passed in 11.15 s, with no ignored test.

Final validation: `cargo test --offline --test sverif` passed all 64 tests
in 12.68 s. The final focused replay passed in 2.11 s. Workspace Clippy and
`cargo fmt --all --check` passed. The full command below exited 0. Its last
line was `GATE GREEN`. Both the workspace and no-default-features runs passed
the new binding replay. The unpacked source package passed 107 tests.

```sh
TMPDIR=/tmp XDG_CACHE_HOME="$PWD/target/sverif-cache" npm_config_cache="$PWD/target/sverif-cache/npm" GOCACHE="$PWD/target/sverif-cache/go-build" bash tools/gate.sh
```

Wine printed socket-path diagnostics during this run. Its harness still passed,
and the gate continued through the MATLAB and user-page checks. A duplicate short-path retry was interrupted after the first run completed.
The first complete run is the gate evidence for this change.

## Spec locator recheck: CZT-SVERIF-FIX-R3-1-SPEC-LOCATORS

This run is offline. `docs/sources/` holds no permitted copy of any cited
source (only `ci-template`). So no locator can be verified. No locator was
guessed, and no spec file changed. Each of the 27 entries is listed below with
its reason. Each one keeps `locator: "missing"` and `read: none`.

Reason A: no text of the paper is in `docs/sources/` (offline, no permitted copy).
Reason B: web page named in a doc comment; no permitted copy is stored.
Reason C: the function does no computation; no source applies.

| Spec file | Entries | Reason |
|---|---|---|
| band_frequencies | 1: none (no computation) | C |
| complex | 1: none (no computation) | C |
| czt_direct | 3 papers (rabiner1969, bluestein1970, bailey1991); Chirp_Z-transform page | A; B |
| czt_spiral | 3 papers; Z-transform page | A; B |
| czt | 3 papers; Bluestein's FFT algorithm page | A; B |
| frft | 3 papers; Discrete_Fourier_transform page; Discrete-time_Fourier_transform page | A; B |
| uncertainty | 3 papers; Propagation_of_uncertainty page | A; B |
| zoom_fft | 3 papers; Bluestein's FFT algorithm page | A; B |

Total: 2 + 4 + 4 + 4 + 5 + 4 + 4 = 27. Each entry stays unresolved until a
permitted source copy is added under `docs/sources/` with a page or equation
locator. `python3 -I tools/bibliography.py --check` -> `bibliography register ok`.

## Recheck 4: CZT-SVERIF-4-RECHECK-3

Merge note: the report merge kept both the fresh binding section and the
spec locator section. No text was dropped.

`cargo test --offline --test sverif` (after `cargo build --offline --release -p ricemath-czt-capi`)
-> `test result: ok. 64 passed; 0 failed; 0 ignored`. No ignored test is left,
so no finding is held by an ignored failing test. F1, F2, F3 and F5 stay closed.
`python3 -I -c 'import mpmath'` works, so the oracle modules ran again.

| Statement | Result | Evidence |
|---|---|---|
| D5.6, D5.11, D5.13, D5.18 | closed (yes) | `fresh_points_bindings_match_rust_and_oracle`: 20 fresh rows per entry point, both precisions, 640 rows on four surfaces; Go error variants with `errors.Is` and `errors.As`; each cgo F32 twin |
| D5.12, D5.14 | still open | pure Go is checked to the stated bound, not to bit equality with Rust |
| D5.20 | still open | the error table covers four surfaces; the wasm comparison is outside the test |
| D1.9, D6.4, D6.5 | still open (SKIPPED) | no permitted source copy in `docs/sources/`; the 27 locators remain unverified (see the spec locator section) |
| D7.10 | still open | independent oracle evidence now covers binding outputs; the literal every-binding requirement keeps its exclusions |

F4 stays open, grade B: 27 locators have a reason, none is verified.
F6 stays open, grade B: D5.12, D5.14, D5.20 and D7.10 remain.
No code was changed. The grade is the lowest grade of the open findings: B.

SVERIF: B 2026-12-27 ac9130b63f06a22bda978c1305a36908eb53c12b

## Open-finding repair: CZT-SVERIF-FIX-OPEN-FINDINGS

This section supersedes the open-status summary in recheck 4. It assigns no grade.
No numerical implementation, oracle row, fixture, or tolerance changed.

### D5.12 and D5.14: pure Go comparison contract

Repaired as a stated and tested bound. The existing check runs 20 distinct fresh
points for each of 16 numeric entry points, in f32 and f64. Pure Go must agree
with both Rust and the independent mpmath result within `32 (n + 3) eps S`
per component. Here `n` is the input length, `eps` is the caller type epsilon,
and `S` is the generated absolute-sum scale. For the grid, the existing reduced
scale applies, as recorded in the tolerance inventory. Variance components use
the generated value/variance scale. C, Python, and cgo still require Rust bits.

This is an empirical regression limit. The factor 32 and three-term padding
budget phase evaluation, sums, and the fast transform in these small cases.
It is not a proved bound for arbitrary lengths. Pure Go uses its own elementary
functions, while Rust uses libm. Preventing FMA alone does not establish bit
equality between those implementations. No bit equality claim is made for pure Go.
The literal bit claims in D5.12 and D5.14 remain unsupported; this paragraph
records the supported alternative, without changing those original criteria.

`fresh_points_bindings_match_rust_and_oracle` enforces the unchanged limit.
It also displaces a component by four limits in each precision and requires the
same checker to reject it. Thus the tolerance check cannot silently disappear.

### D5.20: error comparison

Repaired for shared public inputs. The same regression calls the public C,
Python, pure Go, cgo, and wasm surfaces. Each checks these error kinds in both
precisions. The wasm script emits observed kinds; Python compares those with
the expected table. Go checks both `errors.Is` and `errors.As` and the argument
or function name. C checks status and detail. Python and wasm require detail.

| Bad input | C | Python | Pure Go | cgo | wasm |
|---|---|---|---|---|---|
| Czt start = NaN, x = [1, 2], m = 2 | InvalidInput | InvalidInput | InvalidInput | InvalidInput | InvalidInput |
| Czt x = [], start = step = 0, m = 2 | Length | Length | Length | Length | Length |
| Spiral x = [1; 200], a = 1, w = 1000, m = 2 | Overflow | Overflow | Overflow | Overflow | Overflow |
| Czt x = [1, 2], m = 2, scratch length = 0 | Length | internal allocation | Length | Length | internal allocation |

Python and wasm have no public scratch argument. A short-scratch call cannot
be expressed at those boundaries. Their valid calls in the regression verify
that their managed scratch route succeeds. Empty x supplies a common Length
case. The explicit short-scratch checks remain for C, pure Go, and cgo.
The original all-five short-scratch requirement has this API exclusion.

### Remaining exclusions and source limits

Each unresolved statement has a reason here and in followups.md.

- D1.9: a permitted pinned upstream documentation copy is absent. A complete
  upstream name inventory cannot be verified from this repository.
- D6.4 and D6.5: the earlier 27-entry inventory still applies. Eighteen paper
  entries lack text, seven Wikipedia entries use an excluded source, and two
  local definitions name no external source. The grid computes a local formula;
  the constructor only stores fields. Neither needs a fabricated paper locator.
  The earlier locator section's shorthand reasons do not override this inventory.
- D6.10: the four binding pages and the user-page pattern check have evidence.
  A semantic audit of every repository document has not been established.
  A pattern scan alone cannot prove the broader author/name statement.
- D6.12: the recorded snippet runs stand. Real browser HTTP, MIME, CORS, and
  browser-engine checks remain outside the Node test. Permanent extraction of
  every README block is also absent. Existing main-example tests do not prove it.
- D7.3: the tolerance inventory gives a reason for each local limit. The specs
  give no numeric upper bound. Some fixed property limits cannot be ordered
  against every fixture rule. No bound was widened; the literal policy remains
  unproved. A paper citation or a passing replay would not prove that ordering.
- D7.10: independent fresh evidence covers C, Python, pure Go, and cgo numeric
  outputs, including extension variances and phase. The remaining extension
  variance/phase exclusions are Fortran and COBOL shim comparisons; Java, C#,
  R, Excel, and XLL extension comparisons; Perl extension properties beyond its
  separate defining sums; and Ada extension properties. Their four fixture
  transforms have separate oracle coverage. No independent extension audit is
  recorded here for MATLAB/MEX, Kotlin, PHP, Swift, or VB either; those
  boundaries remain excluded from this claim. Wasm fixture coverage and its
  JavaScript variance sum do not independently cover every extension phase call.
  Same-call bit checks, round trips, batch layout, error sentinels, and forwarding
  tests prove properties of a boundary. They do not alone prove the mathematics.
  The literal requirement that each such test have an independent numeric
  reference remains open. This repair does not relabel those checks as oracles.

F1, F2, F3, and F5 keep their prior repairs. No ignored SVERIF test remains.
The obsolete low fresh-point counts and missing four-surface checks in the
initial table are superseded by recheck 4 and the regression described here.
The full gate is reserved for merge checks under this run's instructions.

### Focused validation of this repair

- `mw-test tools/sverif/bindings.mjs`: one Node driver passed. It requires
  exactly one passing Rust binding regression; the restored final run took
  2.25 s. All 640 numerical rows and both-precision error checks ran.
- Negative control: removing the wasm probe's error kinds caused the Rust
  comparison to fail with AssertionError. Restoring the probe made it pass.
- `mw-test tools/sverif/errors.mjs`: passed, reporting InvalidInput, Length,
  and Overflow in both f32 and f64 (0.09 s).
- `cargo clippy --offline --test sverif -- -D warnings`: passed.
- `cargo fmt --all --check`: passed.
- `python3 -I tools/bibliography.py --check`: bibliography register ok.

The full gate was not run. The run instructions reserve it for merge checks.
