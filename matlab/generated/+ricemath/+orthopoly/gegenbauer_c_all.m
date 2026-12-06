function result = gegenbauer_c_all(lambda, x, len)
% GEGENBAUER_C_ALL C library binding.
%   result = ricemath.orthopoly.gegenbauer_c_all(lambda, x, len)
%   lambda: real scalar, dimensionless (double).
%   x: real scalar, dimensionless (double).
%   len: real scalar, dimensionless (size_t).
%   Slice lengths are inferred; n, m or len sizes the output columns.
%   Output: out; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('gegenbauer_c_all', true, lambda, x, len);
end
