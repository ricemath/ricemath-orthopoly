function result = zernike_fit_work_len(ncoeffs)
% ZERNIKE_FIT_WORK_LEN Number of real elements needed by the C fit workspace.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('zernike_fit_work_len', false, double(ncoeffs));
end
