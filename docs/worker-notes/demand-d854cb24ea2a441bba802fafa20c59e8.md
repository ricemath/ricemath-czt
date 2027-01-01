Repair the reported Python typing and unused-code findings.
Keep number dispatch and public signatures unchanged.
Run focused number-form tests and the applicable lint checks.
Reproduced all eight typing errors. The focused test wrapper selects no Python tests; use direct unittest scripts.
Typing checks now pass. Number-form tests (9) and existing transform tests (17) pass; fix two new Ruff style findings.
