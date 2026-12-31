function result = zernike_osa_to_nm(j)
% ZERNIKE_OSA_TO_NM C library binding.
%   result = ricemath.orthopoly.zernike_osa_to_nm(j)
%   j: real array, dimensionless (size_t).
%   Output: n, m; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('zernike_osa_to_nm', false, double(j));
end
