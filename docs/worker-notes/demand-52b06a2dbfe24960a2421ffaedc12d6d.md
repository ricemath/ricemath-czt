Implement the JavaScript and TypeScript package in wasm/.
Read the public API and gate, then start with a failing package test.
Use the existing Rust functions through a small Wasm boundary.
Replay generated fixtures under Node and run the project gate.
Started with the package example and error test. It fails because the module is absent. Next: implement the scalar Wasm boundary.
The scalar boundary passes Clippy. Added the module, type declarations and build script; checking the first Node example and TypeScript now.
