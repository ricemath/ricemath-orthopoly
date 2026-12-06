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
