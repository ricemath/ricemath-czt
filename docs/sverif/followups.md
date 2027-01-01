# SVERIF follow-ups after recheck 6

Date: 2027-01-01. Evaluated base: `589631be6912f3c8f23dea78da1d7a4bcc8632d5`.
Grade B. F4 and F6 remain open. The report records the current evidence.
The task plan, original criteria and source permissions are unchanged.

## F4: source limits (grade B)

| Statements | Reason still open | Evidence needed to close |
|---|---|---|
| D1.9 | No permitted pinned SciPy documentation copy is present. | A permitted pinned documentation copy and an inventory checked against the fixed scope. Keep upstream code excluded. |
| D6.4, D6.5 | All 27 spec locators remain unresolved and unread. Eighteen entries cite absent paper texts. Seven cite excluded Wikipedia sources. Two describe local definitions. | Verify locators from permitted paper texts. Keep excluded sources excluded. Resolve the local-definition cases with the owner; do not invent citations. |

The source inventory contains only the CI template. Bibliography consistency
passes but proves no source read or locator. These source limits keep grade B.
They do not require an external-input request to record the current verdict.

## F6: criterion limits and remaining checks (grade B)

| Statements | Reason still open | Evidence needed to close |
|---|---|---|
| D1.8 | The original only-libm clause omits the shared num_core crate permitted by AGENTS.md. | An owner decision on that clause. Keep the permitted dependency. |
| D5.12, D5.14 | Pure Go passes a bounded comparison with negative controls. The original criteria require literal bit equality with Rust and cgo. | Checked bit comparisons or an owner decision on the original clauses. A bounded replay does not establish bit equality. |
| D7.3 | The transform budget-order checks pass. Uncertainty, statistical, binding and extension budgets still lack complete order checks or derivations. | Prove ordering or derive each retained budget. Include component variances, amplitude/phase, statistical spread and scale floors. Do not widen a tolerance or change a fixture. |
| D7.10 | Added independent extension references strengthen boundary coverage. The current Perl replay cannot load FFI::Platypus. The VB build passes, but its runtime exits 139 when mapping dependency JSON (error 22). Existing same-library and related-call tests still use those results as their only numeric reference. | Run the Perl reference test with its required dependency and resolve the VB runtime mapping failure and rerun before claiming a passing replay. Account for each retained test against the literal reference rule. A separate passing oracle test does not make a forwarding comparison independent. Keep property and ABI evidence labelled as such. |

D6.10 is closed by the indexed document audit and its mutation controls.
D6.12 is closed for binding source examples in normal tests, including the
three generated JavaScript number-form examples. Controlled fetch under Node
does not establish a real browser deployment. Octave exercises the shared MEX
gateway; no separate MATLAB runtime or live Office host was checked.

F1, F2 and F3 stay closed. Their stronger regression requires Error::Overflow.
F5 stays closed: all 21 C contract and 9 extension tests pass, and all 17 Python
tests pass. The fresh binding regression checks 640 rows per numeric surface
and shared invalid inputs in both precisions.

## Merge validation

D7.11 and task criterion 3 await the current-base full gate in merge tests.
Session rules prohibit running tools/gate.sh locally. Historical GATE GREEN
results do not certify this base. This pending check is not a reported gate
failure and needs no implementation repair in this task.
