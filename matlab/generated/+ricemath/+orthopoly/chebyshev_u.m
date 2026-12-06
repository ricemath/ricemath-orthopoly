function result = chebyshev_u(n, x)
% CHEBYSHEV_U C library binding.
%   result = ricemath.orthopoly.chebyshev_u(n, x)
%   n: real array, dimensionless (size_t).
%   x: real array, dimensionless (double).
%   Output: out; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('chebyshev_u', false, n, x);
end
