function result = gauss_jacobi(alpha, beta, n)
% GAUSS_JACOBI C library binding.
%   result = ricemath.orthopoly.gauss_jacobi(alpha, beta, n)
%   alpha: real input, dimensionless (double).
%   beta: real input, dimensionless (double).
%   n: real input, dimensionless (size_t).
%   Output: nodes, weights; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('gauss_jacobi', true, alpha, beta, n);
end
