function result = gegenbauer_c_all(lambda, x, len)
% GEGENBAUER_C_ALL C library binding.
%   result = ricemath.orthopoly.gegenbauer_c_all(lambda, x, len)
%   lambda: real input, dimensionless (double).
%   x: real input, dimensionless (double).
%   len: real input, dimensionless (size_t).
%   Output: out; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('gegenbauer_c_all', true, lambda, x, len);
end
