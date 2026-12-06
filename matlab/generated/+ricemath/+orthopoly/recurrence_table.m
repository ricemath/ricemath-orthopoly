function result = recurrence_table(family, a, b, len)
% RECURRENCE_TABLE C library binding.
%   result = ricemath.orthopoly.recurrence_table(family, a, b, len)
%   family: real scalar, dimensionless (int32_t).
%   a: real scalar, dimensionless (double).
%   b: real scalar, dimensionless (double).
%   len: real scalar, dimensionless (size_t).
%   Slice lengths are inferred; n, m or len sizes the output columns.
%   Output: alpha, beta; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('recurrence_table', true, family, a, b, len);
end
