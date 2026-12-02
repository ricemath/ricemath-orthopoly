I will add the authorized PyO3 replay, wheel, and benchmark checks without changing Rust or Cargo files.
I will reuse the existing transcript helper and verify scalar and buffer batch results against Rust bits.
I will measure overhead, add the requested Python documentation section, and run focused checks and the project gate.
The launcher owns commits; I will leave all changes on disk and record validation here.
The existing helper validates every transcript line and supplies codecs; the gate already builds and extracts the abi3 wheel. CodeGraph has no relevant indexed source, so direct reads supply the missing context.
Added scalar and grouped batch replays, missing-transcript checks, wheel inspection, and the quick benchmark test. The benchmark test failed before its script existed; builds now prepare the real fixtures and abi3 package.
