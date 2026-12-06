function result = gauss_hermite_e(n)
% GAUSS_HERMITE_E C library binding.
%   result = ricemath.orthopoly.gauss_hermite_e(n)
%   n: real scalar, dimensionless (size_t).
%   Slice lengths are inferred; n, m or len sizes the output columns.
%   Output: nodes, weights; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('gauss_hermite_e', true, n);
end
