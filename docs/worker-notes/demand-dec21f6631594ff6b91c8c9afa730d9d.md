Implement the assigned Golub–Welsch solver within its three task paths.
Read the plan, provenance, API, specification, and fixture replay helpers first.
Write replay tests and establish their failing baseline before implementation.
Validate numerical accuracy and run the declared gate; preserve fixture and shared files.
Replay tests failed at the missing public routine as expected; added QL rotations, ordered checks, and Newton/Christoffel refinement, then run focused validation.
All nine rule replays pass for f64 and f32, plus validation-order and coefficient rejection tests; added test module documentation and started the full gate.
Full gate passed fixture integrity, specs, formatting, clippy, all default and no_std host tests; documentation and target check are completing.
Finished: tools/gate.sh exited 0 with GATE GREEN; microcontroller build skipped because its target is absent. No fixture, helper, tool, shared API, dependency, or plan files were edited.
