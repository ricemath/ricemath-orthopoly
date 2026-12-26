function test_special()
    % Replay the associated Legendre and Zernike reference files and test rejected input.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function table = fixture_rows(name)
%! % The data rows of a reference file of tests/fixtures, read in place, split at tabs.
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! lines = strsplit(fileread(fullfile(root, 'tests', 'fixtures', name)), "\n");
%! lines = lines(cellfun(@(line) ~isempty(line) && line(1) ~= '#', lines));
%! table = cellfun(@(line) strsplit(line, "\t"), lines(2:end), 'UniformOutput', false);
%!endfunction

%!function ok = near(got, want, rel, abs_tol)
%! ok = strcmp(want, 'NA') || abs(got - str2double(want)) <= rel * abs(str2double(want)) + abs_tol;
%!endfunction

%!test
%! % Given assoc_legendre.tsv, when each function is called,
%! % then values agree with the Rust tolerance.
%! bad = 0;
%! rows = fixture_rows('assoc_legendre.tsv');
%! for index = 1:numel(rows)
%!     r = rows{index};
%!     l = str2double(r{2});
%!     m = str2double(r{3});
%!     if strcmp(r{4}, 'pi')
%!         a = pi;
%!     else
%!         a = str2double(r{4});
%!     end
%!     slack = 1;
%!     if l >= 200 && (strcmp(r{1}, 'dth') || abs(a) > 0.99)
%!         slack = 50;
%!     end
%!     suffixes = {'', '_orthonormal', '_schmidt'};
%!     for k = 1:3
%!         if strcmp(r{1}, 'dth')
%!             name = ['ricemath.orthopoly.assoc_legendre_p', suffixes{k}, '_with_dtheta'];
%!             s = feval(name, l, m, a, 0);
%!             got = s.dtheta;
%!         else
%!             got = feval(['ricemath.orthopoly.assoc_legendre_p', suffixes{k}], l, m, a, 0);
%!         end
%!         if ~near(got, r{4 + k}, 2e-11 * slack, 1e-14 * slack)
%!             bad = bad + 1;
%!         end
%!     end
%! end
%! assert(bad, 0);

%!test
%! % Given zernike.tsv, when radial values and gradients are called, then they agree.
%! bad = 0;
%! rows = fixture_rows('zernike.tsv');
%! for index = 1:numel(rows)
%!     r = rows{index};
%!     n = str2double(r{2});
%!     m = str2double(r{3});
%!     if strcmp(r{1}, 'rad')
%!         s = ricemath.orthopoly.zernike_radial_with_derivative(n, m, str2double(r{4}));
%!         if ~near(s.value, r{5}, 1e-10, 1e-12) || ~near(s.derivative, r{6}, 1e-10, 1e-12)
%!             bad = bad + 1;
%!         end
%!     elseif strcmp(r{1}, 'xy')
%!         for k = 0:1
%!             rho = str2double(r{4});
%!             phi = str2double(r{5});
%!             s = ricemath.orthopoly.zernike_with_gradient(n, m, rho, phi, k);
%!             got = [s.value, s.dx, s.dy];
%!             for j = 1:3
%!                 if ~near(got(j), r{5 + 3 * k + j}, 1e-10, 1e-12)
%!                     bad = bad + 1;
%!                 end
%!             end
%!         end
%!     end
%! end
%! assert(bad, 0);

%!test
%! % Given the spherical harmonics of degree 0, then they equal 1/sqrt(4*pi).
%! r = ricemath.orthopoly.complex_spherical_harmonic(0, 0, 0.3, 0.2, 0);
%! assert(r.re, 1 / sqrt(4 * pi), 1e-12);
%! assert(r.im, 0, 1e-12);
%! assert(ricemath.orthopoly.real_spherical_harmonic(0, 0, 0.3, 0.2, 0), 1 / sqrt(4 * pi), 1e-12);
%! assert(ricemath.orthopoly.zernike(0, 0, 0.5, 0.1, 0), 1, 1e-12);

%!test
%! % Given input that the C library rejects,
%! % then an error with the invalid_input identifier is raised.
%! calls = {@() ricemath.orthopoly.assoc_legendre_p(2, 3, 0.5, 0), ...
%!          @() ricemath.orthopoly.assoc_legendre_p(2, 1, 2, 0), ...
%!          @() ricemath.orthopoly.zernike_radial(3, 0, 0.5), ...
%!          @() ricemath.orthopoly.zernike_radial(4, 2, NaN), ...
%!          @() ricemath.orthopoly.zernike_with_gradient(4, 2, 2, 2, 0)};
%! for index = 1:numel(calls)
%!     try
%!         calls{index}();
%!         error('test:missing', 'Expected an error');
%!     catch exception
%!         assert(exception.identifier, 'ricemath:orthopoly:invalid_input');
%!     end
%! end
