# ORTHOPOLY-R-PACKAGE-IN-R-DIRECTORY

Add an R package under r/ that calls the C library in capi/ through .Call, with testthat tests that replay the repository fixtures, a user page r/README.md, and a tools/gate.sh step for Rscript.

Why: the owner asked for R support laid out like python/ and go/, written only from the header and this repository, with the user page wired into tools/check_pages.py.

Next: read the C header, an existing binding, gate.sh, and the page checker, then write the package.
Header has 99 C functions. Wrappers follow the Python argument order so the fixture transcript can be replayed bit for bit. Rejected inputs become catchable R errors.
- 2026-12-17T05:22:09Z launcher: no commit for 60 s; 124 s elapsed. Files changed so far: docs/worker-notes/demand-7f962c52db8b48e5b0aec4a6de8a1db0.md.
- 2026-12-17T05:23:11Z launcher: no commit for 60 s; 186 s elapsed. Files changed so far: docs/worker-notes/demand-7f962c52db8b48e5b0aec4a6de8a1db0.md.
- 2026-12-17T05:24:16Z launcher: no commit for 62 s; 250 s elapsed. Files changed so far: docs/worker-notes/demand-7f962c52db8b48e5b0aec4a6de8a1db0.md.
- 2026-12-17T05:25:22Z launcher: no commit for 60 s; 317 s elapsed. Files changed so far: docs/worker-notes/demand-7f962c52db8b48e5b0aec4a6de8a1db0.md.
- 2026-12-17T05:26:25Z launcher: no commit for 60 s; 380 s elapsed. Files changed so far: docs/worker-notes/demand-7f962c52db8b48e5b0aec4a6de8a1db0.md.
- 2026-12-17T05:27:28Z launcher: no commit for 60 s; 443 s elapsed. Files changed so far: docs/worker-notes/demand-7f962c52db8b48e5b0aec4a6de8a1db0.md.
- 2026-12-17T05:28:36Z launcher: no commit for 60 s; 511 s elapsed. Files changed so far: docs/worker-notes/demand-7f962c52db8b48e5b0aec4a6de8a1db0.md.
- 2026-12-17T05:29:41Z launcher: no commit for 61 s; 576 s elapsed. Files changed so far: docs/worker-notes/demand-7f962c52db8b48e5b0aec4a6de8a1db0.md.
- 2026-12-17T05:30:47Z launcher: no commit for 62 s; 642 s elapsed. Files changed so far: docs/worker-notes/demand-7f962c52db8b48e5b0aec4a6de8a1db0.md.
- 2026-12-17T05:31:54Z launcher: no commit for 62 s; 708 s elapsed. Files changed so far: docs/worker-notes/demand-7f962c52db8b48e5b0aec4a6de8a1db0.md.
- 2026-12-17T05:34:40Z launcher: no commit for 64 s; 874 s elapsed. Files changed so far: AGENTS.md, PLAN.md, docs/worker-notes/demand-7f962c52db8b48e5b0aec4a6de8a1db0.md, tools/check_pages.py, tools/gate.sh.
