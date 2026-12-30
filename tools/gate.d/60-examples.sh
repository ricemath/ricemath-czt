step "examples page: programs run, output compared"
cargo run --offline -q --example daily_examples | python3 -I tools/check_examples.py
