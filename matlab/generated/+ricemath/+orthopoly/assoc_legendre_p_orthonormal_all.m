function result = assoc_legendre_p_orthonormal_all(lmax, x, phase)
% ASSOC_LEGENDRE_P_ORTHONORMAL_ALL C library binding.
%   result = ricemath.orthopoly.assoc_legendre_p_orthonormal_all(lmax, x, phase)
%   lmax: real scalar, dimensionless (size_t).
%   x: real scalar, dimensionless (double).
%   phase: real scalar, dimensionless (int32_t).
%   Slice lengths are inferred; n, m or len sizes the output columns.
%   Packed index (l,m): l*(l+1)/2+m+1; length (lmax+1)*(lmax+2)/2.
%   Output: out; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('assoc_legendre_p_orthonormal_all', true, lmax, x, phase);
end
