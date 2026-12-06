I will update the README factory-progress block to the supplied revision 1 content.
I will preserve all README text outside that block and inspect the resulting diff.
I will run only a lightweight structural check because this documentation-only task has no relevant project test.
The README marker and supplied-value checks passed. The project gate stopped because the required aarch64-unknown-linux-gnu Rust target is not installed; next I will verify the final diff and record that limitation.
Final check: README changes are confined to the progress block; the gate remains blocked by the missing target.
