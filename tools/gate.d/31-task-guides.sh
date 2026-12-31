step "task guides: Rust and Python programs assert their results"
cargo test --offline --locked -j 2 --test doc_examples
python3 -I tools/check_guide.py --task-self-test
