function result = gauss_jacobi(alpha, beta, n)
% GAUSS_JACOBI C library binding.
%   result = ricemath.orthopoly.gauss_jacobi(alpha, beta, n)
%   alpha: real scalar, dimensionless (double).
%   beta: real scalar, dimensionless (double).
%   n: real scalar, dimensionless (size_t).
%   Slice lengths are inferred; n, m or len sizes the output columns.
%   Output: nodes, weights; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('gauss_jacobi', true, alpha, beta, n);
end
