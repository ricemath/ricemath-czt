step "guide: numbers with an uncertainty (examples run, output compared)"
python3 -I tools/check_guide.py
if have go; then (cd go && go test -run 'ExampleU$' .); fi
