step "lint of the languages other than Rust and Python (tools/lint.sh)"
sh tools/lint.sh --all
sh tests/lint_script.sh
