# SVERIF report: ricemath-czt release 0.1

Grade: **C**. Base commit: c7cde15b8b488f721097b3ba6da1e5a52c9752af. Date: 2026-12-26.

The checks ran on the code of the base. No line of src/, capi/, wasm/, go/, python/ or spec/ was changed.

## Method

- `tools/sverif/fresh_points.py` made `tests/sverif/generated/fresh_points.tsv` (34 rows) with mpmath 1.3.0 at 50 digits. It reads `tools/oracle/gen_fixtures.py` and does not change it. With `--upstream-src` it also writes the value of `scipy.signal.czt` (route X, scipy 1.18.1 from a local copy) for the `czt` and `czt_spiral` rows; the replay test checks that these agree with the oracle.
- Each input is a dyadic number, exact in f32 and f64, and no input row equals a fixture row after rounding to f32 or f64 (the script checks this and drops equal rows).
- `tests/sverif.rs` replays the file for f64 and f32 with the tolerance `32 (n + 1) eps scale` of the fixture tests (tests/zoom.rs). It has 54 tests that pass and 3 ignored tests, one per finding of grade C.
- Command: `cargo test --offline --test sverif` -> `test result: ok. 54 passed; 0 failed; 3 ignored`.
- Command: `cargo test --offline --test sverif -- --ignored` -> `test result: FAILED. 0 passed; 3 failed`:
  - `f1_czt_f32_sum_out_of_range_is_overflow`: `Ok(()) Complex { re: NaN, im: NaN }`
  - `f2_czt_max_samples_overflow`: `Ok(()) Complex { re: NaN, im: NaN }`
  - `f3_czt_direct_max_samples_overflow`: `Ok(()) Complex { re: inf, im: 0.0 }`
- `grep -rnE 'todo!|unimplemented!|panic!' src/` -> no line. `grep -L 'status: implemented' spec/*.yaml` -> no file.

## Statements of docs/sverif/dod.md

Words: yes = checked and holds; no = checked and fails; SKIPPED = not checked in this run (see finding F6).

| id | result | evidence |
|---|---|---|
| D1.1 | yes | src/lib.rs lines 18-28 export the 20 names; tests/sverif.rs imports 18 of them and compiles |
| D1.2 | yes | the 16 spec functions are `pub use` in src/lib.rs (`Complex::new` is the 16th) |
| D1.3 | SKIPPED | f32 and f64 compile only for czt, czt_spiral, zoom_fft, frft, dtft_band, band_frequencies (tests/sverif.rs replay) |
| D1.4 | SKIPPED | not checked |
| D1.5 | SKIPPED | not checked |
| D1.6 | SKIPPED | `dtft_band` with `&[f64]` compiles in tests/sverif.rs; the complex call was not written |
| D1.7 | yes | `grep -rnE 'todo!\|unimplemented!\|panic!' src/` -> no line; `grep -L 'status: implemented' spec/*.yaml` -> no file |
| D1.8 | SKIPPED | not checked |
| D1.9 | SKIPPED | PROVENANCE.md pins no upstream version; scipy 1.18.1 is used only as a cross-check of `czt` and `czt_spiral` |
| D1.10 | SKIPPED | not checked |
| D1.11 | yes | `cut -f1 tests/fixtures/values.tsv` has band_frequencies 24, czt 32, czt_spiral 18, zoom_fft 24 |
| D1.12 | yes | src/ holds band, complex, direct, error, fast, fft, float, spiral, uncertainty, zoom |
| D1.13 | yes | src/lib.rs has `mod fft;` and no `pub use` of it |
| D1.14 | SKIPPED | `tools/bibliography.py --check` not run |
| D1.15 | SKIPPED | README.md names czt_batch (lines 14, 61); the other names were not counted |
| D2.1 | yes | tests/sverif.rs::fresh_points_czt_direct (6 rows of czt_direct from tools/sverif/fresh_points.py, f64 and f32) |
| D2.2 | yes | direct_dft_case_n_1_to_40 (N = 1..40 against the defining sum) |
| D2.3 | yes | tests/sverif.rs::fresh_points_czt (f64, f32, 6 points) and bluestein_size_boundaries_match_the_direct_sum |
| D2.4 | yes | fresh_points_czt_direct_rows_through_czt and czt_unequal_and_large_shapes_match_the_defining_sum: (5,17), (17,5), (64,64), (65,64), (1,1), (1,9), (9,1) |
| D2.5 | SKIPPED | not checked |
| D2.6 | yes | tests/sverif.rs::scratch_len_table (n, m in 1..=64, and the None cases) |
| D2.7 | yes | batch_rows_have_the_bits_of_czt_f64_and_f32 |
| D2.8 | yes | tests/sverif.rs::fresh_points_czt_spiral: 6 points with abs(w) = 1, < 1 and > 1, f64 and f32 |
| D2.9 | SKIPPED | not checked; the upstream column agrees with the oracle for both functions (fresh_points_agree_with_upstream_when_present) |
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
| D3.4 | SKIPPED | band_frequencies with empty out is Ok (zoom_band_boundaries); the other functions were not run |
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
| D3.16 | no | F1, F2, F3: `czt` and `czt_direct` return Ok with NaN or inf for x = [MAX, MAX] and for f32 x = 1e36 (n = 1000) |
| D3.17 | yes | subnormal_inputs_give_a_finite_result_that_matches_the_sum: czt_direct and czt at 5e-324 (f64) and 1e-45 (f32); the parts of a and w of czt_spiral were not tried |
| D3.18 | yes | zero_input_gives_exact_zero_for_every_function |
| D3.19 | no | F1. The input of this statement (1e30, n = 1000) has the sum 1e33, which fits in f32 (large_sums_that_fit_are_right passes), so the example of dod.md is wrong; with 1e36 the f32 sum leaves the range and the result is Ok with NaN |
| D3.20 | SKIPPED | InvalidInput, Length and Overflow are reached (tests above); `Write` was not checked |
| D3.21 | yes | error_display_names_the_parts and display_of_invalid_input_names_the_argument_and_the_rule |
| D3.22 | yes | bluestein_size_boundaries_match_the_direct_sum: n + m - 1 = 15, 16, 17, 1024, 1025 against the direct sum within 16 (n + 1) eps scale |
| D3.23 | yes | n_and_m_of_one_give_the_sample |
| D3.24 | SKIPPED | no fuzz loop |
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
| D4.11 | SKIPPED | f64 only, n = 1..64 (frft_is_czt_and_round_trips) |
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
| D5.3 | SKIPPED | not run |
| D5.4 | SKIPPED | capi/tests/contract.rs has 4 null-pointer lines; not each function |
| D5.5 | SKIPPED | capi tests not run |
| D5.6 | SKIPPED | not run |
| D5.7 | SKIPPED | not run |
| D5.8 | SKIPPED | not run |
| D5.9 | SKIPPED | not run |
| D5.10 | SKIPPED | go tests not run; names Frft, FrftInverse, DtftBand, Direct, Czt, Batch, ScratchLen, ZoomFftU, DtftBandU, FrftU, AmplitudePhaseU appear in go/*_test.go |
| D5.11 | SKIPPED | not run |
| D5.12 | SKIPPED | not run |
| D5.13 | SKIPPED | not run |
| D5.14 | SKIPPED | not run |
| D5.15 | yes | python/pyrmathczt/__init__.py lists 15 names in `__all__` (the 15 of the statement) |
| D5.16 | SKIPPED | not run |
| D5.17 | SKIPPED | not run |
| D5.18 | SKIPPED | not run |
| D5.19 | SKIPPED | `python3 -I tools/check_language_functions.py` prints `excel: 16 of 32 functions`, `excel-xll: 16 of 32`, `cobol: 32 of 32`; the exit code and the exceptions were not read |
| D5.20 | SKIPPED | not run |
| D6.1 | SKIPPED | `cargo test --doc` not run by this row (the gate runs it) |
| D6.2 | SKIPPED | not read |
| D6.3 | SKIPPED | not read |
| D6.4 | SKIPPED | not read |
| D6.5 | no | F4: `grep -c 'locator: "missing"' spec/*.yaml` -> 27 entries (band_frequencies 1, complex 1, czt_direct 4, czt_spiral 4, czt 4, frft 5, uncertainty 4, zoom_fft 4) |
| D6.6 | SKIPPED | not read |
| D6.7 | SKIPPED | not read |
| D6.8 | SKIPPED | not read |
| D6.9 | no | F4: PLAN.md line 21 says "No batches" and `czt_batch` is public (README.md lines 14 and 61) |
| D6.10 | SKIPPED | not run |
| D6.11 | SKIPPED | not run |
| D6.12 | SKIPPED | not run |
| D7.1 | SKIPPED | not run |
| D7.2 | SKIPPED | not run; tools/sverif/fresh_points.py does not call the crate |
| D7.3 | SKIPPED | not run |
| D7.4 | SKIPPED | the 3 `#[ignore` of tests/sverif.rs have reasons; the other folders were not searched |
| D7.5 | SKIPPED | not run |
| D7.6 | SKIPPED | not run |
| D7.7 | SKIPPED | `cargo mutants` was not tried |
| D7.8 | SKIPPED | tests/sverif.rs runs in 0.2 s; the other test binaries were not timed |
| D7.9 | SKIPPED | not run |
| D7.10 | SKIPPED | not run |
| D7.11 | yes | `tools/gate.sh` ends with `GATE GREEN`, exit 0. With TMPDIR inside target/ the package step failed ("current package believes it's in a workspace"), so TMPDIR and XDG_CACHE_HOME were set to folders outside the checkout |

## Findings

### F1 (grade C): `czt` returns Ok with NaN when an f32 sum leaves the range (D3.16, D3.19)

Input: x = 1000 samples of 1.0e36 (f32), start 0, step 0, m = 4. Expected: `Err(Overflow)` or a finite value (the exact sum 1e39 does not fit in f32; PLAN.md "Design": results that do not fit give Overflow). Actual: `Ok(())` and `out[0] = NaN + NaN i`. Test: `f1_czt_f32_sum_out_of_range_is_overflow` (ignored).

### F2 (grade C): `czt` returns Ok with NaN for x = [MAX, MAX] (D3.16)

Input: x = [f64::MAX, f64::MAX], start 0, step 0, m = 2. Expected: Overflow or finite output. Actual: `Ok(())` and `NaN`. Test: `f2_czt_max_samples_overflow` (ignored).

### F3 (grade C): `czt_direct` returns Ok with inf for x = [MAX, MAX] (D3.16)

Input: x = [f64::MAX, f64::MAX], start 0, step 0. Expected: Overflow or finite output. Actual: `Ok(())` and `out[0] = inf`. Test: `f3_czt_direct_max_samples_overflow` (ignored).

### F4 (grade B): docs

- Command: `grep -c 'locator: "missing"' spec/*.yaml` -> 27 entries without a locator (D6.5). PROVENANCE.md says the methods are "as recalled" (`read: none`).
- PLAN.md line 21 says "No batches", and `czt_batch` is public (D6.9).

### F5 (grade B): binding tests lack functions (D5)

Command: `grep -l "rm_czt_<name>" capi/tests/*` gives no file for `rm_czt_dtft_band_u`, `rm_czt_dtft_band_real_u` and `rm_czt_zoom_fft_u`. Command: `grep -rl "<name>" python/tests` gives no file for `frft_u`, `dtft_band_u`, `zoom_fft_u`. The functions exist in each binding; only the replay tests miss them.

### F6 (grade B): statements that could not be checked

The row CZT-SVERIF-FIX-4 closed D2.1, D2.2, D2.4, D2.7, D2.15 to D2.19, D3.1, D3.5, D3.6, D3.13 to D3.15, D3.17, D3.18, D3.21, D4.1 to D4.4, D4.8, D4.12 to D4.15 and D4.17 with tests in tests/sverif.rs. No new test fails, so no new `#[ignore]` was added. The list below is the list of the first check.

Every statement marked SKIPPED above: D1.3 to D1.6, D1.8 to D1.10, D1.14, D1.15, D2.1, D2.2, D2.4, D2.5, D2.7, D2.9, D2.15 to D2.19, D3.1, D3.4 to D3.6, D3.13 to D3.15, D3.17, D3.18, D3.20, D3.21, D3.24, D4.1 to D4.4, D4.8, D4.11 to D4.15, D4.17, D5.3 to D5.14, D5.16 to D5.20, D6.1 to D6.4, D6.6 to D6.8, D6.10 to D6.12, D7.1 to D7.10. Reason: the run had 40 minutes; the cause is not a missing tool except D7.7 (`cargo mutants` was not tried), D1.9 (no pinned upstream) and the binding runs that need the C library build.

## Tools

- mpmath 1.3.0: found. scipy 1.18.1 (upstream route X): found in a local copy; no download was tried.
- `cargo public-api`: missing; the `pub use` lines of src/lib.rs were read instead.
- `cargo llvm-cov --summary-only`: found. TOTAL: regions 97.48%, functions 100.00%, lines 99.64%. This is not correctness evidence.
- `cargo mutants`: not tried.

SVERIF: C 2026-12-26 c7cde15b8b488f721097b3ba6da1e5a52c9752af
