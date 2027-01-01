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
| D7.3 | Repaired in part. Checked transform budgets now follow fixture rules. Other retained budgets still lack proof. See the D7.3 evidence below. | Complete the order checks or operation-count derivations for every retained budget. |
| D7.10 | repaired: independent variance and phase references now cover Excel, XLL, MATLAB/MEX through Octave, Kotlin, PHP, Swift and VB, plus both wasm phase precisions. Prior boundary evidence stays. | `mw-test tools/sverif/extension_references_2.mjs`: 9 checks pass, including both fixture byte replays. See the D7.10 evidence and host limits below. |

D7.3 evidence for the budget-order repair:

`mw-test tools/sverif/budget_order.mjs` passed both Node checks. The Rust
targets passed 4 budget tests, 9 property tests, 4 fast tests, 5 spiral tests,
65 SVERIF tests, and 4 zoom tests. Focused Clippy passed with warnings denied.
The full gate is reserved for merge validation.

- `tests/budget_order.rs::each_function_and_size_uses_its_fixture_rule`
  compares both types, rectangular sizes, and scales below one. The rules come
  from `tests/direct.rs`, `tests/fast.rs`, `tests/spiral.rs`, and `tests/zoom.rs`.
  The fractional and band value rules follow `spec/frft.yaml`: the CZT rule
  applies to those functions. This is a test-policy relation, not an algorithm
  error bound.
- `tests/budget_order.rs::widened_budget_copy_fails_and_names_the_function`
  rejects the next larger f64 budget. `tools/sverif/budget_order.mjs` also
  compiles an unchanged helper copy and a copy with twice the fast multiplier.
  The first copy must pass. The second must fail and name
  `copied_czt_property_budget_order`.
- The transform branch of the fresh replay has no extra input-count padding.
  It uses the direct, fast, spiral, or zoom rule for the actual input and output
  lengths. The frequency grid uses `4 epsilon high`, with no unit scale floor.
  Fixed transform tolerances in `tests/properties.rs` now use checked budgets.
  Fast/direct and zoom-bin regressions retain their old absolute caps as well.
- This does not close all of D7.3. `spec/uncertainty.yaml` says `fixture: none`.
  It gives no fixture rule for component variances or amplitude and phase.
  Their retained fresh padding and fixed property tolerances still need an
  operation-count derivation. Statistical spread tests need a separate
  statistical argument. No transform multiplier proves these bounds.
- Other retained SVERIF budgets and the extension and binding budgets in the
  report inventory still need order checks or derivations. This repair does
  not certify them. No tolerance or fixture was widened. No check was removed.
  Thus the finding cannot be marked fully repaired by this evidence.

D7.10 repair: Fortran, COBOL, Java, C#, R, Perl and Ada now read the
independent extension rows in `tests/sverif/generated/fresh_points.tsv`.
`tools/sverif/fresh_points.py` uses mpmath at 50 digits. It sums each kernel
and its component variance terms. It uses first derivatives for amplitude
and phase uncertainty. It never calls this library for expected results.
The tool appends 20 real-band rows and preserves all prior numeric rows.
Its `--check` mode compares the full generated bytes with the stored fixture.

`mw-test tools/sverif/extension_references.mjs` runs the seven language
replays and the byte check. All nine checks passed after an offline release
build of the C library (`cargo build --offline --release -p ricemath-czt-capi`).
The focused driver completed in 47 seconds. The Rust fixture
consumers passed all 65 tests. Each language compares 20 rows of each of
`czt_u`, `frft_u`, `dtft_band_u`, `dtft_band_real_u`, `zoom_fft_u`, and
`amplitude_phase_u`. The tests check values, both component variances,
covariance, amplitude uncertainty and phase uncertainty. Fortran, COBOL,
Java, C#, Perl and Ada use f64 and f32. R exposes doubles only.
The COBOL f32 calls use its scalar-pointer shims. Its phase calls use the
struct-by-value shims in both precisions. All seven boundaries ran here.

The same-library comparisons remain boundary and property checks. They
are separate from this mathematical evidence. No library result changed.
No existing tolerance was widened. This repair does not prove the retained
budgets in D7.3. The full gate remains a merge check.

D7.10 repair for the second group: Excel, XLL, MATLAB/MEX, Kotlin, PHP,
Swift and VB now read independent mpmath references for all five variance
transforms and amplitude/phase uncertainty. Kotlin, PHP, Swift, VB and the
MEX gateway test f64 and f32. Excel and XLL expose doubles. Each reads 20
rows per extension. The wasm package reads all 20 amplitude/phase rows in
both precisions, in addition to its existing fixture and variance-sum checks.

`mw-test tools/sverif/extension_references_2.mjs` passed all 9 checks with
no skipped tests in 99 seconds. Each check took less than one minute.
The C and wasm artifacts were built offline first. XLL ran under Wine with
a prepared prefix supplied in `WINEPREFIX`. A new local prefix timed out
during startup; that attempt did not provide evidence. The prepared-prefix
run passed all 120 independent XLL rows and the existing harness checks.
Swift passed its XCTest suite, including the new reference test. Octave ran
the compiled MEX gateway. MATLAB itself was not available; this evidence
covers the shared gateway and wrappers under Octave, not a separate MATLAB
runtime. Node ran the Excel custom functions over wasm. A live Office host
was not part of this check.

The general rows come from `tools/sverif/fresh_points.py`. Excel accepts one
scalar uncertainty. Its rows come from `tools/sverif/scalar_extensions.py`,
which uses the same 50-digit defining sums with equal component uncertainties.
Its output is `tests/sverif/generated/scalar_extensions.tsv`. Both tools
have a byte-for-byte `--check` replay, and both passed in the focused driver.
The general fixture bytes did not change in this repair. The prior seven
language references remain intact. Same-library checks remain boundary
properties. No library result or existing tolerance changed. This evidence
does not close D7.3 or replace the full gate required at merge.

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
