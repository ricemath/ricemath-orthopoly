function test_replay()
    % Replay every fixture result line through the public wrappers and compare exact bits.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function value = decode_one(token, single_precision)
%! % A token is "nan" or the hex bits of one value.
%! if strcmp(token, 'nan')
%!     value = NaN;
%!     if single_precision
%!         value = single(value);
%!     end
%! elseif single_precision
%!     value = typecast(uint32(hex2dec(token)), 'single');
%! else
%!     value = hex2num(token);
%! end
%!endfunction

%!function args = decode_args(text, single_precision)
%! % Turn the argument column into wrapper arguments; F tokens are family, a and b.
%! args = {};
%! family_ids = {'legendre', 'chebyshev_t', 'chebyshev_u', 'hermite_h', 'hermite_he', ...
%!               'laguerre', 'gegenbauer', 'jacobi'};
%! for token = ostrsplit(text, ' ')
%!     token = token{1};
%!     if isempty(token)
%!         continue;
%!     end
%!     switch token(1)
%!         case 'i'
%!             args{end + 1} = str2double(token(2:end));
%!         case 'x'
%!             args{end + 1} = decode_one(token(2:end), single_precision);
%!         case 'a'
%!             parts = ostrsplit(token(2:end), ',');
%!             nan_bits = '7ff8000000000000';
%!             if single_precision
%!                 nan_bits = '7fc00000';
%!             end
%!             parts(strcmp(parts, 'nan')) = {nan_bits};
%!             if numel(token) == 1
%!                 values = [];
%!             elseif single_precision
%!                 values = typecast(uint32(hex2dec(char(parts))), 'single');
%!             else
%!                 values = hex2num(char(parts));
%!             end
%!             args{end + 1} = values(:);
%!         case 'F'
%!             parts = ostrsplit(token(2:end), ':');
%!             extra = zeros(1, 2);
%!             for index = 2:numel(parts)
%!                 extra(index - 1) = decode_one(parts{index}, single_precision);
%!             end
%!             extra(end + 1:2) = 0;
%!             args = [args, {find(strcmp(family_ids, parts{1})) - 1, extra(1), extra(2)}];
%!         otherwise
%!             error('test:format', 'Unknown argument token %s', token);
%!     end
%! end
%! if single_precision
%!     args = cellfun(@single, args, 'UniformOutput', false);
%! end
%!endfunction

%!function text = encode(value, single_precision)
%! % The same text as the Rust core: hex bits, or nan for any NaN.
%! value = value(:);
%! if single_precision
%!     value = single(value);
%! else
%!     value = double(value);
%! end
%! hex = cellstr(num2hex(value));
%! hex(isnan(value)) = {'nan'};
%! text = strjoin(hex', ',');
%!endfunction

%!function text = output_text(name, result, single_precision)
%! % Render the wrapper result like the output column of the results file.
%! if strcmp(name, 'family_check')
%!     text = '';
%!     return;
%! end
%! if isstruct(result)
%!     result = struct2cell(result);
%! else
%!     result = {result};
%! end
%! pattern = '(_all$|^gauss_|^recurrence_table$|^stieltjes$|^lanczos$)';
%! is_array = ~isempty(regexp(name, pattern, 'once'));
%! parts = cell(size(result));
%! for index = 1:numel(result)
%!     if strcmp(name, 'family_is_symmetric')
%!         parts{index} = sprintf('i%d', result{index});
%!     elseif is_array
%!         parts{index} = ['a', encode(result{index}, single_precision)];
%!     else
%!         parts{index} = ['x', encode(result{index}, single_precision)];
%!     end
%! end
%! text = strjoin(parts, ' ');
%!endfunction

%!function code = status_of(kind)
%! % Map a status name back to its C code through the gateway names.
%! code = -1;
%! for candidate = 1:9
%!     if strcmp(ricemath.orthopoly.status_name(candidate), kind)
%!         code = candidate;
%!     end
%! end
%!endfunction

%!function path = results_path()
%! path = getenv('RICEMATH_ORTHOPOLY_RESULTS');
%! if isempty(path)
%!     error('test:unset', 'RICEMATH_ORTHOPOLY_RESULTS is not set');
%! end
%!endfunction

%!function [count, differences, seen] = replay(path)
%! % Replay all CALL lines; differences holds {line, function, text} rows.
%! stream = fopen(path, 'r');
%! assert(stream >= 0, 'Cannot open RICEMATH_ORTHOPOLY_RESULTS');
%! cleanup = onCleanup(@() fclose(stream));
%! count = 0;
%! differences = {};
%! seen = {};
%! ended = false;
%! row = 0;
%! while true
%!     line = fgetl(stream);
%!     if ~ischar(line)
%!         break;
%!     end
%!     row = row + 1;
%!     columns = ostrsplit(line, char(9), false);
%!     if strcmp(columns{1}, 'END')
%!         ended = true;
%!         assert(str2double(columns{2}), count, 'END count differs from the CALL lines');
%!         continue;
%!     end
%!     well_formed = ~ended && numel(columns) == 6 && strcmp(columns{1}, 'CALL');
%!     assert(well_formed, 'Malformed line %d', row);
%!     count = count + 1;
%!     if mod(count, 5000) == 0
%!         printf('replay: %d calls completed\n', count);
%!     end
%!     name = columns{3};
%!     single_precision = strcmp(columns{2}, 'f32');
%!     if ~any(strcmp(seen, name))
%!         seen{end + 1} = name;
%!     end
%!     args = decode_args(columns{4}, single_precision);
%!     status = 0;
%!     actual = '-';
%!     try
%!         value = feval(['ricemath.orthopoly.', name], args{:});
%!         actual = output_text(name, value, single_precision);
%!     catch exception
%!         prefix = 'ricemath:orthopoly:';
%!         if ~strncmp(exception.identifier, prefix, numel(prefix))
%!             rethrow(exception);
%!         end
%!         status = status_of(exception.identifier(numel(prefix) + 1:end));
%!     end
%!     same_output = strcmp(actual, columns{6}) || ...
%!                   (isempty(actual) && isempty(columns{6}));
%!     if status ~= str2double(columns{5}) || ~same_output
%!         differences(end + 1, :) = {row, name, sprintf('status %d/%s', status, columns{5})};
%!     end
%! end
%! assert(ended, 'Missing END line');
%!endfunction

%!test
%! started = tic();
%! [count, differences, seen] = replay(results_path());
%! generated = dir(fullfile(fileparts(which('ricemath_orthopoly_call')), '..', 'generated', ...
%!                          '+ricemath', '+orthopoly', '*.m'));
%! bound = setdiff(strrep({generated.name}, '.m', ''), {'max_order', 'status_name', 'version'});
%! % The associated Legendre, spherical harmonic and Zernike functions
%! % are replayed by test_special.m.
%! special = '^(assoc_legendre|complex_spherical|real_spherical|zernike)';
%! bound = bound(cellfun(@isempty, regexp(bound, special)));
%! missing = setdiff(bound, seen);
%! printf('replayed %d lines in %.1f s, %d differences\n', count, toc(started), rows(differences));
%! for index = 1:min(10, rows(differences))
%!     printf('line %d, %s: %s\n', differences{index, :});
%! end
%! assert(rows(differences), 0);
%! assert(isempty(missing), ['No result line for: ', strjoin(missing, ', ')]);

%!test
%! saved = getenv('RICEMATH_ORTHOPOLY_RESULTS');
%! setenv('RICEMATH_ORTHOPOLY_RESULTS', '');
%! try
%!     results_path();
%!     message = '';
%! catch exception
%!     message = exception.message;
%! end
%! setenv('RICEMATH_ORTHOPOLY_RESULTS', saved);
%! assert(~isempty(strfind(message, 'RICEMATH_ORTHOPOLY_RESULTS')));
