Continue the existing C number forms implementation and resolve the retained COBOL coverage failure.
Read repository rules and inspect the existing missing-name mechanism before editing.
Run focused coverage tests and applicable generator/lint checks; the whole gate is reserved for the factory.
Preserve existing plain-function behavior and generated fixture data.
Reproduced the retained COBOL failure at assoc_legendre_p_i64; the shared coverage page already defers ratio/i64 forms, but older page tests do not recognize them. mw-test cannot collect this Rust project (unsupported --collect-only), so use focused cargo tests.
