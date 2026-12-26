function result = zernike_radial_with_derivative(n, m, rho)
% ZERNIKE_RADIAL_WITH_DERIVATIVE C library binding.
%   result = ricemath.orthopoly.zernike_radial_with_derivative(n, m, rho)
%   n: real array, dimensionless (size_t).
%   m: real array, dimensionless (ptrdiff_t).
%   rho: real array, dimensionless (double).
%   Output: value, derivative; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('zernike_radial_with_derivative', false, n, m, rho);
end
