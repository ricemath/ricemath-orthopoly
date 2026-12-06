function result = gen_laguerre_l_with_derivative(n, alpha, x)
% GEN_LAGUERRE_L_WITH_DERIVATIVE C library binding.
%   result = ricemath.orthopoly.gen_laguerre_l_with_derivative(n, alpha, x)
%   n: real array, dimensionless (size_t).
%   alpha: real array, dimensionless (double).
%   x: real array, dimensionless (double).
%   Output: value, derivative; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('gen_laguerre_l_with_derivative', false, n, alpha, x);
end
