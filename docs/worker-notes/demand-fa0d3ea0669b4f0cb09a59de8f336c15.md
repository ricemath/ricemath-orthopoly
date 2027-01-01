Continue the existing C number forms implementation without changing the task plan.
Reproduce the retained COBOL and binding inventory coverage failures, then repair their handling of generated C forms.
Run focused regression tests, generator checks and relevant lint commands; leave the full gate to factory merge tests as instructed.
The COBOL page and coverage check already account for deferred forms; reproducing SVERIF before adding an explicit number-form audit disposition.
Reproduced the SVERIF missing ratio entry; added a report row with explicit unreplayed C coverage and deferred other bindings, guarded by existence of the plain C export.
C number-form tests (95), plain C fixture replay (2), COBOL and Fortran/R page tests pass. Generator checks exposed that gen_fortran_measured.py ignores --check and removes existing declarations; restore that unintended rewrite before repeating coverage.
