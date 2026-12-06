function result = status_name(status)
% STATUS_NAME C library metadata.
%   result = ricemath.orthopoly.status_name(status)
%   Status is a dimensionless integer. Output is text or the maximum order.
%   Errors: ricemath:orthopoly:invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_orthopoly_mex('status_name', status);
end
