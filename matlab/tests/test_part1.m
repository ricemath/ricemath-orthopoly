function test_part1()
    % Verify scalar bindings, broadcasting, errors, and generated wrappers.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! assert(ricemath.orthopoly.legendre_p(2, 0.5), -0.125);
%! assert(size(ricemath.orthopoly.legendre_p([1; 2], [0, 0.5, 1])), [2, 3]);
%! assert(ricemath.orthopoly.legendre_p([1; 2], [0, 0.5, 1]), ...
%!        [0, 0.5, 1; -0.5, -0.125, 1]);
%! assert(isempty(ricemath.orthopoly.legendre_p(2, zeros(0, 3))));

%!test
%! try
%!     ricemath.orthopoly.legendre_p(2, Inf);
%!     error('test:missing', 'Expected an error');
%! catch exception
%!     assert(exception.identifier, 'ricemath:orthopoly:invalid_input');
%! end

%!test
%! text = fileread('Cargo.toml');
%! version = regexp(text, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.orthopoly.version(), version{1});
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(names));
%! assert(sort(names(:)), sort(ricemath_orthopoly_mex('functions')));
%! for index = 1:numel(names)
%!     assert(exist(fullfile('matlab/generated/+ricemath/+orthopoly', ...
%!                           [names{index}, '.m']), 'file'), 2);
%! end

%!test
%! % Expected bits come from one direct Rust run of the fixture_results example.
%! lines = strsplit(fileread(getenv('RICEMATH_ORTHOPOLY_RESULTS')), '\n');
%! for precision = {'f64', 'f32'}
%!     for name = {'legendre_p', 'hermite_h', 'laguerre_l'}
%!         prefix = sprintf('CALL\t%s\t%s\t', precision{1}, name{1});
%!         selected = find(strncmp(lines, prefix, numel(prefix)));
%!         found = false;
%!         for row = selected
%!             columns = strsplit(lines{row}, '\t');
%!             if ~strcmp(columns{5}, '0'); continue; end
%!             args = strsplit(columns{4});
%!             if str2double(args{1}(2:end)) < 2; continue; end
%!             bits = columns{6}(2:end);
%!             if strcmp(precision{1}, 'f64')
%!                 value = hex2num(args{2}(2:end));
%!                 expected = typecast(hex2num(bits), 'uint64');
%!                 actual = typecast(feval(['ricemath.orthopoly.', name{1}], ...
%!                                   str2double(args{1}(2:end)), value), 'uint64');
%!             else
%!                 value = typecast(uint32(hex2dec(args{2}(2:end))), 'single');
%!                 expected = uint32(hex2dec(bits));
%!                 actual = typecast(feval(['ricemath.orthopoly.', name{1}], ...
%!                                   str2double(args{1}(2:end)), value), 'uint32');
%!             end
%!             assert(actual, expected);
%!             found = true;
%!             break;
%!         end
%!         assert(found);
%!     end
%! end

%!test
%! result = ricemath.orthopoly.legendre_p_with_derivative(2, single([0, 0.5]));
%! assert(result.value, single([-0.5, -0.125]));
%! assert(result.derivative, single([0, 1.5]));
%! support = ricemath.orthopoly.family_support(0, 0, 0);
%! assert(support.lo, -1);
%! assert(support.hi, 1);
%! pair = ricemath.orthopoly.recurrence_coefficients(0, 0, 0, 0);
%! assert(isfield(pair, 'alpha') && isfield(pair, 'beta'));
%! assert(ricemath.orthopoly.family_check(0, 0, 0), 0);
%! assert(ricemath.orthopoly.family_is_symmetric(0, single(0), 0), single(1));
%! assert(ricemath.orthopoly.status_name(1), 'invalid_input');
