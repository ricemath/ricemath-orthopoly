# Language coverage

Each language folder of this library (WebAssembly, Python, Go, Ada, R, Java, C#, Fortran, COBOL, Perl,
MATLAB and Excel) should have the same functions as the C header. This page lists the functions that a
language cannot have, and the reason. A function that is only not written yet is not on this page: it is
in `tools/language_gaps/LANGUAGE.txt`, one sorted file for each language with gaps. These lists only
become shorter. The check `tools/check_language_functions.py` reads these files and this table.

An empty table is good: it means that each language has each function or has it in the gap list.

| language | function | reason |
| --- | --- | --- |
| go | family_check | the name is Family.Check |
| go | family_is_symmetric | the name is Family.IsSymmetric |
| go | family_support | the name is Family.Support |
| excel | family_support | Numeric worksheet cells cannot represent the infinite endpoints of Hermite and Laguerre support. |
| excel | zernike_fit_work_len | ZERNIKE_FIT allocates its own WebAssembly scratch buffer; worksheet callers cannot supply or use a work-buffer length. |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
