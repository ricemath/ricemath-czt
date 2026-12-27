KEY_TAIL: SVERIF-FIX-R2-1-CITATIONS-DOCS
TITLE: Czt SVERIF recheck fix 1: close citation and public doc gaps
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 and the document part of F6 in docs/sverif/report.md. D6.9 is closed; do not change the plan. D6.4 and D6.5 still fail: 27 spec locators are missing. Check D1.9 and D6.1 to D6.8, D6.10 to D6.12. No ignored numerical test applies. Use only sources permitted by PROVENANCE.md. Read a source before recording a locator. Keep unread sources marked unread; never invent a locator. If a source is unavailable, record the missing input. Files it may change: PROVENANCE.md, spec/*.yaml, docs/bibliography/, docs/methods/, docs/sverif/report.md, docs/c-api.md, wasm/js/README.md, go/README.md, python/README.md, src/*.rs (doc comments only).
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the 27 missing spec locators, when permitted sources are read, then each checked citation has a source and a verified locator, and each unresolved citation is listed with a reason in docs/sverif/report.md.
2. Given public function docs, when their rules, units, ranges, f32 behavior, errors and scratch lengths are checked, then each gap in D6.1 to D6.8 has evidence or a stated correction; Rust examples pass under `cargo test --offline --doc`.
3. Given the source register, when `python3 -I tools/bibliography.py --check` runs, then it exits 0 with `bibliography register ok`.
4. Given binding docs and permitted upstream documentation, when D1.9 and D6.10 to D6.12 are checked, then the report names each checked surface and each unresolved exclusion or example.

KEY_TAIL: SVERIF-FIX-R2-2-NUMERICAL-EDGES
TITLE: Czt SVERIF recheck fix 2: prove the remaining numerical checks
SIZE: m
DEPENDS_ON: none
TEXT: The numerical part of F6: D2.5, D3.4, D3.20, D3.24, D4.11. The layout and downstream sealing checks passed in the recheck. Add the missing large-phase oracle case, a complete empty-output table, Write error evidence, a bounded fuzz loop and f32 round trips for every n in 1..64. No ignored test remains to enable. If a new test finds an implementation fault, keep the reproducer and report it; do not fix implementation code in this row. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given Complex and Float, when layout and downstream sealing checks run, then tests/sverif.rs proves the C layout and const constructor, and a downstream Float implementation fails to compile for the sealed-supertrait reason.
2. Given n = 4096 and 65536 with step near 1, when fresh mpmath values are replayed in tests/sverif.rs, then the phase agrees within the fixture tolerance; the generator supplies every oracle digit.
3. Given every public transform, when an empty out and a bounded set of invalid inputs are tried, then tests/sverif.rs checks documented behavior and reports no panic; Write is tested or its lack of a callable return path is documented.
4. Given every n in 1..64, when fractional forward and inverse transforms run for f32 and f64, then tests/sverif.rs proves each round trip within the fixture tolerance.

KEY_TAIL: SVERIF-FIX-R2-3-BINDING-COMPARISONS
TITLE: Czt SVERIF recheck fix 3: complete binding comparisons and null checks
SIZE: m
DEPENDS_ON: none
TEXT: The binding part of F6: D5.4, D5.6, D5.11 to D5.14, D5.16, D5.18 and D5.20. F5 is closed; retain its passing tests. Add the missing per-export C null checks, 20-point per-function comparisons and the five-surface error table. Check exact numeric equality separately from exception hierarchy and metadata. No ignored test remains to enable. Files it may change: capi/tests/, wasm/tests/, go/*_test.go, go/cgo/*_test.go, python/tests/, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each C export and each required nonempty buffer pointer, when that pointer is null, then capi/tests/contract.rs proves NULL_POINTER without a crash or output change.
2. Given at least 20 fresh points per function, when C, pure Go, cgo and Python are compared with Rust in both supported types, then the binding test suites prove the required bit equality and list any discrepancy.
3. Given NaN start, short work space where exposed, and an overflowing spiral, when C, wasm, pure Go, cgo and Python run, then their tests prove a table of matching error kinds; wrapper-managed work space is identified explicitly.
4. Given each binding error hierarchy and scratch-length boundary, when its contract tests run, then Go kind access, Python inheritance and None cases match D5.11, D5.16 (D5.17 already passes), or the report retains a specific failing check.

KEY_TAIL: SVERIF-FIX-R2-4-TEST-AUDIT
TITLE: Czt SVERIF recheck fix 4: finish the test evidence audit
SIZE: m
DEPENDS_ON: none
TEXT: The test-audit part of F6: D7.3, D7.7, D7.8 and D7.10. D7.1 and D7.6 passed. Record tolerance sources, independent references, per-binary timing and a bounded mutation check. The fresh oracle set currently has 42 rows, below the D2 section target of 20 points per function and type. No ignored test remains to enable. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Do not change tests/fixtures/, tests/common/ or tools/oracle/. Run any mutation experiment in an isolated copy under target/; leave tracked implementation files unchanged.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the original fixture generator, when it is run with output redirected to temporary storage, then its values reproduce the committed fixtures without editing tests/fixtures/.
2. Given every numeric test, when tolerances and references are audited, then docs/sverif/report.md traces each tolerance to its rule and names each independent reference and both-type test.
3. Given fresh oracle rows, when the SVERIF suite replays them, then at least 20 points per numeric function and type are checked without fixture duplication.
4. Given sign, grid-denominator and start/step mutations in an isolated copy, when focused tests run, then each mutation is detected or retained as a specific test gap in docs/sverif/report.md.
5. Given each test binary, when timed in release mode, then each completes in under one minute and each new individual test completes in under five seconds.

KEY_TAIL: SVERIF-FIX-R2-5-LOCAL-PACKAGE-GATE
TITLE: Czt SVERIF recheck fix 5: run package tests with local temporary folders
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6, D7.11. With TMPDIR under target/sverif-tmp, the unpacked published crate inherits the enclosing checkout workspace. Cargo reports that the current package believes it is in a workspace when it is not. The required gate exits 1 before the remaining language checks. No ignored numerical test applies. Fix the package-test isolation without changing the published payload, weakening a check or using an external temporary folder. Files it may change: tools/gate.sh, tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given TMPDIR under target/sverif-tmp and XDG_CACHE_HOME under target/sverif-cache, when the unpacked crate is tested, then it runs as a standalone package without an enclosing-workspace error; tests/sverif.rs covers the package isolation rule.
2. Given npm cache under target/sverif-cache/npm as well, when the full tools/gate.sh runs, then it exits 0 and its last line is GATE GREEN, with every existing check retained.
