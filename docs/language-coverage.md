# Language coverage

Each language folder of this library (WebAssembly, Python, Go, Ada, R, Java, C#, Fortran, COBOL, Perl,
MATLAB and Excel) should have the same functions as the C header. This page lists the functions that a
language cannot have, and the reason. A function that is only not written yet is not on this page: it is
in `tools/language_gaps/LANGUAGE.txt`, one sorted file for each language with gaps. These lists only
become shorter. The check `tools/check_language_functions.py` reads these files and this table.

An empty table is good: it means that each language has each function or has it in the gap list.

| language | function | reason |
| --- | --- | --- |
| r | chebyshev_t_all | the name is `op_eval_all("chebyshev_t", len, x, params)` |
| r | chebyshev_t_with_derivative | the name is `op_eval_derivative("chebyshev_t", n, x, params)` |
| r | chebyshev_t_with_derivative_propagate | the name is `op_eval_derivative_propagate("chebyshev_t", n, x, params, std_x, std_params, corr)` |
| r | chebyshev_t_with_derivative_u | the name is `op_eval_derivative("chebyshev_t", n, x, params) with measured inputs` |
| r | chebyshev_u_all | the name is `op_eval_all("chebyshev_u", len, x, params)` |
| r | chebyshev_u_with_derivative | the name is `op_eval_derivative("chebyshev_u", n, x, params)` |
| r | chebyshev_u_with_derivative_propagate | the name is `op_eval_derivative_propagate("chebyshev_u", n, x, params, std_x, std_params, corr)` |
| r | chebyshev_u_with_derivative_u | the name is `op_eval_derivative("chebyshev_u", n, x, params) with measured inputs` |
| r | gegenbauer_c_all | the name is `op_eval_all("gegenbauer_c", len, x, params)` |
| r | gegenbauer_c_with_derivative | the name is `op_eval_derivative("gegenbauer_c", n, x, params)` |
| r | gegenbauer_c_with_derivative_propagate | the name is `op_eval_derivative_propagate("gegenbauer_c", n, x, params, std_x, std_params, corr)` |
| r | gegenbauer_c_with_derivative_u | the name is `op_eval_derivative("gegenbauer_c", n, x, params) with measured inputs` |
| r | gen_laguerre_l_all | the name is `op_eval_all("gen_laguerre_l", len, x, params)` |
| r | gen_laguerre_l_with_derivative | the name is `op_eval_derivative("gen_laguerre_l", n, x, params)` |
| r | gen_laguerre_l_with_derivative_propagate | the name is `op_eval_derivative_propagate("gen_laguerre_l", n, x, params, std_x, std_params, corr)` |
| r | gen_laguerre_l_with_derivative_u | the name is `op_eval_derivative("gen_laguerre_l", n, x, params) with measured inputs` |
| r | hermite_h_all | the name is `op_eval_all("hermite_h", len, x, params)` |
| r | hermite_h_with_derivative | the name is `op_eval_derivative("hermite_h", n, x, params)` |
| r | hermite_h_with_derivative_propagate | the name is `op_eval_derivative_propagate("hermite_h", n, x, params, std_x, std_params, corr)` |
| r | hermite_h_with_derivative_u | the name is `op_eval_derivative("hermite_h", n, x, params) with measured inputs` |
| r | hermite_he_all | the name is `op_eval_all("hermite_he", len, x, params)` |
| r | hermite_he_with_derivative | the name is `op_eval_derivative("hermite_he", n, x, params)` |
| r | hermite_he_with_derivative_propagate | the name is `op_eval_derivative_propagate("hermite_he", n, x, params, std_x, std_params, corr)` |
| r | hermite_he_with_derivative_u | the name is `op_eval_derivative("hermite_he", n, x, params) with measured inputs` |
| r | jacobi_p_all | the name is `op_eval_all("jacobi_p", len, x, params)` |
| r | jacobi_p_with_derivative | the name is `op_eval_derivative("jacobi_p", n, x, params)` |
| r | jacobi_p_with_derivative_propagate | the name is `op_eval_derivative_propagate("jacobi_p", n, x, params, std_x, std_params, corr)` |
| r | jacobi_p_with_derivative_u | the name is `op_eval_derivative("jacobi_p", n, x, params) with measured inputs` |
| r | laguerre_l_all | the name is `op_eval_all("laguerre_l", len, x, params)` |
| r | laguerre_l_with_derivative | the name is `op_eval_derivative("laguerre_l", n, x, params)` |
| r | laguerre_l_with_derivative_propagate | the name is `op_eval_derivative_propagate("laguerre_l", n, x, params, std_x, std_params, corr)` |
| r | laguerre_l_with_derivative_u | the name is `op_eval_derivative("laguerre_l", n, x, params) with measured inputs` |
| r | legendre_p_with_derivative | the name is `op_eval_derivative("legendre_p", n, x, params)` |
| r | legendre_p_with_derivative_propagate | the name is `op_eval_derivative_propagate("legendre_p", n, x, params, std_x, std_params, corr)` |
| r | legendre_p_with_derivative_u | the name is `op_eval_derivative("legendre_p", n, x, params) with measured inputs` |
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

| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| ada | *_ratio | the forms of this language come with its own task |
| ada | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
