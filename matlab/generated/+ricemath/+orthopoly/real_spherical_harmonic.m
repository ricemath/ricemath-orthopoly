function result = real_spherical_harmonic(l, m, theta, phi, phase)
% REAL_SPHERICAL_HARMONIC C library binding.
%   result = ricemath.orthopoly.real_spherical_harmonic(l, m, theta, phi, phase)
%   l: real array, dimensionless (size_t).
%   m: real array, dimensionless (ptrdiff_t).
%   theta: real array, dimensionless (double).
%   phi: real array, dimensionless (double).
%   phase: real array, dimensionless (int32_t).
%   Output: out; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('real_spherical_harmonic', false, l, m, theta, phi, phase);
end
