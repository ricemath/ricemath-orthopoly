function result = gauss_legendre(n)
% GAUSS_LEGENDRE C library binding.
%   result = ricemath.orthopoly.gauss_legendre(n)
%   n: real input, dimensionless (size_t).
%   Output: nodes, weights; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('gauss_legendre', true, n);
end
