function result = hermite_he(n, x)
% HERMITE_HE C library binding.
%   result = ricemath.orthopoly.hermite_he(n, x)
%   n: real input, dimensionless (size_t).
%   x: real input, dimensionless (double).
%   Output: out; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('hermite_he', false, n, x);
end
