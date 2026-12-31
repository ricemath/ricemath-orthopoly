function result = zernike_nm_to_noll(n, m)
% ZERNIKE_NM_TO_NOLL C library binding.
%   result = ricemath.orthopoly.zernike_nm_to_noll(n, m)
%   n: real array, dimensionless (size_t).
%   m: real array, dimensionless (ptrdiff_t).
%   Output: j; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('zernike_nm_to_noll', false, double(n), double(m));
end
