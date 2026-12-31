function result = zernike_noll_to_nm(j)
% ZERNIKE_NOLL_TO_NM C library binding.
%   result = ricemath.orthopoly.zernike_noll_to_nm(j)
%   j: real array, dimensionless (size_t).
%   Output: n, m; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('zernike_noll_to_nm', false, double(j));
end
