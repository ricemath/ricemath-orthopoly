function result = family_support(family, a, b)
% FAMILY_SUPPORT C library binding.
%   result = ricemath.orthopoly.family_support(family, a, b)
%   family: real array, dimensionless (int32_t).
%   a: real array, dimensionless (double).
%   b: real array, dimensionless (double).
%   Output: lo, hi; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('family_support', false, family, a, b);
end
