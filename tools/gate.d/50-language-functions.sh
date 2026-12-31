step "language folders have the functions of the C header (standard-library check)"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_orthopoly_capi.so
