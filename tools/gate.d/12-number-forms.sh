step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
step "Number forms of the C library: capi/src/generated.rs"
python3 -I tools/gen_capi_forms.py --check
step "Number forms of the Python package"
python3 -I tools/gen_python_forms.py --check
step "Number forms of the JavaScript package"
python3 -I tools/gen_wasm_forms.py --check
