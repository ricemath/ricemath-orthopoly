*> -U entries: the optional uncertainty ABI of capi/include/ricemath_orthopoly_uncertain.h.
*> Call a _propagate function with BY VALUE order, then BY REFERENCE value, std_dev, corr, out_value,
*> out_std_dev, out_note, out_grad and the error group. Pass NULL (BY VALUE 0 with a BINARY-DOUBLE
*> UNSIGNED, or a null pointer item) for corr (identity) or out_grad (skip). The plain entries stay unchanged.
*> Note word: low 8 bits kind, bits 8 and up the 1-based input index. Text: CALL "rm_orthopoly_note_text".
78 RM-ORTHOPOLY-BAD-STD-DEV VALUE 10.
78 RM-ORTHOPOLY-BAD-CORRELATION VALUE 11.
78 RM-ORTHOPOLY-UNAVAILABLE VALUE 12.
78 RM-NOTE-NONE VALUE 0.
78 RM-NOTE-NEAR-LIMIT VALUE 1.
78 RM-NOTE-UNAVAILABLE VALUE 2.
*> Entry names, one per function and variant (value, then value and derivative; f64 then f32).
78 RM-U-CHEBYSHEV-T-PROPAGATE VALUE "rm_orthopoly_chebyshev_t_propagate".
78 RM-U-CHEBYSHEV-T-PROPAGATE-F32 VALUE "rm_orthopoly_chebyshev_t_propagate_f32".
78 RM-U-CHEBYSHEV-T-WITH-DERIVATIVE-PROPAGATE VALUE "rm_orthopoly_chebyshev_t_with_derivative_propagate".
78 RM-U-CHEBYSHEV-T-WITH-DERIVATIVE-PROPAGATE-F32 VALUE "rm_orthopoly_chebyshev_t_with_derivative_propagate_f32".
78 RM-U-CHEBYSHEV-U-PROPAGATE VALUE "rm_orthopoly_chebyshev_u_propagate".
78 RM-U-CHEBYSHEV-U-PROPAGATE-F32 VALUE "rm_orthopoly_chebyshev_u_propagate_f32".
78 RM-U-CHEBYSHEV-U-WITH-DERIVATIVE-PROPAGATE VALUE "rm_orthopoly_chebyshev_u_with_derivative_propagate".
78 RM-U-CHEBYSHEV-U-WITH-DERIVATIVE-PROPAGATE-F32 VALUE "rm_orthopoly_chebyshev_u_with_derivative_propagate_f32".
78 RM-U-LEGENDRE-P-PROPAGATE VALUE "rm_orthopoly_legendre_p_propagate".
78 RM-U-LEGENDRE-P-PROPAGATE-F32 VALUE "rm_orthopoly_legendre_p_propagate_f32".
78 RM-U-LEGENDRE-P-WITH-DERIVATIVE-PROPAGATE VALUE "rm_orthopoly_legendre_p_with_derivative_propagate".
78 RM-U-LEGENDRE-P-WITH-DERIVATIVE-PROPAGATE-F32 VALUE "rm_orthopoly_legendre_p_with_derivative_propagate_f32".
78 RM-U-HERMITE-H-PROPAGATE VALUE "rm_orthopoly_hermite_h_propagate".
78 RM-U-HERMITE-H-PROPAGATE-F32 VALUE "rm_orthopoly_hermite_h_propagate_f32".
78 RM-U-HERMITE-H-WITH-DERIVATIVE-PROPAGATE VALUE "rm_orthopoly_hermite_h_with_derivative_propagate".
78 RM-U-HERMITE-H-WITH-DERIVATIVE-PROPAGATE-F32 VALUE "rm_orthopoly_hermite_h_with_derivative_propagate_f32".
78 RM-U-HERMITE-HE-PROPAGATE VALUE "rm_orthopoly_hermite_he_propagate".
78 RM-U-HERMITE-HE-PROPAGATE-F32 VALUE "rm_orthopoly_hermite_he_propagate_f32".
78 RM-U-HERMITE-HE-WITH-DERIVATIVE-PROPAGATE VALUE "rm_orthopoly_hermite_he_with_derivative_propagate".
78 RM-U-HERMITE-HE-WITH-DERIVATIVE-PROPAGATE-F32 VALUE "rm_orthopoly_hermite_he_with_derivative_propagate_f32".
78 RM-U-LAGUERRE-L-PROPAGATE VALUE "rm_orthopoly_laguerre_l_propagate".
78 RM-U-LAGUERRE-L-PROPAGATE-F32 VALUE "rm_orthopoly_laguerre_l_propagate_f32".
78 RM-U-LAGUERRE-L-WITH-DERIVATIVE-PROPAGATE VALUE "rm_orthopoly_laguerre_l_with_derivative_propagate".
78 RM-U-LAGUERRE-L-WITH-DERIVATIVE-PROPAGATE-F32 VALUE "rm_orthopoly_laguerre_l_with_derivative_propagate_f32".
78 RM-U-GEGENBAUER-C-PROPAGATE VALUE "rm_orthopoly_gegenbauer_c_propagate".
78 RM-U-GEGENBAUER-C-PROPAGATE-F32 VALUE "rm_orthopoly_gegenbauer_c_propagate_f32".
78 RM-U-GEGENBAUER-C-WITH-DERIVATIVE-PROPAGATE VALUE "rm_orthopoly_gegenbauer_c_with_derivative_propagate".
78 RM-U-GEGENBAUER-C-WITH-DERIVATIVE-PROPAGATE-F32 VALUE "rm_orthopoly_gegenbauer_c_with_derivative_propagate_f32".
78 RM-U-GEN-LAGUERRE-L-PROPAGATE VALUE "rm_orthopoly_gen_laguerre_l_propagate".
78 RM-U-GEN-LAGUERRE-L-PROPAGATE-F32 VALUE "rm_orthopoly_gen_laguerre_l_propagate_f32".
78 RM-U-GEN-LAGUERRE-L-WITH-DERIVATIVE-PROPAGATE VALUE "rm_orthopoly_gen_laguerre_l_with_derivative_propagate".
78 RM-U-GEN-LAGUERRE-L-WITH-DERIVATIVE-PROPAGATE-F32 VALUE "rm_orthopoly_gen_laguerre_l_with_derivative_propagate_f32".
78 RM-U-JACOBI-P-PROPAGATE VALUE "rm_orthopoly_jacobi_p_propagate".
78 RM-U-JACOBI-P-PROPAGATE-F32 VALUE "rm_orthopoly_jacobi_p_propagate_f32".
78 RM-U-JACOBI-P-WITH-DERIVATIVE-PROPAGATE VALUE "rm_orthopoly_jacobi_p_with_derivative_propagate".
78 RM-U-JACOBI-P-WITH-DERIVATIVE-PROPAGATE-F32 VALUE "rm_orthopoly_jacobi_p_with_derivative_propagate_f32".
78 RM-U-RECURRENCE-COEFFICIENTS-PROPAGATE VALUE "rm_orthopoly_recurrence_coefficients_propagate".
78 RM-U-RECURRENCE-COEFFICIENTS-PROPAGATE-F32 VALUE "rm_orthopoly_recurrence_coefficients_propagate_f32".
