I will inspect the retained workflow and wheel changes.
I will check the two scope findings and keep needed work.
I will run the focused tests and the project gate.
I will keep numerical code and fixtures unchanged.
The Ruff file already matches the source head. I restored the unrelated Wasm binary from that head. The focused Rust tests are running.
All six focused Rust tests passed. The full gate is running. Its Wasm build output will be restored to the source version after the check.
The offline wheel build passed all three checks, including one library in _lib and a function call from the unpacked wheel. Native, C, Wasm and no_std tests passed. I am checking native tests with Python and git absent from PATH.
Final: tools/gate.sh exited 0 with GATE GREEN. All native test binaries passed with an empty PATH; the git check printed its skip reason. Ruff and Wasm files match the source head. No publish job was added. No test was deleted.
