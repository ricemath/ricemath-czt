# Changelog

## Unreleased

<!-- parts -->
- C#: `csharp/pack.sh` builds the package `RiceMath.Czt` and replays the fixtures from that package. `.github/workflows/nuget.yml` uploads the artifact `nuget-package`. This repository does not upload the package.
- The first C# example shows the output of its program (three ones, not six). A test of `csharp/tests` checks the page against `csharp/examples/first_spiral.cs` and its output.

- Pages for Kotlin, PHP, Swift and Visual Basic (packages in preparation), the new Languages line, and four gate steps.
- The C shared library names itself (SONAME on Linux, install name on macOS), so a program that links with it finds it where it is installed, not in the build folder.

- `czt` and `czt_direct` return `Error::Overflow` when a result is not finite (SVERIF F1, F2, F3); `out` is then unchanged. The tests for these findings are no longer ignored.

- User pages: each page has the language line, the footer with the licences and the mark `<!-- user-page -->`; the Go page is now `go/README.md`; `docs/pages/under-construction.md` names the languages with no package yet. `tools/check_pages.py` checks the form of each page, `tools/gen_pages.py` writes it, and both run in the gate. The README has Install, Quick start, Functions and Release notes.
- Platform runs: the binfmt version step reads the version from standard output and standard error (`2>&1`), and prints the whole text when no version is found. A test runs the step with docker stand-ins.
- Platform runs: the Alpine job finds the .crate file with globbing on (`set +f`), and the emulated job registers binfmt emulators and checks that the version is 8 or later before the tests. A test checks both.

- The gate and the platform runs test the unpacked crate package; tests of the repository itself are not in the package.
- Python type check (mypy) passes on pyrmathczt; tools/gate.sh now fails, naming mypy, when mypy is missing.

- `tools/check_language_functions.py` fails the gate when a language folder lacks a function of the C header; the exceptions are in `docs/language-coverage.md`, and `--self-test` removes one function from a copy and expects the check to name it.
- `tools/gate.sh`: when the Ada gnatcheck step fails, it prints each finding (file, line, column and rule text) from `gnatcheck.out`, and it deletes an old `gnatcheck.out` first.
- Excel (`excel/`): a coverage test reads the C header and fails when a function has no Excel function and no reasoned exception. `dtft_band_real` and `dtft_band_real_u` are exported already. Open: `czt_direct` has no Excel function (not in this task's list).
- `excel-xll/`: `CZT.DTFT_BAND_REAL` gives the band transform of one column of real samples, with a replay test and a C bit check. `CZT.DTFT_BAND_REAL_U` gives the variance of each output, with a C check. The replay test has no row for it yet.
- `perl/`: `dtft_band_real` and `dtft_band_real_u` are in the module already. The docs name that they have no replay test; the coverage test is their proof.
- The test and wheel workflows call `platform-tests.yml` and `platform-wheels.yml` of this repository, and a test checks every `uses:` line.
- `spec/`: one spec file for each public function (source, formula, range, citations, validation), checked by `tools/check_specs.py`.
- `examples/validation_report.rs` makes `docs/validation-report.json`, the measured error of each fixture function; the gate makes it again and compares.

## 0.1.0 - 2026-12-24

- Faster fast transform: the sine and cosine of the twiddles are computed once per 64 twiddles, not once per butterfly. The results are bit-identical.
- `cobol/`: GnuCOBOL copybooks and CALL examples for all C functions in both precisions, with a pointer entry shim for the calls GnuCOBOL cannot make, fixture and C-result tests, and a user page.
- `fortran/`: iso_c_binding module for all C functions in both precisions, with optional uncertainty and status errors.
- Prebuilt C library archives for Linux, macOS and Windows (x86_64 and aarch64) on each `v*` or `c-v*` tag.
- `java/`: Maven jar `com.ricemath:ricemath-czt` with the C library for six platforms, and the workflow `maven.yml` that publishes on a `v*` tag.
- `frft` and `frft_inverse`: fractional Fourier sums and the inverse DFT.
- `dtft_band`: a spectrum in cycles per sample for real or complex input.
- `czt_batch`: consecutive rows share chirps and the kernel FFT.
- `czt_u`, `zoom_fft_u`, `frft_u` and `dtft_band_u`: exact component variances and covariance with fast squared kernels.
- `amplitude_phase_u`: first derivative estimates with a flag for unresolved outputs.
- `wasm/`: bindings, declarations and tests for all new functions. Fourier calls also accept optional `stdDev`.

- `python/`: local Python package `pyrmathczt` over the C library, with type hints, error classes and fixture replay.

- `wasm/`: local JavaScript and TypeScript package `@ricemath/czt`, with f32 and f64, fixture replay and error details.

- `czt_spiral`: sample a spiral with finite-power checks.

- `zoom_fft` and `band_frequencies`: sample a band of a real signal.

- `czt` and `czt_scratch_len`: the fast chirp z-transform by Bluestein's method.

- Seed: `czt_direct`, type `Complex`, the error type, the fixtures and the gate.

## Unreleased

- Platform runs: the Alpine job finds the .crate file with globbing on (`set +f`), and the emulated job registers binfmt emulators and checks that the version is 8 or later before the tests. A test checks both.

- `spec/`: one spec file for each public function (source, formula, range, citations, validation), checked by `tools/check_specs.py`.
- `examples/validation_report.rs` makes `docs/validation-report.json`, the measured error of each fixture function; the gate makes it again and compares.

- `capi/`: C library `ricemath-czt-capi` with the header `capi/include/ricemath_czt.h` and `docs/c-api.md`.
