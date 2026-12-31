# Language coverage

Each language folder of this library (WebAssembly, Python, Go, Ada, R, Java, C#, Fortran, COBOL, Perl,
MATLAB and Excel) should have the same functions as the C header. This page lists the functions that a
language cannot have, and the reason. A function that is only not written yet is not on this page: it is
in `tools/language_gaps.txt`, and that list only becomes shorter. The check `tools/check_language_functions.py`
reads both files.

An empty table is good: it means that each language has each function or has it in the gap list.

| language | function | reason |
| --- | --- | --- |
