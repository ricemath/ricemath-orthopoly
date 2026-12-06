function result = legendre_p(n, x)
% LEGENDRE_P C library binding.
%   result = ricemath.orthopoly.legendre_p(n, x)
%   n: real input, dimensionless (size_t).
%   x: real input, dimensionless (double).
%   Output: out; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('legendre_p', false, n, x);
end
