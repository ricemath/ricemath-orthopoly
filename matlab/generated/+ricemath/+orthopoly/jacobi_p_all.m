function result = jacobi_p_all(alpha, beta, x, len)
% JACOBI_P_ALL C library binding.
%   result = ricemath.orthopoly.jacobi_p_all(alpha, beta, x, len)
%   alpha: real scalar, dimensionless (double).
%   beta: real scalar, dimensionless (double).
%   x: real scalar, dimensionless (double).
%   len: real scalar, dimensionless (size_t).
%   Slice lengths are inferred; n, m or len sizes the output columns.
%   Output: out; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('jacobi_p_all', true, alpha, beta, x, len);
end
