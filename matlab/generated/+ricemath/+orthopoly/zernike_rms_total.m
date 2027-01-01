function result = zernike_rms_total(coeffs, order, norm)
% ZERNIKE_RMS_TOTAL C library binding.
%   result = ricemath.orthopoly.zernike_rms_total(coeffs, order, norm)
%   coeffs: real vector, dimensionless (const double *).
%   order: real scalar, dimensionless (int32_t).
%   norm: real scalar, dimensionless (int32_t).
%   Slice lengths are inferred; n, m or len sizes the output columns.
%   Output: out; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('zernike_rms_total', true, coeffs, order, norm);
end
