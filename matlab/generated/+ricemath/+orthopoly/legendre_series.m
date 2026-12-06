function result = legendre_series(coeffs, x)
% LEGENDRE_SERIES C library binding.
%   result = ricemath.orthopoly.legendre_series(coeffs, x)
%   coeffs: real input, dimensionless (const double *).
%   x: real input, dimensionless (double).
%   Output: out; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('legendre_series', true, coeffs, x);
end
