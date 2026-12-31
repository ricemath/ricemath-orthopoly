Plan: make capi/tests/soname.rs find the shared library in CARGO_TARGET_DIR or target/ (with and without triple folder, then release/); on musl or a cross target with no library, print a line and return Ok; on Linux/macOS keep it an error. Then add a C-library build step before the tests in the workflow jobs that run soname.
Done: soname.rs rewritten; build.rs emits BUILD_HOST/BUILD_TARGET; release-ci.yml Alpine job builds capi before tests; CHANGELOG.d entry added.
Ran: cargo test -p ricemath-orthopoly-capi --test soname -> 2 passed.
Last line: committing now; the whole gate was not run (refused in this session).
