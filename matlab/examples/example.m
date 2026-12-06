% Example calls of the ricemath.orthopoly functions.
% Copyright (c) 2026 Kevin J. Rice
fprintf('P_3(0.5) = %.12g\n', ricemath.orthopoly.legendre_p(3, 0.5));
fprintf('T_4(0.25) = %.12g\n', ricemath.orthopoly.chebyshev_t(4, 0.25));
fprintf('H_3(1) = %.12g\n', ricemath.orthopoly.hermite_h(3, 1));
fprintf('L_2(2) = %.12g\n', ricemath.orthopoly.laguerre_l(2, 2));
rule = ricemath.orthopoly.gauss_legendre(3);
fprintf('weights sum = %.12g\n', sum(rule.weights));
[~, err] = ricemath_orthopoly_call('legendre_p', false, 2, NaN);
fprintf('status %d %s: %s\n', err.status, err.kind_name, err.message);
