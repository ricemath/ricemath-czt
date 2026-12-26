KEY_TAIL: SVERIF-FIX-1-NONFINITE-OUTPUT
TITLE: Czt SVERIF fix 1: czt and czt_direct never return Ok with NaN or inf
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1, F2 and F3 of docs/sverif/report.md. `czt` (f32 sum 1e36 times 1000, and x = [MAX, MAX]) and `czt_direct` (x = [MAX, MAX]) return Ok with NaN or inf. Return `Error::Overflow` (or a finite result) in both functions, update their doc comments, and turn on the ignored tests `f1_czt_f32_sum_out_of_range_is_overflow`, `f2_czt_max_samples_overflow` and `f3_czt_direct_max_samples_overflow` in tests/sverif.rs. Files it may change: src/fast.rs, src/direct.rs, tests/sverif.rs, CHANGELOG.md. Do not change tests/fixtures/ or tests/common/. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given x = 1000 f32 samples of 1.0e36, when `czt` runs with start 0, step 0 and m = 4, then it returns `Err(Error::Overflow)` and `out` is unchanged (test f1 in tests/sverif.rs, no longer ignored).
2. Given x = [f64::MAX, f64::MAX], when `czt` runs, then it returns Overflow or a finite output, never Ok with NaN or inf (test f2).
3. Given x = [f64::MAX, f64::MAX], when `czt_direct` runs, then it returns Overflow or a finite output (test f3).
4. Given the sums that fit (1e30 times 1000 in f32 and f64), when `czt` runs, then the result is Ok and finite (test large_sums_that_fit_are_right in tests/sverif.rs).

KEY_TAIL: SVERIF-FIX-2-BINDING-TESTS
TITLE: Czt SVERIF fix 2: replay tests of the C and Python bindings cover each function
SIZE: m
DEPENDS_ON: none
TEXT: Finding F5 of docs/sverif/report.md. The replay tests of capi/tests/ miss `rm_czt_dtft_band_u`, `rm_czt_dtft_band_real_u` and `rm_czt_zoom_fft_u`; python/tests/ misses `frft_u`, `dtft_band_u` and `zoom_fft_u`. Add one test for each, with an error case, and no test of another function. Files it may change: capi/tests/, python/tests/. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the C library, when a test calls `rm_czt_dtft_band_u`, `rm_czt_dtft_band_real_u` and `rm_czt_zoom_fft_u` (f64 and f32) with fresh data, then the values equal the non-`_u` function and the variances are non-negative.
2. Given a bad `std_dev` (negative), when each of the three C functions runs, then the status is RM_CZT_STATUS_INVALID_INPUT.
3. Given the Python package, when `frft_u`, `dtft_band_u` and `zoom_fft_u` run on fresh data, then the values equal the non-`_u` function.
4. Given a negative `std_dev`, when each of the three Python functions runs, then `CztInvalidInputError` is raised with name `std_dev`.

KEY_TAIL: SVERIF-FIX-3-DOCS-PLAN-CITATIONS
TITLE: Czt SVERIF fix 3: PLAN.md names czt_batch and the spec citations have locators
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 of docs/sverif/report.md. PLAN.md line 21 says "No batches" while `czt_batch` is public. 27 spec citations have `locator: "missing"` and `read: none`. Change the PLAN.md sentence to say that `czt_batch` repeats one transform for rows of the same length and that there is no other batch. For each citation, read the free source that AGENTS.md section 1 permits and write the locator; when a source cannot be read, leave the entry and list it in the answer. Files it may change: PLAN.md, spec/*.yaml, docs/bibliography/. Limits: documents only. Run `python3 -I tools/bibliography.py --check` and `python3 -I tools/check_specs.py`. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given PLAN.md, when "Limits of the scope" is read, then it names `czt_batch` and does not say "No batches" alone.
2. Given spec/*.yaml, when `grep -c 'locator: "missing"' spec/*.yaml` runs, then the count is lower than 27 for each citation whose source was read, and each remaining entry is named in the answer.
3. Given the bibliography files, when `python3 -I tools/bibliography.py --check` runs, then it exits 0.

KEY_TAIL: SVERIF-FIX-4-SKIPPED-CHECKS
TITLE: Czt SVERIF fix 4: tests for the statements that the first check skipped
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6 of docs/sverif/report.md. Add tests to tests/sverif.rs for D2.1, D2.2, D2.4, D2.7 (f32), D2.15 to D2.19, D3.1 (czt_direct, czt_batch, `_u` functions), D3.5 and D3.6 (batch and `_u`), D3.13 to D3.15, D3.17, D3.18, D3.21 and D4.1 to D4.4, D4.8, D4.12 to D4.15, D4.17 of docs/sverif/dod.md. Every reference value comes from tools/sverif/fresh_points.py (add rows for czt_direct and `_u` functions there) or from a defining sum. A test that fails is marked `#[ignore = "SVERIF F<n>: ..."]` and listed in the report. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh oracle rows of czt_direct and the DFT case, when `czt_direct` runs in f64 and f32, then each value is within the fixture tolerance.
2. Given NaN and infinity in each float input of czt_direct, czt_batch and the four `_u` functions, when each runs, then it returns `InvalidInput` and leaves `out` unchanged.
3. Given a scratch one item too short for czt_batch and each `_u` function, when each runs, then it returns `Length` with the stated minimum.
4. Given random x, when linearity, Parseval, the impulse and the shift hold for czt, then the error is within the fixture tolerance.
5. Given the four `_u` functions, when `std_dev` is scaled by c, then the variances scale by c squared, and the variances equal the oracle sum.
