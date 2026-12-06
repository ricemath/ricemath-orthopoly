function result = hermite_h_with_derivative(n, x)
% HERMITE_H_WITH_DERIVATIVE C library binding.
%   result = ricemath.orthopoly.hermite_h_with_derivative(n, x)
%   n: real input, dimensionless (size_t).
%   x: real input, dimensionless (double).
%   Output: value, derivative; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('hermite_h_with_derivative', false, n, x);
end
