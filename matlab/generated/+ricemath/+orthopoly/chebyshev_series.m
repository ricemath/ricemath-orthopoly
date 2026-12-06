function result = chebyshev_series(coeffs, x)
% CHEBYSHEV_SERIES C library binding.
%   result = ricemath.orthopoly.chebyshev_series(coeffs, x)
%   coeffs: real vector, dimensionless (const double *).
%   x: real scalar, dimensionless (double).
%   Slice lengths are inferred; n, m or len sizes the output columns.
%   Output: out; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('chebyshev_series', true, coeffs, x);
end
