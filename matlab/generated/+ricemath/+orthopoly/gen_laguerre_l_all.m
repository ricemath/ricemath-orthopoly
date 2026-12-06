function result = gen_laguerre_l_all(alpha, x, len)
% GEN_LAGUERRE_L_ALL C library binding.
%   result = ricemath.orthopoly.gen_laguerre_l_all(alpha, x, len)
%   alpha: real scalar, dimensionless (double).
%   x: real scalar, dimensionless (double).
%   len: real scalar, dimensionless (size_t).
%   Slice lengths are inferred; n, m or len sizes the output columns.
%   Output: out; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('gen_laguerre_l_all', true, alpha, x, len);
end
