#!/usr/bin/env bash
# Build the local package. This command does not publish it.
set -euo pipefail
cd "$(dirname "$0")/.."
python3 -I tools/gen_wasm_forms.py --check
cargo build --offline --locked -j 2 --release -p ricemath-czt-wasm --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/ricemath_czt_wasm.wasm wasm/js/ricemath_czt.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
