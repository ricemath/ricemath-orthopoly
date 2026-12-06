function result = chebyshev_t_all(x, len)
% CHEBYSHEV_T_ALL C library binding.
%   result = ricemath.orthopoly.chebyshev_t_all(x, len)
%   x: real input, dimensionless (double).
%   len: real input, dimensionless (size_t).
%   Output: out; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('chebyshev_t_all', true, x, len);
end
