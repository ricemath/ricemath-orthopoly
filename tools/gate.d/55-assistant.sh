step "assistant descriptions: lint, checker self-test, search and examples"
ruff check --config tools/lint/ruff.toml tools/check_assistant.py
ruff format --config tools/lint/ruff.toml --check tools/check_assistant.py
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ORTHOPOLY_LIB="$PWD/target/release/libricemath_orthopoly_capi.so" python3 tools/check_assistant.py pyrmathorthopoly --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ORTHOPOLY_LIB="$PWD/target/release/libricemath_orthopoly_capi.so" python3 tools/check_assistant.py pyrmathorthopoly
