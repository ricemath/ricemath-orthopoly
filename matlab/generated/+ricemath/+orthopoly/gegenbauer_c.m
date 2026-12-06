function result = gegenbauer_c(n, lambda, x)
% GEGENBAUER_C C library binding.
%   result = ricemath.orthopoly.gegenbauer_c(n, lambda, x)
%   n: real array, dimensionless (size_t).
%   lambda: real array, dimensionless (double).
%   x: real array, dimensionless (double).
%   Output: out; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('gegenbauer_c', false, n, lambda, x);
end
