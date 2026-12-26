Plan: fix gate failures: perlcritic in perl Orthopoly.pm, miss_hit line length in matlab/tests/test_measured.m, mex_core.c complexity.
Done: perlcritic and mh_style already clean on head. Split mexFunction dispatch into evaluate_bound (complexity) and made fv/fs const (cppcheck). gcc, clang-tidy, cppcheck pass on mex_core.c.
