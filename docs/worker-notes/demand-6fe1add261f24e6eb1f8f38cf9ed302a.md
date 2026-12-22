I will compare the current platform workflows with the supplied pinned templates.
I will preserve the library wheel replay and PyPI publish job, and resolve any remaining portability issues.
I will use focused Rust tests and the declared project gate to verify the result.
The pinned workflow copies are available offline. I added Rust workflow contracts before replacing the older workflows; the replay must be adapted in both image and native builds.
The new Rust contracts failed on the old workflows as expected. I copied the three pinned sources, adapted the library values and both replay paths, preserved the publish job, and updated the obsolete release gate assertion to test the template jobs.
Focused Rust tests and all 83 Node prerequisite tests pass. The full gate has passed workflow, publish, fixture and spec checks and is running the compiled-code checks.
The saved template bytes match all three pinned source hashes, and the publish job matches the retained source head exactly. A direct Rust test run with no Python on PATH printed the required SKIP reason. Formatting and Clippy passed in the gate.
