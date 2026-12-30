step "C library names equal the header; the C page programs run"
cargo build --offline --locked --release -p ricemath-czt-capi
python3 -I tools/check_language_functions.py --exports target/release/libricemath_czt_capi.so
python3 -I tools/check_c_page.py target/release
