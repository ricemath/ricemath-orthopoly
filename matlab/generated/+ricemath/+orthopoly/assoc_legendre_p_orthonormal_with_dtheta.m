function result = assoc_legendre_p_orthonormal_with_dtheta(l, m, theta, phase)
% ASSOC_LEGENDRE_P_ORTHONORMAL_WITH_DTHETA C library binding.
%   result = ricemath.orthopoly.assoc_legendre_p_orthonormal_with_dtheta(l, m, theta, phase)
%   l: real array, dimensionless (size_t).
%   m: real array, dimensionless (size_t).
%   theta: real array, dimensionless (double).
%   phase: real array, dimensionless (int32_t).
%   Output: value, dtheta; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('assoc_legendre_p_orthonormal_with_dtheta', false, l, m, theta, phase);
end
