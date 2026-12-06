function result = lanczos(nodes, weights, m)
% LANCZOS C library binding.
%   result = ricemath.orthopoly.lanczos(nodes, weights, m)
%   nodes: real vector, dimensionless (const double *).
%   weights: real vector, dimensionless (const double *).
%   m: real scalar, dimensionless (size_t).
%   Slice lengths are inferred; n, m or len sizes the output columns.
%   Output: alpha, beta; multiple fields form a struct.
%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_call('lanczos', true, nodes, weights, m);
end
