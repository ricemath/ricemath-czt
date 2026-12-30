step "guide: numbers with an uncertainty (examples run, output compared)"
cargo run --offline -q --example uncertainty_guide | python3 -I tools/check_guide.py
if have go; then (cd go && go test -run 'ExampleU$' .); fi
