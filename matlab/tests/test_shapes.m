function test_shapes()
    % Verify slice inputs and caller buffers against direct Rust results.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function value = decode(token, single_precision)
%! if token(1) == 'i'
%!     value = str2double(token(2:end));
%!     return;
%! end
%! parts = strsplit(token(2:end), ',');
%! if single_precision
%!     value = typecast(uint32(hex2dec(parts')), 'single');
%! else
%!     value = hex2num(char(parts));
%! end
%!endfunction

%!test
%! % Expected bits are from one direct Rust run of the fixture_results example.
%! lines = strsplit(fileread(getenv('RICEMATH_ORTHOPOLY_RESULTS')), '\n');
%! names = {'chebyshev_t_all', 'chebyshev_u_all', 'stieltjes', 'lanczos', ...
%!          'gauss_chebyshev_t', 'gauss_chebyshev_u', 'gegenbauer_c_all', ...
%!          'gauss_from_recurrence', 'hermite_h_all', 'hermite_he_all', ...
%!          'jacobi_p_all', 'laguerre_l_all', 'gen_laguerre_l_all', ...
%!          'legendre_p_all', 'gauss_legendre', 'gauss_lobatto_legendre', ...
%!          'gauss_radau_legendre', 'recurrence_table', 'gauss_hermite', ...
%!          'gauss_hermite_e', 'gauss_laguerre', 'gauss_gen_laguerre', ...
%!          'gauss_gegenbauer', 'gauss_jacobi', 'chebyshev_series', 'legendre_series'};
%! for precision = {'f64', 'f32'}
%!     is_single = strcmp(precision{1}, 'f32');
%!     for name = names
%!         prefix = sprintf('CALL\t%s\t%s\t', precision{1}, name{1});
%!         selected = find(strncmp(lines, prefix, numel(prefix)));
%!         found = false;
%!         for row = selected
%!             columns = strsplit(lines{row}, '\t');
%!             if ~strcmp(columns{5}, '0'); continue; end
%!             tokens = strsplit(columns{4});
%!             if strcmp(name{1}, 'recurrence_table')
%!                 % The first family replay is Legendre; expand its C family arguments.
%!                 assert(tokens{1}, 'Flegendre');
%!                 tokens = [{'i0', 'i0', 'i0'}, tokens(2:end)];
%!             end
%!             if ~isempty(strfind(name{1}, '_all')) && str2double(tokens{end}(2:end)) < 3
%!                 continue;
%!             end
%!             args = cellfun(@(s) decode(s, is_single), tokens, 'UniformOutput', false);
%!             if strcmp(name{1}, 'gauss_from_recurrence')
%!                 if numel(args{1}) < 3; continue; end
%!             elseif strncmp(name{1}, 'gauss_', 6) || ...
%!                    any(strcmp(name{1}, {'stieltjes', 'lanczos'}))
%!                 if args{end} < 3; continue; end
%!             end
%!             if is_single
%!                 args = cellfun(@single, args, 'UniformOutput', false);
%!             end
%!             actual = feval(['ricemath.orthopoly.', name{1}], args{:});
%!             if isstruct(actual)
%!                 actual = struct2cell(actual);
%!             else
%!                 actual = {actual};
%!             end
%!             expected = strsplit(columns{6});
%!             for field = 1:numel(expected)
%!                 value = decode(expected{field}, is_single);
%!                 assert(size(actual{field}), [numel(value), 1]);
%!                 if is_single
%!                     assert(typecast(actual{field}(:), 'uint32'), typecast(value(:), 'uint32'));
%!                 else
%!                     assert(typecast(actual{field}(:), 'uint64'), typecast(value(:), 'uint64'));
%!                 end
%!             end
%!             found = true;
%!             break;
%!         end
%!         assert(found);
%!     end
%! end

%!test
%! try
%!     ricemath.orthopoly.gauss_from_recurrence([0, 0], 2);
%!     error('test:missing', 'Expected a length error');
%! catch exception
%!     assert(exception.identifier, 'ricemath:orthopoly:length_mismatch');
%! end

%!test
%! % Row and column slices select the same C slice; any single selects f32.
%! for name = {'chebyshev_series', 'legendre_series'}
%!     call = ['ricemath.orthopoly.', name{1}];
%!     assert(feval(call, [1, 2, 3], 0.25), feval(call, [1; 2; 3], 0.25));
%!     assert(isa(feval(call, single([1, 2]), 0.25), 'single'));
%! end
%! for args = {{[], 0}, {ones(2), 0}, {[1, 2], [0, 1]}}
%!     try
%!         ricemath.orthopoly.chebyshev_series(args{1}{:});
%!         error('test:missing', 'Expected a slice error');
%!     catch exception
%!         if isempty(args{1}{1})
%!             assert(exception.identifier, 'ricemath:orthopoly:empty_slice');
%!         else
%!             assert(exception.identifier, 'ricemath:orthopoly:invalid_input');
%!         end
%!     end
%! end
%!test
%! for args = {{[0, 1], [1, 1], 0}, {[0, 1], [1, 1], 3}}
%!     try
%!         ricemath.orthopoly.stieltjes(args{1}{:});
%!         error('test:missing', 'Expected a length error');
%!     catch exception
%!         assert(exception.identifier, 'ricemath:orthopoly:length_mismatch');
%!     end
%! end
%! for length = [-1, 1.5, Inf]
%!     try
%!         ricemath.orthopoly.legendre_p_all(0.5, length);
%!         error('test:missing', 'Expected an invalid length');
%!     catch exception
%!         assert(exception.identifier, 'ricemath:orthopoly:invalid_input');
%!     end
%! end
