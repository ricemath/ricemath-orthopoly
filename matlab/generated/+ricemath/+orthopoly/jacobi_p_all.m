function result = jacobi_p_all(alpha, beta, x, len)
% JACOBI_P_ALL C library binding.
%   result = ricemath.orthopoly.jacobi_p_all(alpha, beta, x, len)
%   alpha: real input, dimensionless (double).
%   beta: real input, dimensionless (double).
%   x: real input, dimensionless (double).
%   len: real input, dimensionless (size_t).
%   Output: out; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('jacobi_p_all', true, alpha, beta, x, len);
end
