function result = chebyshev_t(n, x)
% CHEBYSHEV_T C library binding.
%   result = ricemath.orthopoly.chebyshev_t(n, x)
%   n: real input, dimensionless (size_t).
%   x: real input, dimensionless (double).
%   Output: out; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('chebyshev_t', false, n, x);
end
