function result = version()
% VERSION C library metadata.
%   result = ricemath.orthopoly.version()
%   Status is a dimensionless integer. Output is text or the maximum order.
%   Errors: ricemath:orthopoly:invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_mex('version');
end
