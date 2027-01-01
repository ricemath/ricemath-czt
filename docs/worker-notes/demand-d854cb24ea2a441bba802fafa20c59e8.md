Implement Python number-form dispatch from the checked form table.
Keep existing float behavior and generated bindings; add coverage and edge tests.
Run focused checks with mw-test; leave the full gate to merge tests.
Confirmed the form table and C ratio exports; Python uses ctypes with explicit precision today.
- 2027-01-01T02:07:07Z launcher: no commit for 61 s; 123 s elapsed. Files changed so far: execution record, python/tests/test_number_forms.py.
Added table-generated registrations and shared dispatch. mw-test treats Python paths as Cargo filters; add a focused Rust runner.
C library built offline. Added focused Rust runner for Python tests; checking dispatch and lint failures.
Focused runner caught a ratio sample-buffer mismatch in zoom_fft; kept sample buffers f64 and ratio scalars exact.
Initial contracts pass. Added per-function f32, ratio and integer coverage, NumPy dispatch checks, and Number types documentation.
Expanded tests found a test passing NumPy values to complex-only parameters; restricted scalar inference checks to real scalar signatures.
Updated language coverage for existing f32 variance exports. Plain fixtures and documentation examples now run in the focused runner.
Generator now writes the forwarding functions and signatures, not just registrations. Checking generated type hints and replay contracts.
Generated wrappers preserve documentation and runtime-resolvable type hints. Rechecking focused contracts after generation changes.
Focused tests and type checks pass. Final review checks fresh-clone test behavior, generated output, and all required lints.
Finished Python forms, generated wrappers, coverage, edge cases, and documentation. Focused tests pass; full gate remains assigned to merge tests.
