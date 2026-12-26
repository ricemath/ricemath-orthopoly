function result = zernike_with_gradient(n, m, x, y, norm)
% ZERNIKE_WITH_GRADIENT C library binding.
%   result = ricemath.orthopoly.zernike_with_gradient(n, m, x, y, norm)
%   n: real array, dimensionless (size_t).
%   m: real array, dimensionless (ptrdiff_t).
%   x: real array, dimensionless (double).
%   y: real array, dimensionless (double).
%   norm: real array, dimensionless (int32_t).
%   Output: value, dx, dy; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('zernike_with_gradient', false, n, m, x, y, norm);
end
