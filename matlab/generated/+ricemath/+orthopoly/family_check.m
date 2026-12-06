function result = family_check(family, a, b)
% FAMILY_CHECK C library binding.
%   result = ricemath.orthopoly.family_check(family, a, b)
%   family: real input, dimensionless (int32_t).
%   a: real input, dimensionless (double).
%   b: real input, dimensionless (double).
%   Output: status; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('family_check', false, family, a, b);
end
