Repair the reported Python typing and unused-code findings.
Keep number dispatch and public signatures unchanged.
Run focused number-form tests and the applicable lint checks.
Reproduced all eight typing errors. The focused test wrapper selects no Python tests; use direct unittest scripts.
Typing checks now pass. Number-form tests (9) and existing transform tests (17) pass; fix two new Ruff style findings.
All reported typing and unused-code findings are fixed. Pyright, Vulture, both Ruff configurations, mypy, format, Clippy, and lint checks pass.
The test wrapper treats Rust file paths as filters too. Retried with the existing Rust test function name, which invokes all four Python test scripts.
The wrapper still collects zero tests with a function filter. Direct number-form and fixture scripts pass; final package and static checks are running.
Complete: 9 number-form tests, 17 existing transform tests, and 3 wheel tests pass. Assistant and generator checks pass. Static checks are clean. The full gate remains for merge tests, as required.
