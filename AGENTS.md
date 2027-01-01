# AGENTS.md: rules for every agent and person working in this repository

Read `PLAN.md` first.

## 1. Sources

1. Read only the sources that `PROVENANCE.md` permits. Before you add a source, check its licence and add it.
   Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures.
2. FFTW and every other GPL code: do not read or copy it.
3. Write the code new from the mathematics. The Rust library depends on `libm` only, and it may also depend on the shared number crate (alias `num_core`), the checked copy in vendor/generated/num-core/.
4. Code, comments and documents name no build machine, no development branch and no person other than the
   copyright holder and the authors of cited sources.

## 2. Fixtures

1. `tools/oracle/gen_fixtures.py` makes `tests/fixtures/`. Never type or change a fixture value. A row does not
   change `tests/fixtures/`, `tests/common/` or `tools/oracle/`.
2. When a fixture looks wrong, do not change the test to pass: say so in the answer with the evidence.
3. In a test file write `#[cfg(test)]` before `mod common;` and before each helper function: the lint rules for
   tests then apply to them. The gate does not run the generator. The generator does not call the crate.

A new public function comes with its entry in `docs/bibliography/functions.toml` and its method section in `docs/methods/`. `python3 -I tools/bibliography.py --check` must pass; `--write` makes the generated files. See `docs/bibliography/README.md`.

## 3. File set of a row

1. A function row edits its module in `src/`, its test in `tests/`, the `mod` and `pub use` lines of
   `src/lib.rs`, the function list of `README.md` and `CHANGELOG.md`. A row text can name more files.
2. A new file goes in a folder, not in the repository root. At most 30 new files in a row.
3. Start with the failing test.

## 4. Quality

1. Lint standard v1 (`tools/lint/`) applies: no `#[allow]`; an exception is `#[expect(..., reason = "...")]` with
   its count in `tools/lint/baseline.txt`. Do not weaken the lint tables.
2. Each public function has a doc comment with its rule, its errors and a tested example.
3. No `unsafe`, no panic, no allocation in `src/`. `capi/` uses `unsafe` only at the C boundary, each time with a
   `// SAFETY:` comment.
4. `tools/gate.sh` must end with `GATE GREEN`. It needs no network.
5. Do not publish, push or tag. Each language is a directory of this repository.
6. Write documents in short, simple sentences (ASD-STE100).
7. The Perl dist `perl/` (Math::RiceMath::Czt) binds the C library with FFI::Platypus (its only runtime dependency; tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 30 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.
8. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `CZT`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 30 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.
10. The MATLAB/Octave functions (`ricemath.czt`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 30 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.
11. The Ada crate `ada/` (`ricemath_czt`, Ada 2022, generic over a float type) returns errors as values; Ada rows edit only `ada/` and the Ada steps of `tools/gate.sh` (the document row also `docs/ada.md` and `README.md`), add at most 8 new files (a package is one spec and one body), keep the Ada steps green with every tool required (no skip), and write a lint exception only as `pragma Annotate (GNATcheck, Exempt_On, "<rule>", "<reason>");` or `--  style exception: <reason>`.
9. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `go/README.md` and `README.md`), may add up to 30 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum.
10. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 30 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.
11. The COBOL directory `cobol/` (GnuCOBOL 3 or later) holds copybooks of the C header, tests that call the static C library with `CALL`, and one C shim for the calls that GnuCOBOL cannot make; COBOL rows edit only `cobol/` and the COBOL step of `tools/gate.sh` (the document row also `README.md`), add at most 30 new files, and keep the COBOL step green with `cobc` required (no skip).
12. `tools/check_language_functions.py` compares each language folder with the C header; a row that adds a function to the header or removes one from a language reruns it, and an exception goes only in `docs/language-coverage.md` with a real reason.
13. The folders `kotlin/`, `php/`, `swift/` and `vb/` each hold their package, its tests, its page and its own `gate.sh`; a task of one language changes only its folder and its generator in `tools/`.

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.

A Rust test that reads a joined file gets the text at run time from `python3 -I tools/parts.py --show NAME` (`std::process::Command`, `current_dir` `CARGO_MANIFEST_DIR`); it uses no `include_str!` and no `read_to_string` of a joined file, so `cargo test --offline` also passes in a fresh clone.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio`
(integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to
src/generated/ and the list to docs/number-forms/MODULE.tsv. Edit only the columns formula, example and reason of that list. Never
edit a generated file. When you change a public function, run `--write` for its module, then `--join` when
docs/number-forms.tsv exists.
In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal.
A task that adds a source file with new functions adds its path to tools/exact_scope.txt.
