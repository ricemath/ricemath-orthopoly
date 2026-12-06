function result = gegenbauer_c_with_derivative(n, lambda, x)
% GEGENBAUER_C_WITH_DERIVATIVE C library binding.
%   result = ricemath.orthopoly.gegenbauer_c_with_derivative(n, lambda, x)
%   n: real array, dimensionless (size_t).
%   lambda: real array, dimensionless (double).
%   x: real array, dimensionless (double).
%   Output: value, derivative; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('gegenbauer_c_with_derivative', false, n, lambda, x);
end
