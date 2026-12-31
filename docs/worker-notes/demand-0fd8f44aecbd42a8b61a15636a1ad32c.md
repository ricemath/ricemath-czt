Read the repository rules and current guide/example checks.
Add task guides with Rust and Python examples from the existing API.
Extend the existing page checker to reject wrong example results.
Run focused page checks, Rust tests, fmt and clippy; leave the full gate to review.
Confirmed the existing guide checker and API rules. Plan: four task guides, Rust block tests and Python execution through the existing checker.
Added the failing Rust guide contract and wrong-result test before writing pages. The focused test build is running.
Four pages and index are written. First focused run found that the test runner relocates binaries; fix library lookup before rerunning Rust examples.
Rust examples and wrong-result rejection pass in 1.16 seconds; clippy passes. Python execution caught a wrong frft keyword; correcting it to the binding signature.
Fixed the Python call. Extended complex result assertions to cover real and imaginary parts, and marked guides for repository link checks.
Focused tests, Python examples, fmt, clippy and lint pass. Packaged-crate guard passes with no guides. Basics check found missing generated bibliography; run its normal generator and recheck.
