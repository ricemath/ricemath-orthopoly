# Copyright 2026 Kevin J. Rice
# Measured (S3 uncertain) inputs, offline. The test class "lin" is a linear stand-in: terms maps a noise
# key to its coefficient, so correlations survive subtraction. Reference rows come from
# tests/data/uncertain_reference.tsv (made by tools/oracle/uncertain_reference.py).

.seq <- 0L
Lin <- function(nominal, std, terms = NULL) {
  if (is.null(terms)) {
    .seq <<- .seq + 1L
    terms <- stats::setNames(std, paste0("k", .seq))
  }
  bad <- if (length(std) == 1L && !(is.finite(std) && std >= 0)) std else NULL
  structure(list(nominal = nominal, terms = terms, bad = bad), class = c("lin", "uncertain"))
}
nominal <- function(x) UseMethod("nominal")
nominal.lin <- function(x) x$nominal
std_dev <- function(x) UseMethod("std_dev")
std_dev.lin <- function(x) if (is.null(x$bad)) sqrt(sum(x$terms^2)) else x$bad
covariance <- function(a, b) UseMethod("covariance")
covariance.lin <- function(a, b) {
  keys <- intersect(names(a$terms), names(b$terms))
  sum(a$terms[keys] * b$terms[keys])
}
Ops.lin <- function(e1, e2) {
  op <- .Generic
  is_l <- function(z) inherits(z, "lin")
  nom <- function(z) if (is_l(z)) z$nominal else z
  tms <- function(z) if (is_l(z)) z$terms else stats::setNames(numeric(0), character(0))
  if (op == "*") {
    t <- if (is_l(e1)) e1$terms * e2 else e2$terms * e1
    return(Lin(nom(e1) * nom(e2), NULL, t))
  }
  sg <- if (op == "-") -1 else 1
  t1 <- tms(e1)
  t2 <- sg * tms(e2)
  keys <- union(names(t1), names(t2))
  t <- stats::setNames(numeric(length(keys)), keys)
  t[names(t1)] <- t[names(t1)] + t1
  t[names(t2)] <- t[names(t2)] + t2
  Lin(if (op == "-") nom(e1) - nom(e2) else nom(e1) + nom(e2), NULL, t)
}
registerS3method("Ops", "lin", Ops.lin)

STD <- 1e-4

reference_rows <- function() {
  path <- file.path(Sys.getenv("RICEMATH_R_ROOT"), "tests", "data", "uncertain_reference.tsv")
  lines <- readLines(path)
  lines <- lines[nzchar(lines) & !startsWith(lines, "#")]
  lapply(strsplit(lines, "\t", fixed = TRUE), function(f) {
    list(name = f[1L], output = f[2L], n = as.numeric(f[3L]),
         inputs = as.numeric(strsplit(f[4L], ",", fixed = TRUE)[[1L]]),
         grad = as.numeric(strsplit(f[5L], ",", fixed = TRUE)[[1L]]))
  })
}

# Split the reference inputs (parameters, then x) into the params and x arguments.
split_args <- function(v) list(params = if (length(v) > 1L) v[-length(v)] else numeric(0), x = v[length(v)])

call_fn <- function(row, params, x) {
  if (row$output == "value") op_eval(row$name, row$n, x, params)
  else op_eval_derivative(row$name, row$n, x, params)[["derivative"]]
}

test_that("Plain R calls remain unchanged", {
  expect_true(op_eval("legendre_p", 2, 0.3) == -0.365)
  expect_identical(names(formals(op_eval)), c("fn", "n", "x", "params"))
  expect_identical(names(formals(op_eval_derivative)), c("fn", "n", "x", "params"))
  expect_identical(names(op_eval_derivative("legendre_p", 2, 0.3)), c("value", "derivative"))
  expect_type(op_eval("legendre_p", 2, 0.3), "double")
  expect_error(op_eval("gen_laguerre_l", 2, 0.3, params = -1), class = "ricemath_orthopoly_error")
  desc <- readLines(file.path(Sys.getenv("RICEMATH_R_ROOT"), "r", "DESCRIPTION"))
  expect_false(any(grepl("^Imports", desc)))
  ns <- readLines(file.path(Sys.getenv("RICEMATH_R_ROOT"), "r", "NAMESPACE"))
  expect_false(any(grepl("^import", ns)))
  # a list of plain parameters still takes the plain path
  expect_identical(op_eval("jacobi_p", 3, 0.2, params = list(0.5, 1)), op_eval("jacobi_p", 3, 0.2, params = c(0.5, 1)))
})

test_that("R propagates measured inputs", {
  checked <- 0L
  for (row in reference_rows()) {
    if (startsWith(row$name, "recurrence_")) next  # replayed by the recurrence test below
    a <- split_args(row$inputs)
    meas <- lapply(row$inputs, function(v) Lin(v, STD))
    ms <- split_args(row$inputs)
    mp <- if (length(a$params)) lapply(meas[seq_along(a$params)], identity) else numeric(0)
    mx <- meas[[length(meas)]]
    res <- tryCatch(suppressWarnings(call_fn(row, mp, mx)), error = function(e) NULL)
    if (is.null(res) || !inherits(res, "lin")) next
    plain <- tryCatch(call_fn(row, a$params, a$x), error = function(e) NULL)
    expect_identical(res$nominal, plain)
    for (i in seq_along(meas)) {
      got <- res$terms[[names(meas[[i]]$terms)]] / STD
      expect_equal(got, row$grad[i], tolerance = 1e-8)
    }
    checked <- checked + 1L
  }
  expect_gt(checked, 400L)
  # exact inputs have zero uncertainty, and a plain parameter mixes with a measured x
  r <- op_eval("jacobi_p", 3, Lin(0.2, 0), params = c(0.5, 1))
  expect_identical(r$nominal, op_eval("jacobi_p", 3, 0.2, params = c(0.5, 1)))
  expect_identical(std_dev(r), 0)
  r <- op_eval("gen_laguerre_l", 2, Lin(0.3, 0.01), params = list(0.5))
  expect_identical(r$nominal, op_eval("gen_laguerre_l", 2, 0.3, params = 0.5))
})

test_that("R preserves correlations across calls", {
  x <- Lin(0.3, 0.01)
  a <- op_eval("legendre_p", 3, x)
  b <- op_eval("chebyshev_t", 3, x)
  expect_identical(std_dev(a - a), 0)
  slope <- (7.5 * 0.09 - 1.5) - (12 * 0.09 - 3)
  expect_equal(std_dev(a - b), abs(slope) * 0.01, tolerance = 1e-9)
  # linked inputs: covariance is available, so C gets the correlation matrix
  y <- Lin(0.5, 0.02, x$terms * 2)
  linked <- op_eval("gen_laguerre_l", 2, x, params = list(y))
  expect_identical(linked$nominal, op_eval("gen_laguerre_l", 2, 0.3, params = 0.5))
  full <- op_eval("gen_laguerre_l", 2, Lin(0.3, 0.01), params = list(Lin(0.5, 0.02)))
  expect_false(isTRUE(all.equal(std_dev(linked), std_dev(full))))
})

test_that("R rejects invalid measurements", {
  for (bad in c(-1, Inf, NaN)) {
    e <- tryCatch(op_eval("legendre_p", 2, Lin(0.3, bad)), error = function(e) e)
    expect_s3_class(e, "ricemath_orthopoly_bad_std_dev")
    expect_s3_class(e, "ricemath_orthopoly_error")
    expect_identical(e$detail$name, "std_dev")
  }
  e <- tryCatch(op_eval("gen_laguerre_l", 2, 0.3, params = list(Lin(-2, 0.1))), error = function(e) e)
  expect_s3_class(e, "ricemath_orthopoly_error")
  expect_identical(e$detail$name, "alpha")
  wild <- Lin(0.3, 0.1)
  wild2 <- Lin(0.5, 0.1)
  covariance.wild <- function(a, b) 5 * 0.1 * 0.1
  class(wild) <- class(wild2) <- c("wild", "lin", "uncertain")
  e <- tryCatch(op_eval("gen_laguerre_l", 2, wild, params = list(wild2)), error = function(e) e)
  expect_s3_class(e, "ricemath_orthopoly_bad_correlation")
  expect_error(op_eval_all("legendre_p", 3, Lin(0.3, 0.1)), "batch", class = "ricemath_orthopoly_type_error")
  expect_error(op_series("chebyshev", c(1, 2), Lin(0.3, 0.1)), "batch", class = "ricemath_orthopoly_type_error")
  expect_error(op_eval("legendre_p", Lin(2, 0.1), 0.3), class = "ricemath_orthopoly_type_error")
  expect_error(op_eval("legendre_p", 2, structure(list(), class = "uncertain")), class = "ricemath_orthopoly_type_error")
})

test_that("R reports limits and corners", {
  w <- NULL
  res <- withCallingHandlers(
    op_eval("gen_laguerre_l", 2, 0.3, params = list(Lin(-0.95, 0.1))),
    warning = function(c) { w <<- c; invokeRestart("muffleWarning") })
  expect_s3_class(w, "near_limit")
  expect_identical(w$input, "alpha")
  expect_identical(res$nominal, op_eval("gen_laguerre_l", 2, 0.3, params = -0.95))
  w <- NULL
  withCallingHandlers(
    op_eval_derivative("gegenbauer_c", 2, 0.3, params = list(Lin(0.01, 0.02))),
    warning = function(c) { w <<- c; invokeRestart("muffleWarning") })
  expect_identical(w$input, "lambda")
})

test_that("R reports unavailable outputs", {
  e <- tryCatch(op_eval("legendre_p", 2000, Lin(1e300, 1)), error = function(e) e)
  expect_s3_class(e, "ricemath_orthopoly_unavailable")
  expect_identical(e$detail$name, "value")
  e <- tryCatch(op_eval_derivative("legendre_p", 2000, Lin(1e300, 1)), error = function(e) e)
  expect_identical(e$detail$name, "derivative")
  # a partly unavailable C result: the field is NA and the reason prints
  x <- Lin(0.5, 0.1)
  r <- list(objs = list(x), nominal = 0.5, std = 0.1, env = environment())
  c_res <- list(0L, list(c(2, 3), c(0.1, 0.1), c(0L, 2L + 256L), c(1, 0), c("", "unavailable: no valid std_dev")),
                list(status = 0L))
  out <- ricemathorthopoly:::.build(1L, "legendre_p", c_res, r)
  expect_true(is.na(out$derivative))
  expect_identical(out$unavailable, list(derivative = "unavailable: no valid std_dev"))
  expect_identical(out$value$nominal, 2)
  shown <- capture.output(print(out))
  expect_true(any(grepl("unavailable: no valid std_dev", shown, fixed = TRUE)))
  # a normal value-and-derivative call returns both fields with no unavailable reasons
  both <- op_eval_derivative("legendre_p", 3, Lin(0.3, 0.01))
  expect_s3_class(both, "ricemath_uncertain_result")
  expect_length(both$unavailable, 0L)
})

test_that("R replays the recurrence rows and rejects invalid input", {
  rows <- 0L
  for (row in reference_rows()) {
    if (!startsWith(row$name, "recurrence_")) next
    fam <- strsplit(row$name, "_", fixed = TRUE)[[1L]][2L]
    p <- c(row$inputs, 0, 0)[1:2]
    r <- op_recurrence_coefficients_propagate(fam, row$n, p[1L], p[2L], 1, 1)
    which <- if (endsWith(row$name, "_alpha")) r$alpha else r$beta
    if (row$output == "value") {
      expect_equal(which$value, row$grad[1L], tolerance = 1e-9)
    } else {
      expect_equal(which$gradient[seq_along(row$grad)], row$grad, tolerance = 1e-9)
    }
    rows <- rows + 1L
  }
  expect_identical(rows, 198L)
  m <- op_recurrence_coefficients_u("laguerre", 2, Lin(0.5, 0.01))
  expect_identical(m$alpha$nominal, unname(op_recurrence("laguerre", 2, 0.5)["alpha"]))
  expect_error(op_recurrence_coefficients_propagate("jacobi", 1, 0.5, 0.25, -1, 0), class = "ricemath_orthopoly_bad_std_dev")
  expect_error(op_recurrence_coefficients_u("laguerre", 2, Lin(0.5, -1)), class = "ricemath_orthopoly_bad_std_dev")
})

# Given the oracle gradient rows, when the numeric derivative propagation API runs,
# then every family returns both values, standard deviations and gradients.
test_that("numeric derivative propagation replays every family", {
  seen <- character(0)
  for (row in reference_rows()) {
    if (startsWith(row$name, "recurrence_")) next
    a <- split_args(row$inputs)
    r <- suppressWarnings(op_eval_derivative_propagate(
      row$name, row$n, a$x, a$params, std_x = STD,
      std_params = rep(STD, length(a$params))))
    field <- if (row$output == "value") "value" else "derivative"
    got <- r[[field]]
    expect_identical(got$value, unname(op_eval_derivative(row$name, row$n, a$x, a$params)[field]))
    expect_equal(unname(got$gradient), row$grad, tolerance = 1e-8)
    expect_equal(got$std_dev, sqrt(sum((row$grad * STD)^2)), tolerance = 1e-8)
    expect_identical(names(got$gradient), c(ricemathorthopoly:::.names[[row$name]], "x"))
    seen <- union(seen, row$name)
  }
  expect_setequal(seen, names(ricemathorthopoly:::.names))
})

test_that("numeric derivative propagation validates inputs and correlations", {
  call <- function(...) op_eval_derivative_propagate("jacobi_p", 3, 0.3, c(0.5, 1), ...)
  independent <- call(std_x = 0.01, std_params = c(0.02, 0.03))
  corr <- matrix(c(1, 0.4, -0.2, 0.4, 1, 0.1, -0.2, 0.1, 1), 3)
  linked <- call(std_x = 0.01, std_params = c(0.02, 0.03), corr = corr)
  for (field in c("value", "derivative")) {
    g <- linked[[field]]$gradient * c(0.02, 0.03, 0.01)
    expect_equal(linked[[field]]$std_dev, sqrt(sum(g * as.vector(corr %*% g))))
    expect_identical(linked[[field]]$value, independent[[field]]$value)
    expect_identical(call()[[field]]$std_dev, 0)
  }
  expect_error(call(std_x = -1), class = "ricemath_orthopoly_bad_std_dev")
  expect_error(call(std_params = 0.1), class = "ricemath_orthopoly_type_error")
  expect_error(call(corr = diag(2)), class = "ricemath_orthopoly_error")
  expect_error(call(corr = matrix(2, 3, 3)), class = "ricemath_orthopoly_bad_correlation")
  expect_error(op_eval_derivative_propagate("legendre_p", -1, 0), class = "ricemath_orthopoly_error")
  expect_error(op_eval_derivative_propagate("legendre_p", Lin(2, 0.1), 0), class = "ricemath_orthopoly_type_error")
  near <- op_eval_derivative_propagate("gen_laguerre_l", 2, 0.3, -0.95, std_params = 0.1)
  expect_true(any(vapply(near, function(f) bitwAnd(f$note, 255L) == 1L, NA)))
})
