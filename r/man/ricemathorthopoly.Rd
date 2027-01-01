\name{ricemathorthopoly}
\alias{ricemathorthopoly}
\alias{op_eval}
\alias{op_eval_derivative}
\alias{op_eval_derivative_propagate}
\alias{op_eval_all}
\alias{op_series}
\alias{op_gauss}
\alias{op_gauss_from_recurrence}
\alias{op_recurrence}
\alias{op_recurrence_table}
\alias{op_stieltjes}
\alias{op_lanczos}
\alias{op_family_check}
\alias{op_family_support}
\alias{op_family_is_symmetric}
\alias{op_version}
\alias{op_max_order}
\alias{op_status_name}
\title{Orthogonal polynomials and Gauss quadrature}
\description{
Values, derivatives, series sums, recurrence coefficients and Gauss rules of the
classical orthogonal polynomials. Each function calls the ricemath-orthopoly C library.
}
\usage{
op_eval(fn, n, x, params = numeric(0))
op_eval_derivative(fn, n, x, params = numeric(0))
op_eval_derivative_propagate(fn, n, x, params = numeric(0), std_x = 0,
  std_params = rep(0, length(params)), corr = NULL)
op_eval_all(fn, len, x, params = numeric(0))
op_series(kind = c("chebyshev", "legendre"), coeffs, x)
op_gauss(rule, n, params = numeric(0))
op_gauss_from_recurrence(alpha, beta)
op_recurrence(family, k, a = 0, b = 0)
op_recurrence_table(family, len, a = 0, b = 0)
op_stieltjes(nodes, weights, m = length(nodes))
op_lanczos(nodes, weights, m = length(nodes))
op_family_check(family, a = 0, b = 0)
op_family_support(family, a = 0, b = 0)
op_family_is_symmetric(family, a = 0, b = 0)
op_version()
op_max_order()
op_status_name(status)
}
\arguments{
  \item{fn}{one of legendre_p, chebyshev_t, chebyshev_u, hermite_h, hermite_he, laguerre_l,
    gen_laguerre_l, gegenbauer_c, jacobi_p.}
  \item{n}{order, a whole number from 0 (or the number of nodes).}
  \item{len}{number of orders or recurrence pairs, from 0 to len - 1.}
  \item{x}{one number.}
  \item{params}{alpha for gen_laguerre_l; lambda for gegenbauer_c; alpha and beta for jacobi_p.}
  \item{std_x, std_params}{standard deviations of x and the shape parameters.}
  \item{corr}{NULL for independent inputs, or a correlation matrix in parameter order followed by x.}
  \item{kind}{series kind.}
  \item{coeffs}{series coefficients.}
  \item{rule}{legendre, chebyshev_t, chebyshev_u, lobatto_legendre, radau_legendre, hermite,
    hermite_e, laguerre, gen_laguerre, gegenbauer or jacobi.}
  \item{alpha, beta}{recurrence vectors of equal length.}
  \item{family}{legendre, chebyshev_t, chebyshev_u, hermite_h, hermite_he, laguerre, gegenbauer or jacobi.}
  \item{k}{index of the recurrence pair.}
  \item{nodes, weights}{points and masses of a discrete measure. Nodes use the unit of the variable. Weights are masses.}
  \item{m}{number of coefficient pairs to return, from 1 to the number of nodes.}
  \item{a, b}{family parameters. They have no unit.}
  \item{status}{status code of the C library.}
}
\value{
A number, a vector, or a list with nodes and weights. When the C library rejects the input,
the function stops with an error of class \code{ricemath_orthopoly_error} that holds the
\code{status} and \code{detail}.
}
\examples{
\dontrun{
op_eval("legendre_p", 2, 0.5)
}
}
