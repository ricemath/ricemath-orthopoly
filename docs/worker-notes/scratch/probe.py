import math
import sys

sys.path.insert(0, "python")
import pyrmathorthopoly as op

print(op.BACKEND, op.__version__, op.__all__[-12:])
print(op.InvalidInputError.__mro__)


def t(f, *a):
    try:
        print(f.__name__, str(a)[:40], '->', str(f(*a))[:70])
    except Exception as e:
        print(f.__name__, str(a)[:40], type(e).__name__, e)


t(op.legendre_p, 2**21, .5)
t(op.legendre_p, 1, math.nan)
t(op.legendre_p, -1, .5)
t(op.legendre_p, 1.5, .5)
t(op.legendre_p, 1, "a")
t(op.legendre_p_all, .5, 0)
t(op.legendre_p_all, .5, -1)
t(op.legendre_p_all, .5, 2**21)
t(op.gauss_legendre, 0)
t(op.gauss_legendre, -1)
t(op.gauss_lobatto_legendre, 1)
t(op.gauss_radau_legendre, 0)
t(op.gauss_gen_laguerre, -1.0, 3)
t(op.gauss_jacobi, 0., -1., 3)
t(op.gegenbauer_c, 2, 0., .5)
t(op.gauss_from_recurrence, [], [])
t(op.gauss_from_recurrence, [0.0, 0.0], [1.0])
t(op.gauss_from_recurrence, [0.0], [0.0])
t(op.family_check, 99)
t(op.family_check, op.Family.JACOBI, -1.0, 0.0)
t(op.family_support, 5)
t(op.recurrence_coefficients, 7, 2**21, 0., 0.)
t(op.recurrence_table, 0, 0)
t(op.chebyshev_series, [], .5)
t(op.chebyshev_series, [1.0], math.inf)
t(op.stieltjes, [0., 1.], [1.], 2)
t(op.stieltjes, [0., 1.], [1., 1.], 3)
t(op.stieltjes, [0., 1.], [1., 1.], 0)
t(op.lanczos, [0., 1.], [1., -1.], 2)
t(op.lanczos, [], [], 1)
t(op.family_is_symmetric, 0)
t(op.max_order)
