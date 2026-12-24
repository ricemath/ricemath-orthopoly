Start: fix gate failures in capi/tests/guarded_a.c (duplicate include) and capi/tests/propagate.c:110 (uninit g1).
- 2026-12-24T22:27:16Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: capi/tests/guarded_a.c, capi/tests/guarded_again.h, capi/tests/propagate.c, docs/worker-notes/demand-fefa8a40500942a8b607a0bebf4ff1da.md.
- 2026-12-24T22:30:18Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: capi/tests/guarded_a.c, capi/tests/guarded_again.h, capi/tests/propagate.c, docs/worker-notes/demand-fefa8a40500942a8b607a0bebf4ff1da.md, fortran/src/ricemath_orthopoly.f90, tools/gen_fortran_measured.py.
Fixed C lint (guarded_again.h, propagate.c bound) and ruff in gen_fortran_measured.py; regenerated f90; awaiting gate.
