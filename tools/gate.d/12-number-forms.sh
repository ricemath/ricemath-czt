step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_forms.py --check
python3 -I tools/gen_capi_form_tests.py --check
python3 -I tools/gen_python_forms.py --check
python3 -I python/tests/test_number_forms.py
python3 -I tools/gen_wasm_forms.py --check
node wasm/tests/number_forms.mjs
