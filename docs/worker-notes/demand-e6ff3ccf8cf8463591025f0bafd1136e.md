Plan: add docs/benchmarks.md processor family, rustc, date, command, ratio range sentence.
Add ignored Rust test tests/benchmark_butterfly.rs (old loop copy, bit-equal check, print times).
Sync ratio range in README/CHANGELOG (unreleased only); Cargo.toml only if needed.
Run only focused tests, not full gate.
min1: wrote tests/butterfly_timing.rs (includes src/fft.rs by path). running timing.
min: docs written, timing 1.6-2.4 measured, clippy clean. next: doc test + commit
