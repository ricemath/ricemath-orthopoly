function result = stieltjes(nodes, weights, m)
% STIELTJES C library binding.
%   result = ricemath.orthopoly.stieltjes(nodes, weights, m)
%   nodes: real input, dimensionless (const double *).
%   weights: real input, dimensionless (const double *).
%   m: real input, dimensionless (size_t).
%   Output: alpha, beta; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('stieltjes', true, nodes, weights, m);
end
