function result = assoc_legendre_p_orthonormal(l, m, x, phase)
% ASSOC_LEGENDRE_P_ORTHONORMAL C library binding.
%   result = ricemath.orthopoly.assoc_legendre_p_orthonormal(l, m, x, phase)
%   l: real array, dimensionless (size_t).
%   m: real array, dimensionless (size_t).
%   x: real array, dimensionless (double).
%   phase: real array, dimensionless (int32_t).
%   Output: out; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('assoc_legendre_p_orthonormal', false, l, m, x, phase);
end
