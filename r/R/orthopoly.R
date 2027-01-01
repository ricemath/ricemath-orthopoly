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

#' Value and derivative with uncertainty and gradients over parameters, then x.
#' corr is NULL (independent inputs) or their correlation matrix.
op_eval_derivative_propagate <- function(fn, n, x, params = numeric(0), std_x = 0,
                                         std_params = rep(0, length(params)), corr = NULL) {
  .reject_order(n)
  .reject_batch("op_eval_derivative_propagate", x, params, std_x, std_params)
  if (length(x) != 1L || length(std_x) != 1L || length(params) != length(std_params)) {
    .type_error("one x and std_x, and one standard deviation per parameter are required")
  }
  if (!is.null(corr)) corr <- as.numeric(t(as.matrix(corr)))
  v <- .check(.Call(C_propagate, 1L, .fn_index(fn), as.numeric(n),
                    c(.params(params), as.numeric(x)), c(.params(std_params), as.numeric(std_x)), corr))
  nm <- c(.names[[fn]], "x")
  m <- length(nm)
  one <- function(i) list(value = v[[1L]][i], std_dev = v[[2L]][i],
                          gradient = stats::setNames(v[[4L]][(m * (i - 1L) + 1L):(m * i)], nm),
                          note = v[[3L]][i])
  list(value = one(1L), derivative = one(2L))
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

# Parameters (a, b) that a family reads; the other slot is exact.
.recurrence_uses <- c(0L, 0L, 0L, 0L, 0L, 1L, 1L, 2L)

# Call the C propagation for (a, b) given as numbers with standard deviations; returns the checked result.
.recurrence_call <- function(family, k, a, b, sa, sb, corr) {
  .check(.Call(C_recurrence_propagate, .family_index(family), as.numeric(k), c(as.numeric(a), as.numeric(b)),
               c(as.numeric(sa), as.numeric(sb)), corr))
}

#' Recurrence coefficients with propagated uncertainty from plain numbers and standard deviations.
#' Returns list(alpha, beta); each is list(value, std_dev, gradient = c(d/da, d/db), note).
#' corr is NULL (independent) or a 2 x 2 correlation matrix of (a, b).
op_recurrence_coefficients_propagate <- function(family, k, a = 0, b = 0, std_a = 0, std_b = 0, corr = NULL) {
  if (!is.null(corr)) corr <- as.numeric(t(as.matrix(corr)))
  v <- .recurrence_call(family, k, a, b, std_a, std_b, corr)
  one <- function(i) list(value = v[[1L]][i], std_dev = v[[2L]][i], gradient = v[[4L]][(2L * i - 1L):(2L * i)],
                          note = v[[5L]][i])
  list(alpha = one(1L), beta = one(2L))
}

#' Recurrence coefficients of a family whose parameters a and b may be measured (S3 "uncertain" objects).
#' Plain numbers give op_recurrence(); otherwise returns list(alpha, beta) of measured values.
op_recurrence_coefficients_u <- function(family, k, a = 0, b = 0) {
  r <- .measured_args(list(a), b)
  if (is.null(r)) return(op_recurrence(family, k, a, b))
  .reject_order(k)
  if (!is.numeric(k) || length(k) != 1L) .type_error("k must be one plain whole number")
  v <- .recurrence_call(family, k, r$nominal[1L], r$nominal[2L], r$std[1L], r$std[2L], .correlation(r))
  out <- lapply(1:2, function(i) {
    total <- v[[1L]][i]
    for (j in 1:2) {
      o <- r$objs[[j]]
      if (!is.null(o)) total <- total + v[[4L]][(i - 1L) * 2L + j] * (o - .accessor("nominal", o, r$env)(o))
    }
    total
  })
  names(out) <- c("alpha", "beta")
  out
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
