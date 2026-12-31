function result = zernike_fit(order, norm, xs, ys, values, ncoeffs)
% ZERNIKE_FIT C library binding.
%   result = ricemath.orthopoly.zernike_fit(order, norm, xs, ys, values, ncoeffs)
%   order: real scalar, dimensionless (int32_t).
%   norm: real scalar, dimensionless (int32_t).
%   xs: real vector, dimensionless (const double *).
%   ys: real vector, dimensionless (const double *).
%   values: real vector, dimensionless (const double *).
%   ncoeffs: real scalar, dimensionless (size_t).
%   Slice lengths are inferred; n, m or len sizes the output columns.
%   ncoeffs sizes the result; workspace is managed by the gateway.
%   Output: coeffs; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('zernike_fit', true, order, norm, xs, ys, values, ncoeffs);
end
