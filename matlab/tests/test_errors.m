function test_errors()
    % Verify the one-output and two-output error forms for each fixture error kind.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function check_form(kind, status, name, slice, args, fields)
%! % One output throws the kind identifier; two outputs return err and never throw.
%! try
%!     feval(['ricemath.orthopoly.', name], args{:});
%!     error('test:missing', 'Expected an error');
%! catch exception
%!     assert(exception.identifier, ['ricemath:orthopoly:', kind]);
%!     assert(~isempty(exception.message));
%! end
%! [result, err] = ricemath_orthopoly_call(name, slice, args{:});
%! assert(isempty(result));
%! assert(err.status, status);
%! assert(err.kind_name, kind);
%! assert(ischar(err.message) && ~isempty(err.message));
%! assert(sort(fieldnames(err)), sort([{'status'; 'kind_name'; 'message'}; fields(:)]));
%!endfunction

%!test
%! [result, err] = ricemath_orthopoly_call('chebyshev_t', false, 3, 0.5);
%! assert(result, ricemath.orthopoly.chebyshev_t(3, 0.5));
%! assert(isempty(err));

%!test
%! check_form('invalid_input', 1, 'chebyshev_t', false, {2, NaN}, {'name'; 'reason'});

%!test
%! check_form('order_too_large', 2, 'chebyshev_t', false, {2000000, 0.5}, ...
%!            {'name'; 'value'; 'limit'});
%! [~, err] = ricemath_orthopoly_call('chebyshev_t', false, 2000000, 0.5);
%! assert(err.value, 2000000);
%! assert(err.limit, 1048576);
%! assert(err.message, [err.name, ' = 2000000 is above the limit 1048576']);

%!test
%! check_form('length_mismatch', 3, 'stieltjes', true, {[0, 1], [1, 1], 3}, {'name'});

%!test
%! check_form('empty_slice', 4, 'chebyshev_series', true, {[], 0}, {'name'});
