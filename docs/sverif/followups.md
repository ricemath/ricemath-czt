KEY_TAIL: SVERIF-FIX-R3-1-SPEC-LOCATORS
TITLE: Czt SVERIF recheck 3 fix 1: verify the 27 spec locators
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 (D6.4, D6.5) and D1.9. No ignored test applies. Add permitted source copies and verified locators for the 27 spec entries, or list each unresolved entry with its reason. Files it may change: spec/*.yaml, docs/sverif/report.md, docs/sources/, src/ doc comments only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the 27 entries with locator missing, when a permitted source is read, then each entry gets a verified locator or a reason in docs/sverif/report.md.
2. Given the source register, when `python3 -I tools/bibliography.py --check` runs, then it prints `bibliography register ok`.

KEY_TAIL: SVERIF-FIX-R3-2-BINDING-FRESH-POINTS
TITLE: Czt SVERIF recheck 3 fix 2: 20-point binding comparisons
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6 (D5.6, D5.11 to D5.14, D5.18, D5.20, D7.10). No ignored test applies. Add per-function comparisons of 20 fresh oracle points for the C, Go and Python bindings, and the error-variant exercise for Go. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given 20 fresh oracle points per function, when each binding runs them, then results match the Rust values within the stated tolerance.
2. Given each Go error variant, when it is triggered, then errors.Is or the typed error matches.

KEY_TAIL: SVERIF-FIX-R3-3-DOC-EXAMPLES
TITLE: Czt SVERIF recheck 3 fix 3: check binding examples and exclusions
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6 (D6.10, D6.12). No ignored test applies. Run the C uncertainty, Node browser, error and uncertainty snippets and the Python README snippet, and name each unresolved exclusion. Files it may change: docs/sverif/report.md, README snippets only if a snippet is wrong and the owner agrees. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each listed snippet, when it runs, then it exits 0 or the report names the failure.
2. Given the binding pages, when scanned for machine paths and development names, then none is found.
