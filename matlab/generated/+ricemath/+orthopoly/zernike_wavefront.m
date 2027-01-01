function result = zernike_wavefront(coeffs, order, norm, rho, theta)
% ZERNIKE_WAVEFRONT C library binding.
%   result = ricemath.orthopoly.zernike_wavefront(coeffs, order, norm, rho, theta)
%   coeffs: real vector, dimensionless (const double *).
%   order: real scalar, dimensionless (int32_t).
%   norm: real scalar, dimensionless (int32_t).
%   rho: real scalar, dimensionless (double).
%   theta: real scalar, dimensionless (double).
%   Slice lengths are inferred; n, m or len sizes the output columns.
%   Output: out; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('zernike_wavefront', true, coeffs, order, norm, rho, theta);
end
