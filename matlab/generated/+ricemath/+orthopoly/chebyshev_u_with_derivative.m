function result = chebyshev_u_with_derivative(n, x)
% CHEBYSHEV_U_WITH_DERIVATIVE C library binding.
%   result = ricemath.orthopoly.chebyshev_u_with_derivative(n, x)
%   n: real array, dimensionless (size_t).
%   x: real array, dimensionless (double).
%   Output: value, derivative; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('chebyshev_u_with_derivative', false, n, x);
end
