KEY_TAIL: SVERIF-FIX-R4-1-SPEC-LOCATORS
TITLE: Czt SVERIF recheck 4 fix 1: verify the 27 spec locators
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 (D1.9, D6.4, D6.5). No ignored test applies. Permitted source copies are still absent from docs/sources/. Add them (owner supplied) and verify the 27 locators, or keep each reason. Files it may change: spec/*.yaml, docs/sverif/report.md, docs/sources/, src/ doc comments only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the 27 entries with locator missing, when a permitted source is read, then each entry gets a verified locator or a reason in docs/sverif/report.md.
2. Given the source register, when `python3 -I tools/bibliography.py --check` runs, then it prints `bibliography register ok`.

KEY_TAIL: SVERIF-FIX-R4-2-BINDING-BIT-EQUALITY
TITLE: Czt SVERIF recheck 4 fix 2: Go bit equality and error table
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6 (D5.12, D5.14, D5.20, D7.10). No ignored test applies. Decide and test the pure Go bound against Rust, add the wasm error comparison to the five-surface error table, and name each remaining D7.10 exclusion. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given 20 fresh oracle points per function, when pure Go runs them, then results match Rust bit for bit or within a stated and tested bound.
2. Given an invalid call, when each of the five surfaces runs it, then the error kind matches in a table in the report.
3. Given the D7.10 statement, when the report is read, then each exclusion is named or closed with evidence.

## Repair ledger: CZT-SVERIF-FIX-OPEN-FINDINGS

This ledger supersedes the two followup rows above. It reports proof or a
reason for every open finding and each retained no/SKIPPED statement.
No grade is assigned. No original verification criterion is changed.

| Finding or statement | Disposition and proof or reason |
|---|---|
| F1, F2, F3 | repaired before this task; the enabled overflow regressions remain in tests/sverif.rs. |
| F5 | repaired before this task; C contracts and fresh binding checks remain enabled. |
| F4; D1.9 | Cannot close the upstream inventory in this repository: no permitted pinned upstream documentation copy is present. |
| F4; D6.4, D6.5 | Cannot verify the 27 locators here. The report lists all entries: 18 absent paper texts, seven excluded web sources, two local definitions. No source was invented or marked read. `python3 -I tools/bibliography.py --check` passes. |
| F6; D5.12, D5.14 | repaired as an explicit bounded contract, not literal bit equality. `fresh_points_bindings_match_rust_and_oracle` checks 20 fresh points per entry point and precision against Rust and mpmath. The unchanged limit and its reason are in the report. Both precisions reject a deliberately displaced component. The original exact-bit claims remain unsupported. |
| F6; D5.20 | repaired for the shared invalid calls by the same test and tools/sverif/errors.mjs. The report has the five-surface error table. Short scratch is excluded only for Python and wasm because those public APIs allocate it internally. |
| F6; D5.6, D5.11, D5.13, D5.18 | repaired by the existing fresh regression; this task extends the Go error checks to f32 and to empty input in both precisions. |
| D6.10 | Cannot close the broad semantic name audit with the existing four-page and pattern evidence. The report names the retained scope. |
| D6.12 | Direct snippets have prior execution evidence. Real browser serving and permanent integration of every README block remain unverified. A Node run cannot establish browser-engine, MIME, or CORS behavior. |
| D7.3 | The report gives each limit and its reason. The strict fixture/spec ordering remains unproved because the specs have no numeric upper bound and the fixed property budgets have no established ordering. No tolerance was weakened. |
| F6; D7.10 | The report names each retained binding extension variance/phase exclusion and separates property evidence from numerical reference evidence. These checks remain unproved at those boundaries; Rust oracle coverage alone cannot close them. |
| D7.4 | repaired before this task: no ignored SVERIF test remains to enable. |
| D7.11 | The full gate is a merge check. This run does not claim a new GATE GREEN result. |

Focused validation: `mw-test tools/sverif/bindings.mjs` runs the Rust binding
regression and requires exactly one passing test. It rejects an empty run.
`mw-test tools/sverif/errors.mjs` runs the wasm error probe separately.
The repair changes verification and its documentation, not numerical results.
The wasm negative control failed as required; the restored binding run passed
in 2.25 s. The report also names the unverified MATLAB/MEX, Kotlin, PHP, Swift,
and VB extension boundaries. Clippy, formatting, and bibliography checks passed.
