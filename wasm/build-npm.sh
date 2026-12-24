#!/usr/bin/env bash
# Build the npm package files in wasm/js and test the package. This command does not publish it.
set -euo pipefail
cd "$(dirname "$0")/.."
bash wasm/build.sh
node wasm/tests/package.mjs
