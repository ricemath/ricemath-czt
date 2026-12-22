Implement the JavaScript and TypeScript package in wasm/.
Read the public API and gate, then start with a failing package test.
Use the existing Rust functions through a small Wasm boundary.
Replay generated fixtures under Node and run the project gate.
Started with the package example and error test. It fails because the module is absent. Next: implement the scalar Wasm boundary.
The scalar boundary passes Clippy. Added the module, type declarations and build script; checking the first Node example and TypeScript now.
- 2026-12-22T20:34:38Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: Cargo.lock, Cargo.toml, docs/worker-notes/demand-52b06a2dbfe24960a2421ffaedc12d6d.md, wasm/Cargo.toml, wasm/build.sh, wasm/js/LICENSE-APACHE, wasm/js/LICENSE-MIT, wasm/js/index.d.ts, wasm/js/index.js, wasm/js/package.json, wasm/js/ricemath_czt.wasm, wasm/src/lib.rs.
Added coverage discovery and fixture replay against native Rust bit patterns for both precisions. The first focused run is in progress.
All 260 fixture comparisons match native Rust bits. Fixed one Clippy assertion. Added strict client type tests and repeated error/success cleanup checks.
Boundary checks found zero-length scratch behavior. Kept null for the Rust None result and passed zero scratch for valid empty outputs. Added matching empty-input errors and fallible buffer reservation.
The focused checks pass, including empty outputs and input errors. Added and executed the README example, checked package files and licences, and tested URL loading without network access.
Finished: tools/gate.sh exited 0 and ended with GATE GREEN. All 260 native/Wasm fixture comparisons, API coverage, error cleanup, type checks and the README example passed. No publish or git write was run.
