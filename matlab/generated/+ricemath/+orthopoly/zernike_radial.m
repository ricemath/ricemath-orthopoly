function result = zernike_radial(n, m, rho)
% ZERNIKE_RADIAL C library binding.
%   result = ricemath.orthopoly.zernike_radial(n, m, rho)
%   n: real array, dimensionless (size_t).
%   m: real array, dimensionless (ptrdiff_t).
%   rho: real array, dimensionless (double).
%   Output: out; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('zernike_radial', false, n, m, rho);
end
