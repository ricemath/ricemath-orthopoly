function result = laguerre_l(n, x)
% LAGUERRE_L C library binding.
%   result = ricemath.orthopoly.laguerre_l(n, x)
%   n: real input, dimensionless (size_t).
%   x: real input, dimensionless (double).
%   Output: out; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('laguerre_l', false, n, x);
end
