step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_uncertain_rest.py --check
python3 -I tools/gen_c_number_forms.py --check
python3 -I tools/gen_python_number_forms.py --check
python3 -I tools/gen_wasm_number_forms.py --check
step "JavaScript number forms: table coverage and conversion errors"
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-orthopoly-wasm
node wasm/tests/number-forms.mjs target/wasm32-unknown-unknown/release/ricemath_orthopoly_wasm.wasm
