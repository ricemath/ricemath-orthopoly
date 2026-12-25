# Copyright 2026 Kevin J. Rice
# R functions over the .Call wrappers of src/orthopoly.c (C library of capi/).

.functions <- c("legendre_p", "chebyshev_t", "chebyshev_u", "hermite_h", "hermite_he",
                "laguerre_l", "gen_laguerre_l", "gegenbauer_c", "jacobi_p")
.nparams <- c(0L, 0L, 0L, 0L, 0L, 0L, 1L, 1L, 2L)
.rules <- c("legendre", "chebyshev_t", "chebyshev_u", "lobatto_legendre", "radau_legendre",
            "hermite", "hermite_e", "laguerre", "gen_laguerre", "gegenbauer", "jacobi")
.rule_nparams <- c(0L, 0L, 0L, 0L, 0L, 0L, 0L, 0L, 1L, 1L, 2L)
.families <- c("legendre", "chebyshev_t", "chebyshev_u", "hermite_h", "hermite_he",
               "laguerre", "gegenbauer", "jacobi")

# Turn a non-zero status into an R error; the process never stops.
.check <- function(res, call = sys.call(-1L)) {
  if (res[[1L]] != 0L) {
    d <- res[[3L]]
    msg <- sprintf("%s (status %d)", .Call(C_status_name, res[[1L]]), res[[1L]])
    if (nzchar(d$name)) msg <- paste0(msg, ": ", d$name)
    if (nzchar(d$reason)) msg <- paste0(msg, ": ", d$reason)
    sub <- switch(as.character(res[[1L]]), "10" = "ricemath_orthopoly_bad_std_dev",
                  "11" = "ricemath_orthopoly_bad_correlation", "12" = "ricemath_orthopoly_unavailable", NULL)
    stop(structure(list(message = msg, call = call, status = res[[1L]], detail = d),
                   class = c(sub, "ricemath_orthopoly_error", "error", "condition")))
  }
  res[[2L]]
}

.fn_index <- function(fn) {
  i <- match(fn, .functions)
  if (is.na(i)) stop("unknown function '", fn, "'; use one of: ", paste(.functions, collapse = ", "),
                     call. = FALSE)
  i - 1L
}

.params <- function(params) as.numeric(params)

#' Value of a polynomial of order n at x.
op_eval <- function(fn, n, x, params = numeric(0)) {
  .reject_order(n)
  if (is.object(x) || is.list(params)) {
    r <- .measured_args(params, x)
    if (!is.null(r)) return(.propagate(0L, fn, n, r))
    params <- as.numeric(unlist(params))
  }
  .check(.Call(C_eval, 0L, .fn_index(fn), as.numeric(n), .params(params), as.numeric(x)))
}

#' Value and derivative of order n at x, as c(value, derivative).
op_eval_derivative <- function(fn, n, x, params = numeric(0)) {
  .reject_order(n)
  if (is.object(x) || is.list(params)) {
    r <- .measured_args(params, x)
    if (!is.null(r)) return(.propagate(1L, fn, n, r))
    params <- as.numeric(unlist(params))
  }
  v <- .check(.Call(C_eval, 1L, .fn_index(fn), as.numeric(n), .params(params), as.numeric(x)))
  c(value = v[[1L]], derivative = v[[2L]])
}

#' Values of orders 0 to len - 1 at x.
op_eval_all <- function(fn, len, x, params = numeric(0)) {
  .reject_batch("op_eval_all", len, x, params)
  .check(.Call(C_eval, 2L, .fn_index(fn), as.numeric(len), .params(params), as.numeric(x)))
}

#' Sum of a Chebyshev T or Legendre P series.
op_series <- function(kind = c("chebyshev", "legendre"), coeffs, x) {
  kind <- match.arg(kind)
  .reject_batch("op_series", coeffs, x)
  .check(.Call(C_series, if (kind == "chebyshev") 0L else 1L, as.numeric(coeffs), as.numeric(x)))
}

#' Gauss rule with n nodes: list(nodes, weights).
op_gauss <- function(rule, n, params = numeric(0)) {
  i <- match(rule, .rules)
  if (is.na(i)) stop("unknown rule '", rule, "'; use one of: ", paste(.rules, collapse = ", "),
                     call. = FALSE)
  v <- .check(.Call(C_gauss, i - 1L, .params(params), as.numeric(n)))
  list(nodes = v[[1L]], weights = v[[2L]])
}

#' Gauss rule from monic recurrence vectors alpha and beta.
op_gauss_from_recurrence <- function(alpha, beta) {
  v <- .check(.Call(C_gauss_from_recurrence, as.numeric(alpha), as.numeric(beta)))
  list(nodes = v[[1L]], weights = v[[2L]])
}

.family_index <- function(family) {
  i <- match(family, .families)
  if (is.na(i)) stop("unknown family '", family, "'; use one of: ", paste(.families, collapse = ", "),
                     call. = FALSE)
  i - 1L
}

#' Monic recurrence pair c(alpha, beta) at k.
op_recurrence <- function(family, k, a = 0, b = 0) {
  v <- .check(.Call(C_recurrence, .family_index(family), as.numeric(a), as.numeric(b), as.numeric(k)))
  c(alpha = v[[1L]], beta = v[[2L]])
}

#' TRUE when the family parameters are valid; an error otherwise.
op_family_check <- function(family, a = 0, b = 0) {
  .check(.Call(C_family_check, .family_index(family), as.numeric(a), as.numeric(b)))
}

#' Support interval c(lo, hi) of the family.
op_family_support <- function(family, a = 0, b = 0) {
  v <- .check(.Call(C_family_support, .family_index(family), as.numeric(a), as.numeric(b)))
  c(lo = v[[1L]], hi = v[[2L]])
}

#' TRUE when the weight of the family is symmetric.
op_family_is_symmetric <- function(family, a = 0, b = 0) {
  .check(.Call(C_family_is_symmetric, .family_index(family), as.numeric(a), as.numeric(b)))
}

#' Monic pairs for orders 0 to len - 1: list(alpha, beta).
op_recurrence_table <- function(family, len, a = 0, b = 0) {
  v <- .check(.Call(C_recurrence_table, .family_index(family), as.numeric(a), as.numeric(b), as.numeric(len)))
  list(alpha = v[[1L]], beta = v[[2L]])
}

.discrete <- function(kind, nodes, weights, m) {
  v <- .check(.Call(C_discrete, kind, as.numeric(nodes), as.numeric(weights), as.numeric(m)))
  list(alpha = v[[1L]], beta = v[[2L]])
}

#' Stieltjes monic pairs of a discrete measure: list(alpha, beta).
op_stieltjes <- function(nodes, weights, m = length(nodes)) .discrete(0L, nodes, weights, m)

#' Lanczos monic pairs of a discrete measure: list(alpha, beta).
op_lanczos <- function(nodes, weights, m = length(nodes)) .discrete(1L, nodes, weights, m)

#' Version string of the C library.
op_version <- function() .Call(C_version)

#' Largest supported polynomial order.
op_max_order <- function() .Call(C_max_order)

#' Name of a status code.
op_status_name <- function(status) .Call(C_status_name, as.integer(status))

# Associated Legendre functions, spherical harmonics and Zernike polynomials.
# Each op_<name> takes the arguments of the C call in the order of capi/include/ricemath_orthopoly.h
# (without the output pointers and the length arguments) and returns the result as a number or a vector.
.special <- function(name) {
  force(name)
  function(...) {
    args <- lapply(list(...), function(v) if (is.numeric(v)) as.numeric(v) else v)
    .check(.Call(C_special, name, args))
  }
}
op_assoc_legendre_p <- .special("assoc_legendre_p")
op_assoc_legendre_p_all <- .special("assoc_legendre_p_all")
op_assoc_legendre_p_orthonormal <- .special("assoc_legendre_p_orthonormal")
op_assoc_legendre_p_orthonormal_all <- .special("assoc_legendre_p_orthonormal_all")
op_assoc_legendre_p_orthonormal_with_dtheta <- .special("assoc_legendre_p_orthonormal_with_dtheta")
op_assoc_legendre_p_schmidt <- .special("assoc_legendre_p_schmidt")
op_assoc_legendre_p_schmidt_all <- .special("assoc_legendre_p_schmidt_all")
op_assoc_legendre_p_schmidt_with_dtheta <- .special("assoc_legendre_p_schmidt_with_dtheta")
op_assoc_legendre_p_with_dtheta <- .special("assoc_legendre_p_with_dtheta")
op_complex_spherical_harmonic <- .special("complex_spherical_harmonic")
op_real_spherical_harmonic <- .special("real_spherical_harmonic")
op_zernike <- .special("zernike")
op_zernike_fit <- .special("zernike_fit")
op_zernike_fit_work_len <- .special("zernike_fit_work_len")
op_zernike_nm_to_noll <- .special("zernike_nm_to_noll")
op_zernike_nm_to_osa <- .special("zernike_nm_to_osa")
op_zernike_noll_to_nm <- .special("zernike_noll_to_nm")
op_zernike_osa_to_nm <- .special("zernike_osa_to_nm")
op_zernike_radial <- .special("zernike_radial")
op_zernike_radial_with_derivative <- .special("zernike_radial_with_derivative")
op_zernike_rms <- .special("zernike_rms")
op_zernike_rms_total <- .special("zernike_rms_total")
op_zernike_wavefront <- .special("zernike_wavefront")
op_zernike_wavefront_with_gradient <- .special("zernike_wavefront_with_gradient")
op_zernike_with_gradient <- .special("zernike_with_gradient")
