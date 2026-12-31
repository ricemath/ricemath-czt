# SVERIF follow-ups after recheck 5

Date: 2026-12-31. Evaluated base: `516832ecaa886dcfd3caae4bd88ed64690bdb552`.
Grade B. F4 and F6 remain open. The report gives the executed evidence.
This file replaces the obsolete repair ledger. It does not change the task plan,
original criteria, implementation, fixtures, or source permissions.

## F4: source limits (grade B)

| Statements | Open work and reason | Evidence needed to close |
|---|---|---|
| D1.9 | No permitted pinned SciPy documentation copy is present. The upstream public inventory and exclusions remain unverified. | A permitted, pinned documentation copy and an inventory checked against the fixed scope. Do not read upstream implementation code. |
| D6.4, D6.5 | All 27 locators remain missing and unread. Eighteen entries cite absent paper texts. Seven cite excluded Wikipedia sources. Two describe local definitions. | Verify locators from permitted public paper texts. Keep excluded sources as limits unless a permitted source establishes the formula. State the local grid definition and constructor rule without inventing a paper locator. |

The source inventory contains only the CI template. Bibliography consistency
passes but proves no page, equation or read status. Excluded sources cannot be
used to close the finding. This limit keeps grade B. No paid standard is needed.
No new external input is required to record this recheck verdict.

## F6: coverage and policy gaps (grade B)

| Statements | Open work and reason | Evidence needed to close |
|---|---|---|
| D1.8 | The original only-libm clause omits the shared num_core crate that AGENTS.md permits. The current tree includes libm 0.2.16 and ricemath-core 0.1.3. | An owner decision on the obsolete clause. Do not remove a permitted dependency to satisfy old wording. |
| D5.12, D5.14 | Pure Go passes an explicit empirical bound against Rust and mpmath, with negative controls. The original criteria require literal bit equality. Different elementary functions do not establish that claim. | A checked bit comparison that meets the original requirement, or an owner decision on that requirement. This recheck does not change it. |
| D6.10 | repaired: `tools/check_document_names.py` reads the document inventory and resolves API names against each language. JavaScript names include exported classes, interfaces and type aliases. It checks machine forms and states exclusions with reasons. The 22-page pattern check stays. | `mw-test --full tests/binding_documentation.mjs`: all six checks pass, including the document audit and Rust test `documents_use_existing_names_and_no_machine_references`. The controls accept declared `CztError` and reject absent or removed names. |
| D6.12 | repaired: all C page blocks run in `tools/check_c_page.py`; all Python blocks run in `python/tests/test_czt.py`; all JavaScript blocks run in `wasm/tests/package.mjs`. These are normal gate entry points. Go example tests stay. | `mw-test --full tests/binding_documentation.mjs`: all six checks pass. Real browser HTTP, MIME, CORS and engine checks remain open. Controlled Node fetch does not close them. |
| D7.3 | The specs provide no numeric upper bound. Fixed property budgets and fresh-point padding have no proved ordering against every fixture rule. | A justified ordering for every retained test budget. A passing replay or an unrelated citation does not establish it. Do not weaken a check. |
| D7.10 | C, Python, pure Go and cgo numeric outputs have independent fresh evidence. Other extension tests still use same-library or related-call references. | Independent extension variance and phase references at each remaining boundary listed below. Preserve the distinction between boundary properties and independent mathematics. |

D7.10 retains these named boundaries: Fortran and COBOL shims; Java, C#, R,
Excel and XLL extensions; Perl extension properties beyond its separate sums;
Ada extension properties; MATLAB/MEX, Kotlin, PHP, Swift and VB extensions;
and wasm extension phase calls beyond its existing fixture and variance-sum checks.
Their four fixture transforms do not independently establish these extensions.

D5.20 is closed for shared invalid inputs on C, Python, pure Go, cgo and wasm
in f32 and f64. Python and wasm own scratch, so no short-scratch public call
exists there. This is an API limit, not an absent executable error case.
Empty input supplies their common Length case. The five-surface table passed.
F1, F2, F3 and F5 remain closed with freshly executed evidence.
The stricter overflow regression requires Error::Overflow in all three cases.

## Merge validation

D7.11 and task criterion 3 await the current-base full gate in merge tests.
The task explicitly forbids a local whole-gate run. Historical GATE GREEN
results do not certify this base. This pending merge check is not an assertion
that the gate failed, and it does not require an implementation repair here.
