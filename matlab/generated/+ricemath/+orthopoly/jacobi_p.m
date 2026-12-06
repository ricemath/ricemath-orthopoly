function result = jacobi_p(n, alpha, beta, x)
% JACOBI_P C library binding.
%   result = ricemath.orthopoly.jacobi_p(n, alpha, beta, x)
%   n: real input, dimensionless (size_t).
%   alpha: real input, dimensionless (double).
%   beta: real input, dimensionless (double).
%   x: real input, dimensionless (double).
%   Output: out; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('jacobi_p', false, n, alpha, beta, x);
end
