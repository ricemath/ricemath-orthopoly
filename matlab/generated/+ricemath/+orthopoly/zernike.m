function result = zernike(n, m, rho, theta, norm)
% ZERNIKE C library binding.
%   result = ricemath.orthopoly.zernike(n, m, rho, theta, norm)
%   n: real array, dimensionless (size_t).
%   m: real array, dimensionless (ptrdiff_t).
%   rho: real array, dimensionless (double).
%   theta: real array, dimensionless (double).
%   norm: real array, dimensionless (int32_t).
%   Output: out; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('zernike', false, n, m, rho, theta, norm);
end
