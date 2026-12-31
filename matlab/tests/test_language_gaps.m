function test_language_gaps()
    % Replay the missing table and wavefront bindings against generated references.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function rows = references(name)
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! text = fileread(fullfile(root, 'tests', 'fixtures', name));
%! lines = strsplit(text, "\n");
%! lines = lines(cellfun(@(line) ~isempty(line) && line(1) ~= '#', lines));
%! rows = cellfun(@(line) strsplit(line, "\t"), lines(2:end), 'UniformOutput', false);
%!endfunction

%!test
%! % Given the MATLAB package, when the 13 public names are resolved, then each exists.
%! names = {'assoc_legendre_p_all', 'assoc_legendre_p_orthonormal_all', ...
%!          'assoc_legendre_p_schmidt_all', 'zernike_fit', 'zernike_fit_work_len', ...
%!          'zernike_nm_to_noll', 'zernike_nm_to_osa', 'zernike_noll_to_nm', ...
%!          'zernike_osa_to_nm', 'zernike_rms', 'zernike_rms_total', ...
%!          'zernike_wavefront', 'zernike_wavefront_with_gradient'};
%! for index = 1:numel(names)
%!     assert(~isempty(which(['ricemath.orthopoly.', names{index}])), names{index});
%! end

%!test
%! % Given associated Legendre references, when packed tables are called,
%! % then all three normalisations and both phases reproduce their entries.
%! rows = references('assoc_legendre.tsv');
%! suffixes = {'', '_orthonormal', '_schmidt'};
%! for index = 1:numel(rows)
%!     r = rows{index};
%!     l = str2double(r{2});
%!     m = str2double(r{3});
%!     if ~strcmp(r{1}, 'val') || l > 16 || m < 0
%!         continue;
%!     end
%!     for kind = 1:3
%!         name = ['ricemath.orthopoly.assoc_legendre_p', suffixes{kind}, '_all'];
%!         for precision = {'double', 'single'}
%!             x = feval(precision{1}, str2double(r{4}));
%!             for phase = 0:1
%!                 result = feval(name, l, x, phase);
%!                 want = str2double(r{4 + kind}) * (-1) ^ (m * phase);
%!                 tolerance = 2e-11;
%!                 if isa(x, 'single')
%!                     tolerance = 2e-5;
%!                 end
%!                 assert(isa(result, precision{1}));
%!                 assert(size(result), [(l + 1) * (l + 2) / 2, 1]);
%!                 assert(result(l * (l + 1) / 2 + m + 1), want, ...
%!                        tolerance * max(1, abs(want)));
%!             end
%!         end
%!     end
%! end

%!test
%! % Given Zernike reference terms, when one coefficient is set,
%! % then index round trips, wavefronts, gradients and RMS reproduce that term.
%! rows = references('zernike.tsv');
%! for index = 1:numel(rows)
%!     r = rows{index};
%!     n = str2double(r{2});
%!     m = str2double(r{3});
%!     if n > 4 || ~any(strcmp(r{1}, {'xy', 'ms'}))
%!         continue;
%!     end
%!     for order = 0:1
%!         label = 'osa';
%!         if order == 1
%!             label = 'noll';
%!         end
%!         j = feval(['ricemath.orthopoly.zernike_nm_to_', label], n, m);
%!         nm = feval(['ricemath.orthopoly.zernike_', label, '_to_nm'], j);
%!         assert([nm.n, nm.m], [n, m]);
%!         slot = j + 1 - order;
%!         for norm = 0:1
%!             for precision = {'double', 'single'}
%!                 coeffs = zeros(slot, 1, precision{1});
%!                 coeffs(end) = 1;
%!                 tolerance = 3e-5;
%!                 if strcmp(r{1}, 'ms')
%!                     want = 1;
%!                     if norm == 0
%!                         want = sqrt(str2double(r{5}));
%!                     end
%!                     total = ricemath.orthopoly.zernike_rms_total(coeffs, order, norm);
%!                     value = ricemath.orthopoly.zernike_rms(coeffs, order, norm);
%!                     assert(total, want, tolerance);
%!                     assert(value, want * (n ~= 0), tolerance);
%!                 else
%!                     x = str2double(r{4});
%!                     y = str2double(r{5});
%!                     result = ricemath.orthopoly.zernike_wavefront_with_gradient( ...
%!                         coeffs, order, norm, x, y);
%!                     want = cellfun(@str2double, r(6 + 3 * norm:8 + 3 * norm));
%!                     assert([result.value, result.dx, result.dy], want, tolerance);
%!                     value = ricemath.orthopoly.zernike_wavefront( ...
%!                         coeffs, order, norm, hypot(x, y), atan2(y, x));
%!                     assert(value, want(1), tolerance);
%!                     assert(isa(result.dx, precision{1}));
%!                     assert(isa(value, precision{1}));
%!                 end
%!             end
%!         end
%!     end
%! end

%!test
%! % Given reference samples of each low-order basis term, when fitted,
%! % then its coefficient is one and all other fitted coefficients are zero.
%! rows = references('zernike.tsv');
%! for order = 0:1
%!     for norm = 0:1
%!         for term = 0:2
%!             samples = rows(cellfun(@(r) strcmp(r{1}, 'xy') && ...
%!                 str2double(r{2}) == term && str2double(r{3}) == term, rows));
%!             xs = cellfun(@(r) str2double(r{4}), samples);
%!             ys = cellfun(@(r) str2double(r{5}), samples);
%!             values = cellfun(@(r) str2double(r{6 + 3 * norm}), samples);
%!             label = 'osa';
%!             if order == 1
%!                 label = 'noll';
%!             end
%!             j = feval(['ricemath.orthopoly.zernike_nm_to_', label], term, term);
%!             slot = j + 1 - order;
%!             want = zeros(slot, 1);
%!             want(end) = 1;
%!             for precision = {'double', 'single'}
%!                 result = ricemath.orthopoly.zernike_fit(order, norm, ...
%!                     feval(precision{1}, xs), ys, values, slot);
%!                 assert(result, want, 3e-5);
%!                 assert(isa(result, precision{1}));
%!             end
%!             assert(ricemath.orthopoly.zernike_fit_work_len(slot), (slot + 1) ^ 2);
%!         end
%!     end
%! end

%!test
%! % Given invalid inputs, when the new bindings run, then the C status is preserved.
%! calls = {@() ricemath.orthopoly.assoc_legendre_p_all(-1, 0, 0), ...
%!          @() ricemath.orthopoly.assoc_legendre_p_orthonormal_all(2, 2, 0), ...
%!          @() ricemath.orthopoly.assoc_legendre_p_schmidt_all(2, 0, 2), ...
%!          @() ricemath.orthopoly.zernike_nm_to_osa(2, 1), ...
%!          @() ricemath.orthopoly.zernike_nm_to_noll(1, 2), ...
%!          @() ricemath.orthopoly.zernike_osa_to_nm(-1), ...
%!          @() ricemath.orthopoly.zernike_noll_to_nm(0), ...
%!          @() ricemath.orthopoly.zernike_fit_work_len(0.5), ...
%!          @() ricemath.orthopoly.zernike_wavefront(1, 2, 0, 0, 0), ...
%!          @() ricemath.orthopoly.zernike_wavefront_with_gradient(1, 0, 0, 2, 0), ...
%!          @() ricemath.orthopoly.zernike_rms(1, 0, 2), ...
%!          @() ricemath.orthopoly.zernike_rms_total(NaN, 0, 0), ...
%!          @() ricemath.orthopoly.zernike_fit(0, 0, 0, 0, 1, 2)};
%! for index = 1:numel(calls)
%!     try
%!         calls{index}();
%!         error('test:missing', 'Expected invalid input');
%!     catch exception
%!         assert(exception.identifier, 'ricemath:orthopoly:invalid_input');
%!     end
%! end

%!test
%! % Given unequal fit sample vectors, when called, then length_mismatch is raised.
%! try
%!     ricemath.orthopoly.zernike_fit(0, 0, [0, 1], 0, [1, 1], 1);
%!     error('test:missing', 'Expected a length mismatch');
%! catch exception
%!     assert(exception.identifier, 'ricemath:orthopoly:length_mismatch');
%! end

%!test
%! % Given index arrays and single inputs, when converted, then integer outputs stay double.
%! for label = {'osa', 'noll'}
%!     to = ['ricemath.orthopoly.zernike_nm_to_', label{1}];
%!     from = ['ricemath.orthopoly.zernike_', label{1}, '_to_nm'];
%!     j = feval(to, single([0, 1, 2]), single([0, -1, 2]));
%!     result = feval(from, j);
%!     assert(isa(j, 'double'));
%!     assert(result.n, [0, 1, 2]);
%!     assert(result.m, [0, -1, 2]);
%! end
%! assert(isa(ricemath.orthopoly.zernike_fit_work_len(single(3)), 'double'));

%!test
%! % Given invalid shapes and types, when converted, then no coercion bypasses validation.
%! calls = {@() ricemath.orthopoly.zernike_osa_to_nm('a'), ...
%!          @() ricemath.orthopoly.zernike_fit_work_len('a'), ...
%!          @() ricemath.orthopoly.zernike_nm_to_osa(1, 0.5), ...
%!          @() ricemath.orthopoly.assoc_legendre_p_all([1, 2], 0, 0), ...
%!          @() ricemath.orthopoly.zernike_rms(ones(2), 0, 0), ...
%!          @() ricemath.orthopoly.zernike_fit(0, 0, zeros(2), zeros(2), ones(2), 1)};
%! for index = 1:numel(calls)
%!     try
%!         calls{index}();
%!         error('test:missing', 'Expected invalid input');
%!     catch exception
%!         assert(exception.identifier, 'ricemath:orthopoly:invalid_input');
%!     end
%! end

%!test
%! % Given an overflowing workspace request, when queried, then it fails before allocation.
%! try
%!     ricemath.orthopoly.zernike_fit_work_len(2 ^ 32);
%!     error('test:missing', 'Expected an excessive order');
%! catch exception
%!     assert(exception.identifier, 'ricemath:orthopoly:order_too_large');
%! end
