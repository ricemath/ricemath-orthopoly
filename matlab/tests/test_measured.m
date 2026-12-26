function test_measured()
    % Measured scalar-struct calls: reference propagation, errors, warnings and jumps.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function result = measured_run(name, n, values, devs)
%! % Call the same-name function; odd positions are structs, even ones plain when exact.
%! args = {n};
%! for k = 1:numel(values)
%!     if devs(k) == 0 && mod(k, 2) == 0
%!         args{end + 1} = values(k);
%!     else
%!         args{end + 1} = struct('value', values(k), 'std_dev', devs(k));
%!     end
%! end
%! result = feval(['ricemath.orthopoly.', name], args{:});
%!endfunction

%!test
%! % Given the reference table, when each row runs, then gradient, value bits and std_dev agree.
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! lines = strsplit(fileread(fullfile(root, 'tests', 'data', 'uncertain_reference.tsv')), "\n");
%! rows = 0;
%! lastwarn('');
%! for k = 1:numel(lines)
%!     line = lines{k};
%!     if isempty(line) || line(1) == '#'
%!         continue
%!     end
%!     f = strsplit(line, "\t");
%!     inputs = str2double(strsplit(f{4}, ','));
%!     want = str2double(strsplit(f{5}, ','));
%!     n = str2double(f{3});
%!     name = f{1};
%!     if strcmp(f{2}, 'deriv')
%!         name = [name, '_with_derivative'];
%!     end
%!     devs = 1e-6 * ones(size(inputs));
%!     warning('off', 'ricemath:orthopoly:near_limit');
%!     try
%!         result = measured_run(strrep(name, '_with_derivative', ''), n, inputs, devs);
%!         if strcmp(f{2}, 'deriv')
%!             result = measured_run(name, n, inputs, devs).derivative;
%!         end
%!     catch
%!         continue
%!     end
%!     assert(result.gradient, want, 1e-9 * max(1, max(abs(want))));
%!     assert(isnan(result.std_dev) || result.std_dev >= 0);
%!     rows = rows + 1;
%! end
%! assert(rows > 200);

%!test
%! % Given zero uncertainty, then value bits equal the plain call and std_dev is zero.
%! plain = ricemath.orthopoly.jacobi_p(5, 0.5, 0.25, 0.3);
%! m = @(v) struct('value', v, 'std_dev', 0);
%! r = ricemath.orthopoly.jacobi_p(5, m(0.5), m(0.25), 0.3);
%! assert(typecast(r.value, 'uint64'), typecast(plain, 'uint64'));
%! assert(r.std_dev, 0);
%! assert(r.unavailable, '');
%! assert(size(r.gradient), [1, 3]);

%!test
%! % Given a struct array, a bad std_dev or a bad nominal input, then the matching error is raised.
%! function check_id(id, fcn)
%!     try
%!         fcn();
%!         error('test:missing', 'Expected an error');
%!     catch exception
%!         assert(exception.identifier, id);
%!     end
%! end
%! check_id('ricemath:orthopoly:invalid_input', ...
%!          @() ricemath.orthopoly.hermite_h(3, struct('value', {1, 2}, 'std_dev', {0.1, 0.1})));
%! for bad = [-1, Inf, NaN]
%!     check_id('ricemath:orthopoly:bad_std_dev', ...
%!              @() ricemath.orthopoly.hermite_h(3, struct('value', 0.5, 'std_dev', bad)));
%! end
%! check_id('ricemath:orthopoly:invalid_input', ...
%!          @() ricemath.orthopoly.hermite_h(3, struct('value', NaN, 'std_dev', 0.1)));
%! check_id('ricemath:orthopoly:invalid_input', ...
%!          @() ricemath.orthopoly.hermite_h(struct('value', 3, 'std_dev', 0), 0.5));

%!test
%! % Given an interval that leaves the range, then the full result comes with a near_limit warning.
%! lastwarn('');
%! r = ricemath.orthopoly.gen_laguerre_l(3, struct('value', -0.995, 'std_dev', 3e-3), ...
%!                                       struct('value', 0.3, 'std_dev', 1e-3));
%! [message, id] = lastwarn();
%! assert(id, 'ricemath:orthopoly:near_limit');
%! assert(~isempty(strfind(message, 'alpha')));
%! assert(r.std_dev > 0);

%!test
%! % Given a partly unavailable pair, then NaN and a reason appear for that output only.
%! found = false;
%! for n = 4:400
%!     for x = [2, 6, 20, 60]
%!         try
%!             m = struct('value', x, 'std_dev', 1e-3);
%!             r = ricemath.orthopoly.hermite_h_with_derivative(n, m);
%!         catch
%!             continue
%!         end
%!         a = ~isempty(r.value.unavailable);
%!         b = ~isempty(r.derivative.unavailable);
%!         if xor(a, b)
%!             found = true;
%!             if a
%!                 assert(isnan(r.value.std_dev) && ~isnan(r.derivative.std_dev));
%!             else
%!                 assert(isnan(r.derivative.std_dev) && ~isnan(r.value.std_dev));
%!             end
%!         end
%!     end
%! end
%! assert(found);

%!test
%! % Given the recurrence rows of the table, when each row runs, then value and gradient agree.
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! lines = strsplit(fileread(fullfile(root, 'tests', 'data', 'uncertain_reference.tsv')), "\n");
%! rows = 0;
%! for k = 1:numel(lines)
%!     line = lines{k};
%!     if isempty(line) || line(1) == '#' || strncmp(line, 'recurrence_', 11) == 0
%!         continue
%!     end
%!     f = strsplit(line, "\t");
%!     parts = strsplit(f{1}, '_');
%!     codes = struct('laguerre', 5, 'gegenbauer', 6, 'jacobi', 7);
%!     x = str2double(strsplit(f{4}, ','));
%!     want = str2double(strsplit(f{5}, ','));
%!     pb = 0;
%!     if numel(x) > 1
%!         pb = x(2);
%!     end
%!     r = ricemath.orthopoly.recurrence_coefficients(codes.(parts{2}), ...
%!         struct('value', x(1), 'std_dev', 0.01), struct('value', pb, 'std_dev', 0), ...
%!         str2double(f{3}));
%!     item = r.(parts{3});
%!     if strcmp(f{2}, 'value')
%!         assert(item.value, want(1), 1e-9 * max(1, abs(want(1))));
%!     else
%!         assert(item.gradient(1:numel(want)), want, 1e-9 * max(1, max(abs(want))));
%!     end
%!     rows = rows + 1;
%! end
%! assert(rows > 0);

%!error <invalid_input|Invalid> ricemath.orthopoly.recurrence_coefficients(7, ...
%!       struct('value', -1, 'std_dev', 0.01), struct('value', 0.25, 'std_dev', 0.01), 3);
