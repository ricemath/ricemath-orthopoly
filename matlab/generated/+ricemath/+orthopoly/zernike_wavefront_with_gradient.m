function result = zernike_wavefront_with_gradient(coeffs, order, norm, x, y)
% ZERNIKE_WAVEFRONT_WITH_GRADIENT C library binding.
%   result = ricemath.orthopoly.zernike_wavefront_with_gradient(coeffs, order, norm, x, y)
%   coeffs: real vector, dimensionless (const double *).
%   order: real scalar, dimensionless (int32_t).
%   norm: real scalar, dimensionless (int32_t).
%   x: real scalar, dimensionless (double).
%   y: real scalar, dimensionless (double).
%   Slice lengths are inferred; n, m or len sizes the output columns.
%   Output: value, dx, dy; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('zernike_wavefront_with_gradient', true, coeffs, order, norm, x, y);
end
