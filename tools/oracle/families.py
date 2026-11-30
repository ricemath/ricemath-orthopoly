"""The definitions of the classical families, written once for the generator.

Each family is given by the coefficients of the three-term recurrence of DLMF 18.9.1
(p_{k+1} = (A_k x + B_k) p_k - C_k p_{k-1}, p_0 = 1), by the monic recurrence coefficients
alpha_k, beta_k of DLMF 3.5.30 (beta_0 = the integral of the weight), by its weight, its
support and the closed form of its moments. The functions work on any number type that has
+, -, *, / (mpmath mpf at high precision for route O, numpy float64 and float32 for the
measured tolerance factor k). Nothing here calls the crate.
"""

import math

import mpmath
import numpy as np

# name: (number of parameters, parameter names, symmetric weight)
FAMILIES = {
    "legendre": (0, (), True),
    "chebyshev_t": (0, (), True),
    "chebyshev_u": (0, (), True),
    "hermite_h": (0, (), True),
    "hermite_he": (0, (), True),
    "laguerre": (1, ("alpha",), False),
    "gegenbauer": (1, ("lambda",), True),
    "jacobi": (2, ("alpha", "beta"), False),
}


def abc(fam, k, a, b, one):
    """A_k, B_k, C_k of DLMF 18.9.1 (Table 18.9.1; Jacobi 18.9.2, with the k = 0 step
    written as P_1 = (a + 1) + (a + b + 2)(x - 1) / 2). `one` is 1 in the number type."""
    k1 = one * k
    z = one * 0
    if fam == "legendre":
        return (2 * k1 + 1) / (k1 + 1), z, k1 / (k1 + 1)
    if fam == "chebyshev_t":
        return (one if k == 0 else 2 * one), z, one
    if fam == "chebyshev_u":
        return 2 * one, z, one
    if fam == "hermite_h":
        return 2 * one, z, 2 * k1
    if fam == "hermite_he":
        return one, z, k1
    if fam == "laguerre":
        return -one / (k1 + 1), (2 * k1 + a + 1) / (k1 + 1), (k1 + a) / (k1 + 1)
    if fam == "gegenbauer":
        return 2 * (k1 + a) / (k1 + 1), z, (k1 + 2 * a - 1) / (k1 + 1)
    if fam == "jacobi":
        if k == 0:
            return (a + b + 2) / 2, (a - b) / 2, z
        s = 2 * k1 + a + b
        den = 2 * (k1 + 1) * (k1 + a + b + 1) * s
        return ((s + 1) * (s + 2) * s / den, (s + 1) * (a * a - b * b) / den,
                2 * (k1 + a) * (k1 + b) * (s + 2) / den)
    raise KeyError(fam)


def run(fam, n, x, a, b, one):
    """p_0..p_n, p'_0..p'_n at x by the recurrence and its derivative, and the error scales
    M_k = (k + 1) * max_{j <= k} |p_j(x)| and M'_k = (k + 1) * max_{j <= k} |p_j'(x)| (k steps
    of a forward recurrence, each with a rounding error of the order of eps times the largest
    term met so far). Returns four lists of length n + 1."""
    p, d = [one], [one * 0]
    pm, dm = one * 0, one * 0
    for k in range(n):
        A, B, C = abc(fam, k, a, b, one)
        pk, dk = p[-1], d[-1]
        p.append((A * x + B) * pk - C * pm)
        d.append(A * pk + (A * x + B) * dk - C * dm)
        pm, dm = pk, dk
    m, md = [], []
    big, bigd = one * 0, one * 0
    for k in range(n + 1):
        big, bigd = max(big, abs(p[k])), max(bigd, abs(d[k]))
        m.append((k + 1) * big)
        md.append((k + 1) * bigd)
    return p, d, m, md


def _safe(f):
    """An mpmath function that gives 0 where the value is 0 (mpmath cannot prove a 0 to the
    asked precision and raises ValueError; then it is called again with zeroprec)."""
    def g(*args):
        try:
            return f(*args)
        except ValueError:
            return f(*args, zeroprec=4 * mpmath.mp.prec)
    return g


def mp_value(fam, n, x, a, b):
    """p_n(x) and p_n'(x) from the mpmath functions (no recurrence). The derivative uses the
    shifted-parameter forms of DLMF 18.9.15, 18.9.19, 18.9.21, 18.9.23, 18.9.25, 18.9.27."""
    S2 = mpmath.sqrt(2)
    if fam == "legendre":
        v = _safe(mpmath.legendre)(n, x)
        d = _safe(mpmath.gegenbauer)(n - 1, mpmath.mpf(3) / 2, x) if n else mpmath.mpf(0)
    elif fam == "chebyshev_t":
        v = _safe(mpmath.chebyt)(n, x)
        d = n * _safe(mpmath.chebyu)(n - 1, x) if n else mpmath.mpf(0)
    elif fam == "chebyshev_u":
        v = _safe(mpmath.chebyu)(n, x)
        d = 2 * _safe(mpmath.gegenbauer)(n - 1, 2, x) if n else mpmath.mpf(0)
    elif fam == "hermite_h":
        v = _safe(mpmath.hermite)(n, x)
        d = 2 * n * _safe(mpmath.hermite)(n - 1, x) if n else mpmath.mpf(0)
    elif fam == "hermite_he":
        he = lambda m: _safe(mpmath.hermite)(m, x / S2) / S2**m  # noqa: E731
        v = he(n)
        d = n * he(n - 1) if n else mpmath.mpf(0)
    elif fam == "laguerre":
        v = _safe(mpmath.laguerre)(n, a, x)
        d = -_safe(mpmath.laguerre)(n - 1, a + 1, x) if n else mpmath.mpf(0)
    elif fam == "gegenbauer":
        v = _safe(mpmath.gegenbauer)(n, a, x)
        d = 2 * a * _safe(mpmath.gegenbauer)(n - 1, a + 1, x) if n else mpmath.mpf(0)
    elif fam == "jacobi":
        v = _safe(mpmath.jacobi)(n, a, b, x)
        d = (n + a + b + 1) / 2 * _safe(mpmath.jacobi)(n - 1, a + 1, b + 1, x) if n else mpmath.mpf(0)
    else:
        raise KeyError(fam)
    return v, d


def monic(fam, k, a, b, one, lgamma=None):
    """alpha_k, beta_k of the monic recurrence (DLMF 3.5.30); beta_0 is the integral of the
    weight (Table 18.3.1, h_0). `lgamma` is the log-gamma function of the number type."""
    k1 = one * k
    z = one * 0
    pi = mpmath.pi if isinstance(one, mpmath.mpf) else one * math.pi
    if isinstance(one, mpmath.mpf):
        sqrt, exp = mpmath.sqrt, mpmath.exp
    else:
        sqrt = lambda t: type(one)(np.sqrt(type(one)(t)))  # noqa: E731
        exp = lambda t: type(one)(np.exp(type(one)(t)))  # noqa: E731
    lg = lgamma or (lambda t: mpmath.loggamma(t))
    if fam == "legendre":
        return z, (2 * one if k == 0 else k1 * k1 / (4 * k1 * k1 - 1))
    if fam == "chebyshev_t":
        return z, (pi if k == 0 else (one / 2 if k == 1 else one / 4))
    if fam == "chebyshev_u":
        return z, (pi / 2 if k == 0 else one / 4)
    if fam == "hermite_h":
        return z, (sqrt(pi) if k == 0 else k1 / 2)
    if fam == "hermite_he":
        return z, (sqrt(2 * pi) if k == 0 else k1)
    if fam == "laguerre":
        return 2 * k1 + a + 1, (exp(lg(a + 1)) if k == 0 else k1 * (k1 + a))
    if fam == "gegenbauer":
        if k == 0:
            return z, sqrt(pi) * exp(lg(a + one / 2) - lg(a + 1))
        return z, k1 * (k1 + 2 * a - 1) / (4 * (k1 + a) * (k1 + a - 1))
    if fam == "jacobi":
        s = 2 * k1 + a + b
        if k == 0:
            al = (b - a) / (a + b + 2)
            be = 2 ** (a + b + 1) * exp(lg(a + 1) + lg(b + 1) - lg(a + b + 2))
            return al, be
        al = (b * b - a * a) / (s * (s + 2))
        if k == 1:
            be = 4 * (1 + a) * (1 + b) / ((2 + a + b) ** 2 * (3 + a + b))
        else:
            be = 4 * k1 * (k1 + a) * (k1 + b) * (k1 + a + b) / (s * s * (s + 1) * (s - 1))
        return al, be
    raise KeyError(fam)


def support(fam):
    if fam in ("hermite_h", "hermite_he"):
        return (-math.inf, math.inf)
    if fam == "laguerre":
        return (0.0, math.inf)
    return (-1.0, 1.0)


def zero_bound(fam, n, a):
    """A bound B such that every zero of p_n lies in (-B, B) (Laguerre: in (0, B))."""
    if fam == "hermite_h":
        return math.sqrt(2 * n + 1)
    if fam == "hermite_he":
        return math.sqrt(4 * n + 2)
    if fam == "laguerre":
        return 4 * n + 2 * a + 2
    return 1.0


def beyond_zeros(fam, n, x, a):
    """True when x is outside the interval that holds every zero of p_n."""
    bound = zero_bound(fam, n, a)
    if fam == "laguerre":
        return x < 0 or x > bound
    return abs(x) > bound


def moment(fam, j, a, b):
    """The integral of x^j w(x) over the support, in mpmath (closed forms)."""
    if fam == "hermite_h":
        return mpmath.gamma(mpmath.mpf(j + 1) / 2) if j % 2 == 0 else mpmath.mpf(0)
    if fam == "hermite_he":
        if j % 2:
            return mpmath.mpf(0)
        return mpmath.sqrt(2 * mpmath.pi) * mpmath.fac2(j - 1) if j else mpmath.sqrt(2 * mpmath.pi)
    if fam == "laguerre":
        return mpmath.gamma(j + a + 1)
    if fam == "legendre":
        a, b = mpmath.mpf(0), mpmath.mpf(0)
    elif fam == "chebyshev_t":
        a = b = -mpmath.mpf(1) / 2
    elif fam == "chebyshev_u":
        a = b = mpmath.mpf(1) / 2
    elif fam == "gegenbauer":
        a = b = a - mpmath.mpf(1) / 2
    # Jacobi weight: x = 2t - 1 gives 2^(a+b+1) sum_i C(j,i) 2^i (-1)^(j-i) B(b+i+1, a+1).
    with mpmath.workdps(mpmath.mp.dps + 2 * j + 20):
        s = mpmath.mpf(0)
        for i in range(j + 1):
            s += mpmath.binomial(j, i) * mpmath.mpf(2) ** i * (-1) ** (j - i) * mpmath.beta(b + i + 1, a + 1)
        return +(mpmath.mpf(2) ** (a + b + 1) * s)
