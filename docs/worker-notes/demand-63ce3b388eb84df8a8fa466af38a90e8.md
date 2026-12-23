# Worker notes: fixture results program

- Plan: add `wasm/examples/fixture_results.rs` (native, prints one `R` line per fixture row, f64 only, then `END n`).
- The test `wasm/tests/fixture_results.rs` loads the example as a module, so it runs the same code.
- `cargo test --workspace` in the gate already runs wasm tests natively, so no gate edit is needed.
- No Cargo.toml change: the wasm package already depends on the core crate.
- Docs: new section "Fixture results file" in `docs/c-api.md`.
- Done: example, test (5 pass), docs, clippy -D warnings, fmt and lint v1 are green. Full gate not run here (needs Fortran, Java, Node tools).
