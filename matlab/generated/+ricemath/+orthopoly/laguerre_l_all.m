function result = laguerre_l_all(x, len)
% LAGUERRE_L_ALL C library binding.
%   result = ricemath.orthopoly.laguerre_l_all(x, len)
%   x: real scalar, dimensionless (double).
%   len: real scalar, dimensionless (size_t).
%   Slice lengths are inferred; n, m or len sizes the output columns.
%   Output: out; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('laguerre_l_all', true, x, len);
end
