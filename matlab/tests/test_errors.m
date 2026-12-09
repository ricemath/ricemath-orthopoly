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
%!     thrown_message = exception.message;
%! end
%! [result, err] = ricemath_orthopoly_call(name, slice, args{:});
%! assert(isempty(result));
%! assert(err.status, status);
%! assert(err.kind_name, kind);
%! assert(err.message, thrown_message);
%! assert(sort(fieldnames(err)), sort([{'status'; 'kind_name'; 'message'}; fields(:)]));
%!endfunction

%!test
%! [result, err] = ricemath_orthopoly_call('chebyshev_t', false, 3, 0.5);
%! assert(result, ricemath.orthopoly.chebyshev_t(3, 0.5));
%! assert(isempty(err));

%!test
%! check_form('invalid_input', 1, 'chebyshev_t', false, {2, NaN}, {'name'; 'reason'});
%! [~, err] = ricemath_orthopoly_call('chebyshev_t', false, 2, NaN);
%! assert(err.name, 'x');
%! assert(err.reason, 'must be finite');
%! assert(err.message, 'invalid input x: must be finite');

%!test
%! check_form('order_too_large', 2, 'chebyshev_t', false, {2000000, 0.5}, ...
%!            {'name'; 'value'; 'limit'});
%! [~, err] = ricemath_orthopoly_call('chebyshev_t', false, 2000000, 0.5);
%! assert(err.name, 'n');
%! assert(err.value, 2000000);
%! assert(err.limit, 1048576);
%! assert(err.message, [err.name, ' = 2000000 is above the limit 1048576']);

%!test
%! check_form('length_mismatch', 3, 'stieltjes', true, {[0, 1], [1, 1], 3}, {'name'});

%!test
%! check_form('empty_slice', 4, 'chebyshev_series', true, {[], 0}, {'name'});

%!test
%! [~, err] = ricemath_orthopoly_call('chebyshev_series', true, [], 0);
%! assert(err.name, 'coeffs');
%! assert(err.message, 'slice coeffs is empty');

%!test
%! % SVERIF D5: utility shapes and every status name.
%! names = {'ok', 'invalid_input', 'order_too_large', 'length_mismatch', 'empty_slice', ...
%!          'no_convergence', 'null_pointer', 'panic', 'unknown_error', 'unknown_family'};
%! for code = 0:9
%!     assert(ricemath.orthopoly.status_name(code), names{code + 1});
%! end
%! assert(ricemath.orthopoly.max_order(), 1048576);
%! assert(ischar(ricemath.orthopoly.version()));

%!test
%! % SVERIF D5: unknown family and single precision payloads; a later call is unaffected.
%! first = ricemath.orthopoly.chebyshev_t(3, 0.5);
%! [result, err] = ricemath_orthopoly_call('family_check', false, 99, 0, 0);
%! assert(isempty(result));
%! assert(err.status, 9);
%! assert(err.kind_name, 'unknown_family');
%! check_form('invalid_input', 1, 'chebyshev_t', false, {2, single(NaN)}, {'name'; 'reason'});
%! for nodes = {[0, 0], single([0, 0])}
%!     [~, err] = ricemath_orthopoly_call('stieltjes', true, nodes{1}, [1, 1], 2);
%!     assert(err.status, 5);
%!     assert(err.kind_name, 'no_convergence');
%! end
%! assert(ricemath.orthopoly.chebyshev_t(3, 0.5), first);

%!test
%! % SVERIF D5: payload of each reachable status with single precision input.
%! check_form('order_too_large', 2, 'chebyshev_t', false, {2000000, single(0.5)}, ...
%!            {'name'; 'value'; 'limit'});
%! [~, err] = ricemath_orthopoly_call('chebyshev_t', false, 2000000, single(0.5));
%! assert(err.name, 'n');
%! assert(err.value, 2000000);
%! assert(err.limit, 1048576);
%! check_form('length_mismatch', 3, 'stieltjes', true, ...
%!            {single([0, 1]), single([1, 1]), 3}, {'name'});
%! check_form('empty_slice', 4, 'chebyshev_series', true, {single([]), 0}, {'name'});
%! [~, err] = ricemath_orthopoly_call('chebyshev_series', true, single([]), 0);
%! assert(err.name, 'coeffs');
%! assert(err.message, 'slice coeffs is empty');
