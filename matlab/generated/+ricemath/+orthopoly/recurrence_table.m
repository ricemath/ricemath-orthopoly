function result = recurrence_table(family, a, b, len)
% RECURRENCE_TABLE C library binding.
%   result = ricemath.orthopoly.recurrence_table(family, a, b, len)
%   family: real input, dimensionless (int32_t).
%   a: real input, dimensionless (double).
%   b: real input, dimensionless (double).
%   len: real input, dimensionless (size_t).
%   Output: alpha, beta; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('recurrence_table', true, family, a, b, len);
end
