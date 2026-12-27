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
