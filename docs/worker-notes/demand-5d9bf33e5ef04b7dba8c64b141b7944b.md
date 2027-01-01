I will resolve the retained Python number forms review finding.
I will read the repository rules and trace the assistant description check.
I will preserve the existing number forms and add focused regression coverage if needed.
I will run focused checks only; the merge tests own the whole gate.
The assistant checker finds an internal helper exposed as pyrmathczt.is_float32. Added a regression check for unintended public functions; building the local C library before the focused Rust runner can execute Python contracts.
The C library built offline. The default affected-test selection collected zero Rust tests; retrying the named Rust integration test with --full to keep the explicit test selection.
The regression failed with the exact leaked helper name. Aliased the helper import to _is_float32 and updated its callers; rerunning all four existing Python contracts through the focused Rust integration test.
The focused Rust integration test passed all Python contracts. Both assistant catalog checks now pass with 10 functions and 20 questions. Python Ruff and lint standard v1 passed; checking remaining type, format and Clippy results.
Finished: the helper is private and the regression test passes. Generator freshness, assistant checks, Python and tools Ruff, mypy, cargo fmt, cargo clippy with -D warnings, and both lint standard checks passed. The full gate was not run, as required; merge tests must run it.
