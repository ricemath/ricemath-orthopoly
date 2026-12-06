function result = gauss_from_recurrence(alpha, beta)
% GAUSS_FROM_RECURRENCE C library binding.
%   result = ricemath.orthopoly.gauss_from_recurrence(alpha, beta)
%   alpha: real input, dimensionless (const double *).
%   beta: real input, dimensionless (const double *).
%   Output: nodes, weights; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('gauss_from_recurrence', true, alpha, beta);
end
