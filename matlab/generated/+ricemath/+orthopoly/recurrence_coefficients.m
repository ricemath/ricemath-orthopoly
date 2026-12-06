function result = recurrence_coefficients(family, a, b, k)
% RECURRENCE_COEFFICIENTS C library binding.
%   result = ricemath.orthopoly.recurrence_coefficients(family, a, b, k)
%   family: real array, dimensionless (int32_t).
%   a: real array, dimensionless (double).
%   b: real array, dimensionless (double).
%   k: real array, dimensionless (size_t).
%   Output: alpha, beta; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('recurrence_coefficients', false, family, a, b, k);
end
