# Copyright 2026 Kevin J. Rice
# Measured (S3 uncertain) scalar inputs. An object is recognised by the class name "uncertain" and the
# accessors nominal(x) and std_dev(x), found as S3 methods or plain functions; no package is imported.
# The optional accessor covariance(a, b) supplies correlations. Plain calls never reach this file.

.names <- list(legendre_p = character(0), chebyshev_t = character(0), chebyshev_u = character(0),
               hermite_h = character(0), hermite_he = character(0), laguerre_l = character(0),
               gen_laguerre_l = "alpha", gegenbauer_c = "lambda", jacobi_p = c("alpha", "beta"))

.is_unc <- function(x) is.object(x) && inherits(x, "uncertain")

.type_error <- function(msg, call = sys.call(-1L)) {
  stop(structure(list(message = msg, call = call),
                 class = c("ricemath_orthopoly_type_error", "error", "condition")))
}

# Find accessor `name` for object x: an S3 method on its classes, else a plain function. NULL if none.
.accessor <- function(name, x, env) {
  for (cl in class(x)) {
    f <- get0(paste0(name, ".", cl), envir = env, mode = "function")
    if (!is.null(f)) return(f)
  }
  get0(name, envir = env, mode = "function")
}

.reject_batch <- function(fn, ..., call = sys.call(-1L)) {
  for (a in list(...)) {
    bad <- .is_unc(a) || (is.list(a) && any(vapply(a, .is_unc, NA)))
    if (bad) .type_error(paste0(fn, ": an uncertain input is not supported in a batch call; use plain numbers"), call)
  }
  invisible(NULL)
}

# Returns NULL when every input is plain; else list(objs, nominal, std, env).
.measured_args <- function(params, x) {
  args <- c(as.list(params), list(x))
  if (!any(vapply(args, .is_unc, NA))) return(NULL)
  env <- parent.frame(2L)
  m <- length(args)
  nominal <- numeric(m)
  std <- numeric(m)
  objs <- vector("list", m)
  for (i in seq_len(m)) {
    a <- args[[i]]
    if (.is_unc(a)) {
      fn <- .accessor("nominal", a, env)
      fs <- .accessor("std_dev", a, env)
      if (is.null(fn) || is.null(fs)) .type_error("an uncertain object needs nominal() and std_dev() accessors")
      bad <- function(e) .type_error("an uncertain object needs working nominal() and std_dev() accessors")
      nv <- tryCatch(as.numeric(fn(a)), error = bad)
      sv <- tryCatch(as.numeric(fs(a)), error = bad)
      if (length(nv) != 1L || length(sv) != 1L) {
        .type_error("an uncertain batch is not supported; use plain numbers")
      }
      nominal[i] <- nv
      std[i] <- sv
      objs[i] <- list(a)
    } else {
      if (!is.numeric(a) || length(a) != 1L) .type_error("each input must be one number or one uncertain object")
      nominal[i] <- as.numeric(a)
    }
  }
  list(objs = objs, nominal = nominal, std = std, env = env)
}

# Row-major (= column-major, the matrix is symmetric) correlation matrix, or NULL for the identity.
.correlation <- function(r) {
  m <- length(r$objs)
  covs <- lapply(r$objs, function(o) if (is.null(o)) NULL else .accessor("covariance", o, r$env))
  if (all(vapply(covs, is.null, NA))) return(NULL)
  mat <- diag(1, m)
  for (i in seq_len(m)) for (j in seq_len(m)) {
    if (j >= i || is.null(r$objs[[i]]) || is.null(r$objs[[j]]) || r$std[i] == 0 || r$std[j] == 0) next
    den <- r$std[i] * r$std[j]
    v <- if (identical(r$objs[[i]], r$objs[[j]])) {
      1
    } else if (!is.null(covs[[i]])) {
      covs[[i]](r$objs[[i]], r$objs[[j]]) / den
    } else {
      covs[[j]](r$objs[[j]], r$objs[[i]]) / den
    }
    mat[i, j] <- mat[j, i] <- as.numeric(v)
  }
  as.numeric(mat)
}

#' Print a measured value-and-derivative result with the reasons of unavailable fields.
print.ricemath_uncertain_result <- function(x, ...) {
  cat("<ricemath uncertain result>\n")
  for (f in c("value", "derivative")) {
    cat(f, ": ", format(unclass(x)[[f]]), sep = "")
    if (!is.null(x$unavailable[[f]])) cat(" (unavailable: ", x$unavailable[[f]], ")", sep = "")
    cat("\n")
  }
  invisible(x)
}

.propagate <- function(kind, fn, n, r) {
  i <- .fn_index(fn)
  if (.is_unc(n) || !is.numeric(n) || length(n) != 1L) .type_error("n must be one plain whole number")
  .build(kind, fn, .Call(C_propagate, kind, i, as.numeric(n), r$nominal, r$std, .correlation(r)), r)
}

# Turn the C result list(status, values, detail) into the R value; split out so a test can feed a result.
.build <- function(kind, fn, res, r) {
  outs <- if (kind == 1L) c("value", "derivative") else "value"
  nm <- c(.names[[fn]], "x")
  if (res[[1L]] == 12L) res[[3L]]$name <- outs[length(outs)]
  v <- .check(res, call = sys.call(-1L))
  m <- length(nm)
  fields <- list()
  unavailable <- list()
  for (k in seq_along(outs)) {
    note <- v[[3L]][k]
    if (bitwAnd(note, 255L) == 2L) {
      unavailable[[outs[k]]] <- v[[5L]][k]
      fields[[outs[k]]] <- NA_real_
      next
    }
    if (bitwAnd(note, 255L) == 1L) {
      input <- nm[bitwShiftR(note, 8L)]
      msg <- sprintf("%s: input %s is within 2 standard deviations of its limit", fn, input)
      warning(structure(list(message = msg, call = sys.call(-1L), input = input),
                        class = c("near_limit", "ricemath_orthopoly_warning", "warning", "condition")))
    }
    total <- v[[1L]][k]
    for (j in seq_len(m)) {
      o <- r$objs[[j]]
      if (!is.null(o)) {
        nominal <- .accessor("nominal", o, r$env)
        total <- total + v[[4L]][(k - 1L) * m + j] * (o - nominal(o))
      }
    }
    fields[[outs[k]]] <- total
  }
  if (kind == 0L) return(fields[[1L]])
  structure(list(value = fields$value, derivative = fields$derivative, unavailable = unavailable),
            class = "ricemath_uncertain_result")
}

# The order is never measured: reject an uncertain object given as n.
.reject_order <- function(n, call = sys.call(-1L)) {
  if (is.object(n) && .is_unc(n)) .type_error("the order n must be a plain number, not an uncertain object", call)
  invisible(NULL)
}
